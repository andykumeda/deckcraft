//! The side panel is an MCP client of the same live GUI backend used by external clients.

use std::sync::mpsc;
use std::time::{Duration, Instant};

use craft_ai_core::assistant::{Target, ToolCall, ToolDefinition};
use craft_ai_core::{AiError, ErrorKind};
use craft_ai_native::{Cancellation, ToolHost};
use deckcraft_mcp::{Backend, Server};
use serde_json::{Value, json};

use crate::{SlideApp, control};

pub(super) struct Pending {
    request: control::ControlRequest,
    cancel: Cancellation,
    expires: Instant,
}

/// Keep tool-owned changes in the turn, and stop before writing into user-changed work.
pub(super) struct Guard {
    target: Target,
    current: Option<(u64, u64, deckcraft_engine::Selection)>,
}

impl Guard {
    pub(super) fn target(&self) -> Target {
        self.target.clone()
    }
    pub(super) fn new(app: &SlideApp) -> Self {
        let target = app
            .session
            .active()
            .map(|doc| Target { id: doc.uid.to_string(), revision: doc.revision })
            .unwrap_or(Target { id: "none".into(), revision: 0 });
        let mut guard = Self { target, current: None };
        guard.refresh(app);
        guard
    }
    fn refresh(&mut self, app: &SlideApp) {
        self.current = app.session.active().map(|doc| (doc.uid, doc.revision, doc.selection.clone()));
    }
    fn check(&self, app: &SlideApp) -> Result<(), String> {
        let current = match (&self.current, app.session.active()) {
            (None, None) => true,
            (Some((uid, revision, selection)), Some(doc)) => *uid == doc.uid && *revision == doc.revision && selection == &doc.selection,
            _ => false,
        };
        if current {
            Ok(())
        } else {
            Err("The active presentation, selection or edits changed outside this assistant turn. Start a new request to inspect the current work; no action was executed.".into())
        }
    }
}

struct Channel {
    sender: mpsc::Sender<Pending>,
    cancel: Cancellation,
    wake: egui::Context,
    timeout: Duration,
}

impl Backend for Channel {
    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.cancel.check().map_err(|e| e.to_string())?;
        let (request, receiver) = control::ControlRequest::new(method, params);
        let expires = Instant::now().checked_add(self.timeout).ok_or("assistant timeout is too large")?;
        self.sender
            .send(Pending { request, cancel: self.cancel.clone(), expires })
            .map_err(|_| "the app stopped answering; the command outcome is unknown and will not be replayed")?;
        self.wake.request_repaint();
        loop {
            self.cancel.check().map_err(|e| e.to_string())?;
            match receiver.recv_timeout(Duration::from_millis(50)) {
                Ok(value) => {
                    return if value.get("ok").and_then(Value::as_bool) == Some(true) {
                        Ok(value.get("result").cloned().unwrap_or(Value::Null))
                    } else {
                        Err(value.get("error").and_then(Value::as_str).unwrap_or("control request failed").to_owned())
                    };
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    self.cancel.cancel();
                    return Err("the app stopped answering; the command outcome is unknown and will not be replayed".into());
                }
                Err(mpsc::RecvTimeoutError::Timeout) if Instant::now() >= expires => {
                    self.cancel.cancel();
                    return Err("the app did not answer; the command outcome is unknown and will not be replayed".into());
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }
    fn has_ui(&self) -> bool {
        true
    }
    fn describe(&self) -> String {
        "connected to the DeckCraft app through private assistant pipes".into()
    }
}

pub(super) struct McpHost {
    server: Server,
}

impl McpHost {
    pub(super) fn new(sender: mpsc::Sender<Pending>, cancel: Cancellation, wake: egui::Context, timeout: Duration) -> Self {
        let mut server = Server::new(Box::new(Channel { sender, cancel, wake, timeout }));
        server.handle(json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":deckcraft_mcp::PROTOCOL_VERSION,"capabilities":{},"clientInfo":{"name":"craft-assistant","version":"1"}}}));
        server.handle(json!({"jsonrpc":"2.0","method":"notifications/initialized"}));
        Self { server }
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value, AiError> {
        let reply = self
            .server
            .handle(json!({"jsonrpc":"2.0","id":2,"method":method,"params":params}))
            .ok_or_else(|| AiError::invalid("MCP did not answer"))?;
        if let Some(error) = reply.get("error") {
            return Err(AiError::new(ErrorKind::Provider, error.to_string()));
        }
        reply.get("result").cloned().ok_or_else(|| AiError::invalid("invalid MCP response"))
    }
}

impl ToolHost for McpHost {
    fn tools(&mut self, _target: &Target, cancel: &Cancellation) -> Result<Vec<ToolDefinition>, AiError> {
        cancel.check()?;
        let result = self.request("tools/list", json!({}))?;
        let tools = result.get("tools").and_then(Value::as_array).ok_or_else(|| AiError::invalid("MCP returned an invalid tool catalog"))?;
        tools.iter().map(ToolDefinition::from_mcp).collect()
    }
    fn call(&mut self, _target: &Target, call: &ToolCall, cancel: &Cancellation) -> Result<Value, AiError> {
        cancel.check()?;
        let result = self.request("tools/call", json!({"name":call.name,"arguments":call.arguments}));
        cancel.check()?;
        result
    }
}

pub(super) fn dispatch(app: &mut SlideApp, ctx: &egui::Context, guard: &mut Guard, pending: Pending) -> Result<(), String> {
    if pending.cancel.is_cancelled() || Instant::now() >= pending.expires {
        pending.cancel.cancel();
        let _ = pending.request.reply.send(json!({"ok":false,"error":"assistant request expired or was stopped before execution"}));
        return Ok(());
    }
    // The helper must not drive its own panel, turn lifecycle, or component updater through
    // generic MCP commands. External control requests do not pass through this assistant host.
    if matches!(pending.request.method.as_str(), "engine.execute" | "ui.menu.invoke" | "command")
        && pending
            .request
            .params
            .get("command")
            .and_then(Value::as_str)
            .or_else(|| pending.request.params.get("id").and_then(Value::as_str))
            .is_some_and(|id| id == "ui.assistant" || id.starts_with("ui.assistant."))
    {
        let _ = pending.request.reply.send(json!({"ok":false,"error":"The assistant cannot control its own panel or service."}));
        return Ok(());
    }
    // Queued UI input cannot yet retain the assistant turn's selection until consumption.
    if matches!(pending.request.method.as_str(), "ui.ime" | "ui.move" | "ui.click" | "ui.drag")
        || (pending.request.method == "ui.key" && app.show.as_ref().is_some_and(|show| !show.ended))
    {
        let _ = pending.request.reply.send(json!({"ok":false,"error":"Assistant visual input is unavailable because its selection may change before execution. Use document commands instead."}));
        return Ok(());
    }
    if let Err(error) = guard.check(app) {
        pending.cancel.cancel();
        let _ = pending.request.reply.send(json!({"ok":false,"error":error}));
        return Err(error);
    }
    app.dispatch_control_request(ctx, &pending.request);
    guard.refresh(app);
    Ok(())
}

#[cfg(test)]
#[path = "host_tests.rs"]
mod tests;
