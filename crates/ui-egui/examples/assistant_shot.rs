//! Offscreen QA for the real DeckCraft window and optionally the installed shared assistant.
//! `cargo run -p deckcraft-ui-egui --example assistant_shot -- script.jsonl`
//! JSON lines: `{ "assistant": true, "width": 1440 }`, ordinary control requests,
//! `{ "wait": 2000 }` and `{ "shot": "/absolute/path.png" }`. Uses only a synthetic sample.
use deckcraft_engine::Session;
use deckcraft_ui_egui::{ControlRequest, Services, SlideApp};
use serde_json::Value;
use std::io::Read as _;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).ok_or("usage: assistant_shot script.jsonl")?;
    let mut text = String::new();
    std::fs::File::open(path)?.take((1 << 20) + 1).read_to_string(&mut text)?;
    if text.len() > 1 << 20 {
        return Err("QA script must be at most 1 MiB".into());
    }
    let lines = text.lines().filter(|line| !line.trim().is_empty()).map(serde_json::from_str::<Value>).collect::<Result<Vec<_>, _>>()?;
    let width = lines.iter().find_map(|line| line.get("width").and_then(Value::as_f64)).unwrap_or(1440.0);
    let height = lines.iter().find_map(|line| line.get("height").and_then(Value::as_f64)).unwrap_or(900.0);
    if !(320.0..=2000.0).contains(&width) || !(320.0..=1200.0).contains(&height) {
        return Err("window dimensions are out of range".into());
    }
    let mut session = Session::new();
    deckcraft_engine::sample::open_sample(&mut session)?;
    let (sender, receiver) = mpsc::channel();
    let mut app = SlideApp::new(session, Services::default()).with_control(receiver);
    #[cfg(not(target_arch = "wasm32"))]
    if lines.iter().any(|line| line.get("assistant").and_then(Value::as_bool) == Some(true)) {
        app.enable_shared_assistant();
    }
    let ready = Arc::new(AtomicBool::new(false));
    let gate = ready.clone();
    let mut harness =
        egui_kittest::Harness::builder().with_size(egui::vec2(width as f32, height as f32)).with_pixels_per_point(2.0).wgpu().build_ui_state(
            move |ui, app: &mut SlideApp| {
                if gate.load(Ordering::SeqCst) {
                    app.logic(ui.ctx());
                    app.ui(ui);
                }
            },
            app,
        );
    deckcraft_ui_egui::install_ime_pass_hooks(&harness.ctx);
    harness.input_mut().max_texture_side = Some(8192);
    ready.store(true, Ordering::SeqCst);
    harness.run_steps(6);
    for line in lines {
        if let Some(path) = line.get("shot").and_then(Value::as_str) {
            if !std::path::Path::new(path).is_absolute() {
                return Err("screenshot path must be absolute".into());
            }
            harness.run_steps(4);
            harness.render()?.save(path)?;
            println!("Saved {path}");
        } else if let Some(ms) = line.get("wait").and_then(Value::as_u64) {
            if ms > 120_000 {
                return Err("wait may not exceed 120000 milliseconds".into());
            }
            let until = Instant::now() + Duration::from_millis(ms);
            while Instant::now() < until {
                harness.step();
                std::thread::sleep(Duration::from_millis(16));
            }
        } else if let Some(method) = line.get("method").and_then(Value::as_str) {
            let (request, response) = ControlRequest::new(method, line.get("params").cloned().unwrap_or_default());
            sender.send(request)?;
            let until = Instant::now() + Duration::from_secs(30);
            loop {
                harness.step();
                match response.try_recv() {
                    Ok(reply) => {
                        if reply.get("ok").and_then(Value::as_bool) != Some(true) {
                            return Err(format!("{method}: {}", reply.get("error").unwrap_or(&Value::Null)).into());
                        }
                        println!("{method}: ok");
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) if Instant::now() < until => std::thread::sleep(Duration::from_millis(16)),
                    Err(error) => return Err(format!("{method}: {error}").into()),
                }
            }
        }
    }
    Ok(())
}
