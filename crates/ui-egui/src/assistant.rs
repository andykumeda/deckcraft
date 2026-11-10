//! DeckCraft's small host adapter for the reusable Craft assistant.

use craft_assistant_ui::assistant::{Action, State};
use serde_json::{Value, json};

use crate::SlideApp;

#[cfg(not(target_arch = "wasm32"))]
mod host;
#[cfg(not(target_arch = "wasm32"))]
mod remote;

#[derive(Default)]
pub struct Assistant {
    pub open: bool,
    pub settings: bool,
    pub(crate) ctx: Option<egui::Context>,
    pub widget: State,
    pub enabled: bool,
    #[cfg(not(target_arch = "wasm32"))]
    remote: remote::Remote,
}

impl Drop for Assistant {
    fn drop(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        self.remote.cancel();
    }
}

impl SlideApp {
    /// Attaches the independently installed assistant; providers and settings stay in its helper.
    /// Desktop entry points call this once before startup update checks.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn enable_shared_assistant(&mut self) {
        // The ordinary updater would replace this assistant-enabled build.
        self.disable_update_checks();
        self.assistant.remote.enabled = true;
        self.assistant.enabled = true;
        self.assistant.widget.available = true;
    }
}

/// App updates must preserve chat handoff, document-tool dispatch and unsaved assistant work.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn can_restart_for_update(app: &SlideApp) -> bool {
    if app.assistant.remote.enabled {
        return app.assistant.remote.restart_safe();
    }
    true
}

pub(crate) fn owns_keyboard(app: &SlideApp) -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        app.assistant.remote.enabled && app.assistant.remote.owns_keyboard()
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = app;
        false
    }
}

pub fn commands() -> Vec<Value> {
    vec![
        json!({"id":"ui.assistant","label":"Assistant","location":"Title bar › Assistant","params":"value?: bool","enabled":true}),
        json!({"id":"ui.assistant.settings","label":"Assistant settings","location":"Assistant › Settings","params":"{}","enabled":true}),
        json!({"id":"ui.assistant.send","label":"Send assistant prompt","location":"Agents","params":"text: string; files?: array of exact paths","enabled":cfg!(not(target_arch="wasm32"))}),
        json!({"id":"ui.assistant.newChat","label":"New assistant chat","location":"Agents","params":"{}","enabled":cfg!(not(target_arch="wasm32"))}),
        json!({"id":"ui.assistant.stop","label":"Stop assistant","location":"Agents","params":"{}","enabled":true}),
        json!({"id":"ui.assistant.status","label":"Assistant status","location":"Agents","params":"{}","enabled":true}),
        json!({"id":"ui.assistant.updateCheck","label":"Check shared assistant updates","location":"Agents","params":"{}","enabled":cfg!(not(target_arch="wasm32"))}),
        json!({"id":"ui.assistant.updateInstall","label":"Install offered shared assistant update","location":"Agents","params":"{}","enabled":cfg!(not(target_arch="wasm32"))}),
        json!({"id":"ui.assistant.updateStatus","label":"Shared assistant update status","location":"Agents","params":"{}","enabled":cfg!(not(target_arch="wasm32"))}),
        json!({"id":"ui.assistant.reloadComponent","label":"Reload shared assistant component","location":"Agents","params":"{}","enabled":cfg!(not(target_arch="wasm32"))}),
    ]
}

pub(crate) fn command(app: &mut SlideApp, id: &str, params: &Value) -> Option<Result<Value, String>> {
    if !id.starts_with("ui.assistant") {
        return None;
    }
    if matches!(id, "ui.assistant.updateCheck" | "ui.assistant.updateInstall" | "ui.assistant.updateStatus" | "ui.assistant.reloadComponent") {
        if !params.as_object().is_some_and(serde_json::Map::is_empty) {
            return Some(Err("This assistant service command takes an empty parameter object.".into()));
        }
        #[cfg(not(target_arch = "wasm32"))]
        return Some(remote::service_command(app, id));
        #[cfg(target_arch = "wasm32")]
        return Some(Err("The shared assistant is available in the desktop app.".into()));
    }
    let result = match id {
        "ui.assistant" => {
            if params.get("value").is_some_and(|value| !value.is_boolean()) {
                return Some(Err("value must be true or false".into()));
            }
            app.assistant.open = params.get("value").and_then(Value::as_bool).unwrap_or(!app.assistant.open);
            app.assistant.settings = false;
            ensure_loaded(app);
            Ok(json!({"open":app.assistant.open}))
        }
        "ui.assistant.settings" => {
            app.assistant.settings = true;
            app.assistant.open = true;
            ensure_loaded(app);
            Ok(json!({"open":true,"settings":true}))
        }
        "ui.assistant.send" => {
            let Some(text) = params.get("text").and_then(Value::as_str).filter(|s| !s.trim().is_empty()) else {
                return Some(Err("give a nonempty text prompt".into()));
            };
            if let Some(files) = params.get("files") {
                let Some(files) = files.as_array().filter(|files| files.len() <= 32) else {
                    return Some(Err("files must contain at most 32 exact file paths".into()));
                };
                let Some(files) = files.iter().map(|v| v.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>() else {
                    return Some(Err("file paths must be strings".into()));
                };
                app.assistant.widget.authorized_files = files;
            }
            app.assistant.open = true;
            action(app, Action::Send(text.into())).map(|()| json!({"started":true}))
        }
        "ui.assistant.newChat" => action(app, Action::NewChat).map(|()| json!({"started":true})),
        "ui.assistant.stop" => action(app, Action::Stop).map(|()| json!({"stopped":true})),
        "ui.assistant.status" => Ok(
            json!({"open":app.assistant.open,"busy":app.assistant.widget.busy,"available":app.assistant.enabled,"settingsBusy":app.assistant.widget.settings.busy,"chatId":app.assistant.widget.active_chat,"model":app.assistant.widget.chat_route,"chatModel":app.assistant.widget.chat_route,"controlModel":app.assistant.widget.chat_route,"status":app.assistant.widget.status,"error":app.assistant.widget.error}),
        ),
        _ => Err("unknown assistant command".into()),
    };
    Some(result)
}

pub fn pane(app: &mut SlideApp, ui: &mut egui::Ui) {
    #[cfg(not(target_arch = "wasm32"))]
    if app.assistant.remote.enabled {
        remote::show(app, ui, app.assistant.settings);
        return;
    }
    ui.label("The assistant is available in the desktop app.");
}

fn ensure_loaded(app: &mut SlideApp) {
    #[cfg(not(target_arch = "wasm32"))]
    if app.assistant.remote.enabled {
        remote::ensure_loaded(app);
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = app;
    #[cfg(target_arch = "wasm32")]
    let _ = app;
}

fn action(app: &mut SlideApp, action: Action) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    if app.assistant.remote.enabled {
        return remote::action(app, action);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (app, action);
        Err("The shared assistant is not enabled in this app host.".into())
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (app, action);
        Err("The assistant is available in the desktop app.".into())
    }
}

pub(crate) fn poll(app: &mut SlideApp, ctx: &egui::Context) {
    #[cfg(not(target_arch = "wasm32"))]
    if app.assistant.remote.enabled {
        remote::poll(app, ctx);
        return;
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (app, ctx);
    #[cfg(target_arch = "wasm32")]
    let _ = (app, ctx);
}

#[cfg(test)]
mod tests;
