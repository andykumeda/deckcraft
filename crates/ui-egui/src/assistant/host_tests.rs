use super::*;
use crate::Services;
use deckcraft_engine::Session;

fn app() -> SlideApp {
    SlideApp::new(Session::with_new(), Services::default())
}

#[test]
fn guard_tracks_tool_owned_documents_but_rejects_user_changes() {
    let mut app = app();
    let mut guard = Guard::new(&app);
    let token = guard.target();
    app.run("file.new", json!({})).unwrap();
    assert!(guard.check(&app).is_err());
    guard.refresh(&app);
    assert!(guard.check(&app).is_ok());
    assert_eq!(guard.target(), token, "IPC correlation remains the initial turn token");
    app.run("shape.insert", json!({"preset":"rect","rect":[10,10,40,40]})).unwrap();
    assert!(guard.check(&app).is_err(), "an edit outside dispatch must not be retargeted");
    guard.refresh(&app);
    app.session.set_active(0);
    assert!(guard.check(&app).is_err(), "user-switched deck stops the turn");
    guard.refresh(&app);
    app.session.active_mut().unwrap().selection.slide = 1;
    assert!(guard.check(&app).is_err(), "selection is part of the place being edited");
}

#[test]
fn cancelled_and_expired_calls_do_not_edit() {
    for expired in [false, true] {
        let mut app = app();
        let mut guard = Guard::new(&app);
        let original = app.session.active().unwrap().doc.clone();
        let (request, reply) = control::ControlRequest::new("engine.execute", json!({"command":"slide.new","params":{}}));
        let cancel = Cancellation::new();
        if !expired {
            cancel.cancel();
        }
        let expires = if expired { Instant::now() } else { Instant::now() + Duration::from_secs(30) };
        dispatch(&mut app, &egui::Context::default(), &mut guard, Pending { request, cancel, expires }).unwrap();
        assert_eq!(reply.recv().unwrap()["ok"], false);
        assert!(std::sync::Arc::ptr_eq(&original, &app.session.active().unwrap().doc));
    }
}

#[test]
fn live_mcp_catalog_and_create_edit_undo_save_reopen_render_preserve_prior_work() {
    let mut app = app();
    app.run("shape.insert", json!({"preset":"rect","rect":[10,10,40,40]})).unwrap();
    let original = app.session.active().unwrap();
    let uid = original.uid;
    let graph = original.doc.clone();
    let undo = original.history.undo.len();
    let mut guard = Guard::new(&app);
    let target = guard.target();
    let folder = std::env::temp_dir().join(format!(
        "deckcraft-assistant-mcp-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir(&folder).unwrap();
    let path = folder.join("synthetic.deckcraft");
    let ctx = egui::Context::default();
    let (sender, pending) = mpsc::channel();
    let wake = ctx.clone();
    let worker = std::thread::spawn(move || {
        let cancel = Cancellation::new();
        let mut host = McpHost::new(sender, cancel.clone(), wake, Duration::from_secs(30));
        let catalog = host.tools(&target, &cancel).unwrap();
        assert_eq!(catalog.iter().map(ToolDefinition::to_mcp).collect::<Vec<_>>(), deckcraft_mcp::tool_definitions());
        let calls = [
            ("new", "new_presentation", json!({"blank":true})),
            ("slide", "add_slide", json!({"layout":"titleAndContent","title":"Synthetic deck","body":"Synthetic body"})),
            ("shape", "add_shape", json!({"preset":"rect","x":32,"y":32,"w":96,"h":40,"text":"Assistant text"})),
            ("undo", "run_command", json!({"command":"edit.undo"})),
            ("undone", "inspect_slide", json!({})),
            ("redo", "run_command", json!({"command":"edit.redo"})),
            ("save", "save_presentation", json!({"path":path})),
            ("open", "open_presentation", json!({"path":path})),
            ("reopened", "inspect_slide", json!({})),
            ("render", "render_slide", json!({"scale":0.3})),
            ("temporary", "add_text_box", json!({"x":32,"y":128,"w":320,"text":"Temporary edit"})),
            ("undo_reopened", "run_command", json!({"command":"edit.undo"})),
            ("final", "inspect_slide", json!({})),
        ];
        let results = calls
            .into_iter()
            .map(|(id, name, arguments)| {
                let result = host.call(&target, &ToolCall { id: id.into(), name: name.into(), arguments }, &cancel).unwrap();
                assert_eq!(result["isError"], false, "{id}: {result}");
                (id, result)
            })
            .collect::<Vec<_>>();
        for arguments in [json!({}), json!({"discard":"true"}), json!({"save":"true"}), json!({"save":true})] {
            let result = host
                .call(
                    &target,
                    &ToolCall { id: "quit-refused".into(), name: "call_app".into(), arguments: json!({"method":"app.quit","params":arguments}) },
                    &cancel,
                )
                .unwrap();
            assert_eq!(result["isError"], true, "dirty quit must be refused: {result}");
        }
        results
    });
    let until = Instant::now() + Duration::from_secs(30);
    while !worker.is_finished() {
        match pending.recv_timeout(Duration::from_millis(20)) {
            Ok(request) => dispatch(&mut app, &ctx, &mut guard, request).unwrap(),
            Err(mpsc::RecvTimeoutError::Timeout) => assert!(Instant::now() < until),
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    let results = worker.join().unwrap();
    let result = |name| &results.iter().find(|(id, _)| *id == name).unwrap().1;
    assert!(!result("undone").to_string().contains("Assistant text"));
    assert!(result("reopened").to_string().contains("Assistant text"));
    assert!(!result("final").to_string().contains("Temporary edit"));
    assert!(
        result("render")["content"]
            .as_array()
            .unwrap()
            .iter()
            .any(|block| block["type"] == "image" && !block["data"].as_str().unwrap_or_default().is_empty())
    );
    let original = app.session.documents().iter().find(|doc| doc.uid == uid).unwrap();
    assert!(original.is_dirty());
    assert!(std::sync::Arc::ptr_eq(&graph, &original.doc));
    assert_eq!(original.history.undo.len(), undo);
    assert_eq!(app.session.documents().len(), 3);
    assert!(!app.quit_confirmed);
    assert!(app.dialog.is_none(), "programmatic quit must not open a picker or dialog");
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn assistant_refuses_unbound_queued_input_before_it_can_reach_a_changed_selection() {
    let mut app = app();
    let mut guard = Guard::new(&app);
    let original = app.session.active().unwrap().doc.clone();
    for (method, params) in [("ui.click", json!({"x":10,"y":10})), ("ui.ime", json!({"commit":"wrong"}))] {
        let (request, reply) = control::ControlRequest::new(method, params);
        dispatch(
            &mut app,
            &egui::Context::default(),
            &mut guard,
            Pending { request, cancel: Cancellation::new(), expires: Instant::now() + Duration::from_secs(30) },
        )
        .unwrap();
        let result = reply.recv().unwrap();
        assert_eq!(result["ok"], false);
        assert!(result["error"].as_str().unwrap().contains("selection may change"));
        assert_eq!(app.synthetic_queued_len(), 0);
    }
    assert!(std::sync::Arc::ptr_eq(&original, &app.session.active().unwrap().doc));
}

#[test]
fn assistant_cannot_control_its_own_panel_through_generic_requests() {
    let mut app = app();
    let mut guard = Guard::new(&app);
    for method in ["engine.execute", "ui.menu.invoke", "command"] {
        for id in ["ui.assistant", "ui.assistant.send", "ui.assistant.stop", "ui.assistant.updateInstall"] {
            for key in ["command", "id"] {
                let (request, reply) = control::ControlRequest::new(method, json!({(key):id,"params":{"value":true,"text":"recursive"}}));
                dispatch(
                    &mut app,
                    &egui::Context::default(),
                    &mut guard,
                    Pending { request, cancel: Cancellation::new(), expires: Instant::now() + Duration::from_secs(30) },
                )
                .unwrap();
                let result = reply.recv().unwrap();
                assert_eq!(result["ok"], false, "{method} {id}: {result}");
                assert!(result["error"].as_str().unwrap().contains("cannot control its own"));
            }
        }
    }
    // External callers retain their existing controls; only the helper's private queue is filtered.
    assert!(app.run("ui.assistant", json!({"value":true})).is_ok());
}

#[test]
fn assistant_batch_cannot_bypass_self_control_guard() {
    let mut app = app();
    let mut guard = Guard::new(&app);
    let target = guard.target();
    let (sender, pending) = mpsc::channel();
    let ctx = egui::Context::default();
    let wake = ctx.clone();
    let worker = std::thread::spawn(move || {
        let cancel = Cancellation::new();
        let mut host = McpHost::new(sender, cancel.clone(), wake, Duration::from_secs(30));
        host.call(
            &target,
            &ToolCall {
                id: "recursive-batch".into(),
                name: "batch".into(),
                arguments: json!({"commands":[{"command":"ui.assistant.stop","params":{}}]}),
            },
            &cancel,
        )
        .unwrap()
    });
    let request = pending.recv_timeout(Duration::from_secs(30)).unwrap();
    dispatch(&mut app, &ctx, &mut guard, request).unwrap();
    let result = worker.join().unwrap();
    assert_eq!(result["isError"], true, "{result}");
    assert!(result.to_string().contains("cannot control its own"));
}

#[test]
fn assistant_call_app_cannot_use_id_to_control_its_panel() {
    let mut app = app();
    let mut guard = Guard::new(&app);
    let target = guard.target();
    let (sender, pending) = mpsc::channel();
    let ctx = egui::Context::default();
    let wake = ctx.clone();
    let worker = std::thread::spawn(move || {
        let cancel = Cancellation::new();
        let mut host = McpHost::new(sender, cancel.clone(), wake, Duration::from_secs(30));
        host.call(
            &target,
            &ToolCall {
                id: "recursive-call-app".into(),
                name: "call_app".into(),
                arguments: json!({"method":"ui.menu.invoke","params":{"id":"ui.assistant.stop"}}),
            },
            &cancel,
        )
        .unwrap()
    });
    let request = pending.recv_timeout(Duration::from_secs(30)).unwrap();
    dispatch(&mut app, &ctx, &mut guard, request).unwrap();
    let result = worker.join().unwrap();
    assert_eq!(result["isError"], true, "{result}");
    assert!(result.to_string().contains("cannot control its own"));
}
