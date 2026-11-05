use super::*;
use crate::{Services, SlideApp};
use deckcraft_engine::Session;
use egui_kittest::kittest::Queryable;

#[test]
fn assistant_title_control_is_named_beside_appearance_and_keyboard_operable() {
    for width in [600.0, 1440.0] {
        for dark in [false, true] {
            let mut app = SlideApp::new(Session::with_new(), Services::default());
            app.ui.tab = "Home".into();
            app.ui.brightness = if dark { crate::theme::Brightness::Dark } else { crate::theme::Brightness::Light };
            let mut harness = egui_kittest::Harness::builder().with_size(egui::vec2(width, 900.0)).build_ui_state(
                |ui, app: &mut SlideApp| {
                    app.logic(ui.ctx());
                    app.ui(ui);
                },
                app,
            );
            harness.run_steps(6);
            let button = harness.get_by_role_and_label(egui::Role::Button, "Assistant");
            let appearance = harness.get_by_role_and_label(egui::Role::Button, "Light/Dark appearance");
            assert!((button.rect().center().y - appearance.rect().center().y).abs() < 1.0);
            assert!((button.rect().right() - appearance.rect().left()).abs() <= 8.0);
            button.click();
            harness.run_steps(3);
            assert!(harness.state().assistant.open);
            harness.get_by_role_and_label(egui::Role::Button, "Assistant").focus();
            harness.step();
            harness.key_press(egui::Key::Space);
            harness.run_steps(3);
            assert!(!harness.state().assistant.open);
            harness.state_mut().ui.tab = "View".into();
            harness.run_steps(3);
            let button = harness.get_by_role_and_label(egui::Role::Button, "Assistant");
            assert!(button.rect().bottom() < 38.0, "View keeps one Assistant control in the title bar");
            assert_eq!(harness.state().session.documents().len(), 1);
            assert!(!harness.state().session.active().unwrap().is_dirty());
            harness.state_mut().session = Session::new();
            harness.run_steps(3);
            harness.get_by_role_and_label(egui::Role::Button, "Assistant").click();
            harness.run_steps(3);
            assert!(harness.state().assistant.open, "Assistant is reachable from Home without a deck");
        }
    }
}

#[test]
fn programmatic_close_and_revert_preserve_dirty_graph_and_undo_until_explicit_discard() {
    let mut app = SlideApp::new(Session::with_new(), Services::default());
    app.run("shape.insert", json!({"preset":"rect","rect":[20,20,100,40]})).unwrap();
    let doc = app.session.active().unwrap().doc.clone();
    let undo = app.session.active().unwrap().history.undo.len();
    for command in ["file.close", "file.revert"] {
        for params in [json!({}), json!({"discard":false}), json!({"discard":"true"}), json!({"discard":1})] {
            assert!(app.run(command, params).is_err());
            assert!(app.status.is_some(), "refusals remain visible in the ordinary status bar");
            assert!(std::sync::Arc::ptr_eq(&doc, &app.session.active().unwrap().doc));
            assert_eq!(app.session.active().unwrap().history.undo.len(), undo);
        }
    }
    app.run("edit.undo", json!({})).unwrap();
    app.run("edit.redo", json!({})).unwrap();
    assert_eq!(app.session.active().unwrap().doc.slides[0].shapes.len(), doc.slides[0].shapes.len());
    app.run("file.close", json!({"discard":true})).unwrap();
    assert!(app.session.active().is_none());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn service_controls_never_start_an_unconfigured_or_reentrant_helper() {
    let mut app = SlideApp::new(Session::new(), Services::default());
    assert!(command(&mut app, "ui.assistant.updateCheck", &json!({})).unwrap().is_err());
    app.enable_shared_assistant();
    assert!(command(&mut app, "ui.assistant.updateStatus", &json!({})).unwrap().is_ok());
    assert!(command(&mut app, "ui.assistant.updateStatus", &json!({"source":"untrusted"})).unwrap().is_err());
    assert!(command(&mut app, "ui.assistant.send", &json!({"text":"Test"})).unwrap().unwrap_err().contains("active app window"));
    assert!(command(&mut app, "ui.assistant", &json!({"value":"false"})).unwrap().is_err());
}

#[test]
fn dirty_quit_requires_explicit_discard_and_never_changes_the_graph_or_undo_on_refusal() {
    let mut app = SlideApp::new(Session::with_new(), Services::default());
    app.run("shape.insert", json!({"preset":"rect","rect":[10,10,40,40]})).unwrap();
    let graph = app.session.active().unwrap().doc.clone();
    let undo = app.session.active().unwrap().history.undo.len();
    let ctx = egui::Context::default();
    for params in [json!({}), json!({"save":"true"}), json!({"discard":"true"}), json!({"save":true})] {
        let (request, _) = crate::control::ControlRequest::new("app.quit", params);
        match crate::control::handle(&mut app, &ctx, &request) {
            crate::control::Outcome::Done(reply) => assert_eq!(reply["ok"], false),
            _ => panic!("quit must answer normally"),
        }
        assert!(!app.quit_confirmed);
        assert!(std::sync::Arc::ptr_eq(&graph, &app.session.active().unwrap().doc));
        assert_eq!(app.session.active().unwrap().history.undo.len(), undo);
    }
    let (request, _) = crate::control::ControlRequest::new("app.quit", json!({"discard":true}));
    match crate::control::handle(&mut app, &ctx, &request) {
        crate::control::Outcome::Done(reply) => assert_eq!(reply["ok"], true),
        _ => panic!("quit must answer normally"),
    }
    assert!(app.quit_confirmed);
}

#[test]
fn programmatic_missing_file_paths_never_invoke_native_pickers_but_explicit_menu_keeps_its_picker() {
    let picks = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let saves = picks.clone();
    let opens = picks.clone();
    let services = Services {
        pick_save: Some(Box::new(move |_| {
            saves.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            None
        })),
        pick_open: Some(Box::new(move |_| {
            opens.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            None
        })),
        ..Default::default()
    };
    let mut app = SlideApp::new(Session::with_new(), services);
    let original = app.session.active().unwrap().doc.clone();
    let ctx = egui::Context::default();
    for method in ["engine.execute", "command"] {
        for command in ["file.save", "file.saveAs", "file.open", "file.export"] {
            let (request, _) = crate::control::ControlRequest::new(method, json!({"command":command,"params":{}}));
            match crate::control::handle(&mut app, &ctx, &request) {
                crate::control::Outcome::Done(reply) => {
                    assert_eq!(reply["ok"], false, "{command}");
                    assert!(reply["error"].as_str().unwrap().contains("path"));
                }
                _ => panic!("file command must answer normally"),
            }
        }
    }
    for method in ["app.save", "app.export"] {
        let (request, _) = crate::control::ControlRequest::new(method, json!({}));
        match crate::control::handle(&mut app, &ctx, &request) {
            crate::control::Outcome::Done(reply) => assert_eq!(reply["ok"], false),
            _ => panic!("file command must answer normally"),
        }
    }
    assert_eq!(picks.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert!(std::sync::Arc::ptr_eq(&original, &app.session.active().unwrap().doc));
    let (request, _) = crate::control::ControlRequest::new("ui.menu.invoke", json!({"command":"file.saveAs","params":{}}));
    crate::control::handle(&mut app, &ctx, &request);
    assert_eq!(picks.load(std::sync::atomic::Ordering::SeqCst), 1, "explicit menu invocation retains its native picker");
}
