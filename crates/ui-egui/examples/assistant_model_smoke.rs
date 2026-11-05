//! Explicit live-provider acceptance, using only an owned synthetic deck and supplied private AI store.
//! Set CRAFT_AI_CONFIG_DIR/CRAFT_CODEX_WORKSPACE, then pass an absolute artifact directory.
use deckcraft_engine::Session;
use deckcraft_model::ShapeId;
use deckcraft_ui_egui::{Services, SlideApp};
use serde_json::json;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

type Harness = egui_kittest::Harness<'static, SlideApp>;
fn step(h: &mut Harness) {
    let mut raw = std::mem::take(h.input_mut());
    let ctx = h.ctx.clone();
    h.state_mut().raw_input_hook(&ctx, &mut raw);
    *h.input_mut() = raw;
    h.step();
}
fn wait(h: &mut Harness, seconds: u64, done: impl Fn(&SlideApp) -> bool) -> Result<(), Box<dyn std::error::Error>> {
    let until = Instant::now() + Duration::from_secs(seconds);
    loop {
        step(h);
        if let Some(error) = &h.state().assistant.widget.error {
            return Err(error.clone().into());
        }
        if done(h.state()) {
            return Ok(());
        }
        if Instant::now() >= until {
            return Err("live assistant acceptance timed out".into());
        }
        std::thread::sleep(Duration::from_millis(16));
    }
}
fn text(app: &SlideApp, id: ShapeId) -> Option<String> {
    app.session.active()?.shape(id)?.text.as_ref().map(|body| body.text())
}
fn require(value: bool, why: &str) -> Result<(), Box<dyn std::error::Error>> {
    if value { Ok(()) } else { Err(why.to_owned().into()) }
}
fn shot(h: &mut Harness, path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    for _ in 0..4 {
        step(h);
    }
    h.render()?.save(path)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::path::PathBuf::from(std::env::args_os().nth(1).ok_or("pass an owned absolute artifact directory")?);
    require(folder.is_absolute(), "artifact directory must be absolute")?;
    std::fs::create_dir_all(&folder)?;
    let store = craft_ai_native::storage::SharedStore::new(craft_ai_native::storage::SharedStore::default_root()?);
    let config = store.load()?;
    let app_id = craft_ai_core::AppId::new("deckcraft")?;
    let selected = config
        .apps
        .get(&app_id)
        .and_then(|app| app.overrides.iter().find(|binding| binding.role.as_str() == "assistant.chat"))
        .ok_or("set isolated DeckCraft assistant.chat binding before acceptance")?;
    require(selected.model.as_str() == "gpt-6.1-terra", "acceptance requires the configured gpt-6.1-terra")?;
    require(
        config.connections.iter().any(|connection| connection.id == selected.connection && connection.provider == "codex" && connection.enabled),
        "acceptance requires the existing enabled Codex connection",
    )?;
    let mut app = SlideApp::new(Session::with_new(), Services::default());
    app.run("shape.insert", json!({"preset":"rect","rect":[30,40,200,50],"text":"Preserve original work"}))?;
    let original = app.session.active().ok_or("missing original")?;
    let original_uid = original.uid;
    let original_graph = original.doc.clone();
    let original_undo = original.history.undo.len();
    app.run("file.new", json!({}))?;
    let target = app.session.active().ok_or("missing target")?;
    let target_uid = target.uid;
    let title_id = target.current_slide().and_then(|slide| slide.shapes.first()).map(|shape| shape.id).ok_or("missing title")?;
    app.run("text.set", json!({"id":title_id.0,"text":"Before assistant"}))?;
    app.enable_shared_assistant();
    app.ui.tab = "View".into();
    app.run("ui.assistant", json!({"value":true}))?;
    let ready = Arc::new(AtomicBool::new(false));
    let gate = ready.clone();
    let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(1440.0, 900.0)).with_pixels_per_point(2.0).wgpu().build_ui_state(
        move |ui, app: &mut SlideApp| {
            if gate.load(Ordering::SeqCst) {
                app.logic(ui.ctx());
                app.ui(ui);
            }
        },
        app,
    );
    deckcraft_ui_egui::install_ime_pass_hooks(&h.ctx);
    h.input_mut().max_texture_side = Some(8192);
    ready.store(true, Ordering::SeqCst);
    wait(&mut h, 120, |app| !app.assistant.widget.chat_route.is_empty() && !app.assistant.widget.settings.busy)?;
    let model = h.state().assistant.widget.chat_route.clone();
    require(model.to_lowercase().contains("terra"), "effective model does not match Terra")?;
    shot(&mut h, &folder.join("before.png"))?;
    let prompt = format!(
        "Use only DeckCraft MCP tools for this synthetic acceptance. Inspect the active slide, then replace the title shape ID {} whose text is 'Before assistant' with exactly 'DeckCraft assistant verified'. Do not change formatting, create or close presentations, save files, or touch the other open presentation. Make the visible edit now, then finish briefly.",
        title_id.0
    );
    let started = Instant::now();
    h.state_mut().run("ui.assistant.send", json!({"text":prompt}))?;
    wait(&mut h, 180, |app| !app.assistant.widget.busy)?;
    let elapsed = started.elapsed().as_millis();
    require(h.state().session.active().is_some_and(|doc| doc.uid == target_uid), "model switched the active presentation")?;
    require(text(h.state(), title_id).as_deref() == Some("DeckCraft assistant verified"), "model did not make the exact visible edit")?;
    shot(&mut h, &folder.join("after.png"))?;
    h.state_mut().run("edit.undo", json!({}))?;
    require(text(h.state(), title_id).as_deref() == Some("Before assistant"), "one normal Undo did not restore the title")?;
    shot(&mut h, &folder.join("undo.png"))?;
    h.state_mut().run("edit.redo", json!({}))?;
    require(text(h.state(), title_id).as_deref() == Some("DeckCraft assistant verified"), "Redo did not restore the assistant edit")?;
    let path = folder.join("synthetic.deckcraft");
    h.state_mut().run("file.save", json!({"path":path}))?;
    h.state_mut().run("file.open", json!({"path":path}))?;
    require(text(h.state(), title_id).as_deref() == Some("DeckCraft assistant verified"), "saved/reopened title differs")?;
    h.state_mut().run("file.export", json!({"path":folder.join("slide.png"),"format":"png","scale":1.0}))?;
    shot(&mut h, &folder.join("reopened.png"))?;
    let original = h.state().session.documents().iter().find(|doc| doc.uid == original_uid).ok_or("original presentation was lost")?;
    require(
        original.is_dirty() && Arc::ptr_eq(&original_graph, &original.doc) && original.history.undo.len() == original_undo,
        "original dirty presentation or Undo changed",
    )?;
    let helper = h.state_mut().run("ui.assistant.updateStatus", json!({}))?;
    let receipt = json!({"ok":true,"configuredModel":"gpt-6.1-terra","effectiveModel":model,"provider":"codex","helper":helper,"elapsedMs":elapsed,"visibleEdit":true,"undo":true,"redo":true,"saveReopen":true,"render":true,"priorDirtyGraphAndUndoPreserved":true});
    std::fs::write(folder.join("receipt.json"), serde_json::to_vec_pretty(&receipt)?)?;
    println!("{}", receipt);
    Ok(())
}
