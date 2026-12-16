use crate::core::Core;
use serde_json::{json, Value};
use std::sync::Arc;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

const RELEASES: &str = include_str!("releases.json");

fn releases() -> Vec<Value> {
    serde_json::from_str(RELEASES).unwrap_or_default()
}

fn cmp(a: &str, b: &str) -> std::cmp::Ordering {
    let p = |s: &str| s.split('.').map(|x| x.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>();
    let (x, y) = (p(a), p(b));
    for i in 0..3 {
        let o = x.get(i).unwrap_or(&0).cmp(y.get(i).unwrap_or(&0));
        if o.is_ne() {
            return o;
        }
    }
    std::cmp::Ordering::Equal
}

pub fn version(core: &Core) -> String {
    core.app.package_info().version.to_string()
}

fn notes_for(now: &str, from: Option<&str>) -> Vec<Value> {
    releases().into_iter().filter(|r| {
        let v = r["version"].as_str().unwrap_or("0");
        cmp(v, now).is_le() && from.map(|f| cmp(v, f).is_gt()).unwrap_or(true)
    }).collect()
}

pub fn open(core: &Core) {
    if let Some(w) = core.app.get_webview_window("whatsnew") {
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    let _ = WebviewWindowBuilder::new(&core.app, "whatsnew", WebviewUrl::App("renderer/whatsnew.html".into()))
        .title("What's new in HoverDock 4.0")
        .inner_size(560.0, 660.0)
        .center()
        .decorations(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .background_color(tauri::window::Color(16, 16, 20, 255))
        .build();
}

pub fn check_on_start(core: &Arc<Core>) {
    let now = version(core);
    let seen = core.setting("lastSeenVersion").as_str().map(String::from);
    if seen.as_deref() == Some(now.as_str()) {
        return;
    }
    let show = (seen.is_some() || core.had_config) && !notes_for(&now, seen.as_deref()).is_empty();
    core.update_settings(json!({ "lastSeenVersion": now, "whatsNewFrom": seen }));
    if show {
        let c = core.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(3500));
            let c2 = c.clone();
            let _ = c.app.run_on_main_thread(move || open(&c2));
        });
    }
}

pub fn start(_core: &Arc<Core>) {}

pub fn stop(_core: &Core) {}

pub async fn handle(core: &Arc<Core>, ch: &str, _args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    let out = match ch {
        "whatsnew:get" => {
            let now = version(core);
            let from = core.setting("whatsNewFrom").as_str().map(String::from);
            let fresh = notes_for(&now, from.as_deref());
            let all = notes_for(&now, None);
            json!({ "version": now, "releases": if fresh.is_empty() { all.iter().take(1).cloned().collect() } else { fresh }, "older": all })
        }
        "whatsnew:open" => {
            let c = core.clone();
            let _ = core.app.run_on_main_thread(move || open(&c));
            Value::Null
        }
        "whatsnew:close" => {
            if let Some(w) = core.app.get_webview_window("whatsnew") {
                let _ = w.close();
            }
            Value::Null
        }
        "whatsnew:changelog" => {
            let _ = open::that_detached("https://hoverdock.wtf/docs/changelog.html");
            Value::Null
        }
        _ => return None,
    };
    Some(Ok(out))
}
