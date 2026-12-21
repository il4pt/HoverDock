//! A teleprompter that scrolls under the camera and stays out of screen recordings.
use crate::core::Core;
use crate::store::{arg, Store};
use once_cell::sync::OnceCell;
use serde_json::{json, Value};
use std::sync::Arc;
use tauri::{Emitter, Manager};

static STORE: OnceCell<Arc<Store>> = OnceCell::new();
const MAX_TEXT: usize = 60_000;

fn defaults() -> Value {
    json!({ "text": "", "speed": 40, "size": 30, "hidden": true })
}

fn get() -> Value {
    STORE.get().map(|s| s.get()).unwrap_or_else(defaults)
}

fn clean(cur: &Value, patch: &Value) -> Value {
    let num = |k: &str, lo: f64, hi: f64| {
        let v = patch[k].as_f64().or(cur[k].as_f64()).or(defaults()[k].as_f64()).unwrap_or(lo);
        json!(v.clamp(lo, hi).round())
    };
    json!({
        "text": patch["text"].as_str().or(cur["text"].as_str()).unwrap_or("").chars().take(MAX_TEXT).collect::<String>(),
        "speed": num("speed", 10.0, 160.0),
        "size": num("size", 16.0, 72.0),
        "hidden": patch["hidden"].as_bool().or(cur["hidden"].as_bool()).unwrap_or(true)
    })
}

fn open(core: &Arc<Core>) {
    let c = core.clone();
    let _ = core.app.run_on_main_thread(move || {
        if let Some(w) = c.app.get_webview_window("prompter") {
            let _ = w.set_focus();
            return;
        }
        let (b, _) = crate::wins::primary(&c.app);
        let (w, h) = (680.0f64.min(b.w), 230.0);
        let r = crate::wins::Rect { x: b.x + (b.w - w) / 2.0, y: b.y + 40.0, w, h };
        if let Ok(win) = crate::wins::overlay(&c.app, "prompter", "prompter.html", r, true) {
            let _ = win.set_content_protected(get()["hidden"] != false);
            let _ = win.show();
            let _ = win.set_focus();
        }
    });
}

pub fn start(core: &Arc<Core>) {
    let _ = STORE.set(Store::open(core.data.join("prompter.json"), defaults()));
}

pub fn stop(_core: &Core) {
    if let Some(s) = STORE.get() {
        s.flush();
    }
}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], label: &str) -> Option<Result<Value, String>> {
    if !ch.starts_with("prompter:") || !matches!(label, "menu" | "prompter" | "island") {
        return None;
    }
    Some(Ok(match ch {
        "prompter:get" => get(),
        "prompter:save" => {
            let next = clean(&get(), &arg(args, 0));
            if let Some(s) = STORE.get() {
                s.set(next.clone());
            }
            if let Some(w) = core.app.get_webview_window("prompter") {
                let _ = w.set_content_protected(next["hidden"] != false);
            }
            let _ = core.app.emit("prompter", next.clone());
            next
        }
        "prompter:open" => {
            open(core);
            Value::Null
        }
        "prompter:close" => {
            if let Some(w) = core.app.get_webview_window("prompter") {
                let _ = w.close();
            }
            Value::Null
        }
        _ => return None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_values_in_range() {
        let v = clean(&defaults(), &json!({ "speed": 900, "text": "hi" }));
        assert_eq!((v["speed"].as_f64(), v["size"].as_f64()), (Some(160.0), Some(30.0)));
        assert_eq!(clean(&v, &json!({ "hidden": false }))["text"], "hi");
    }
}
