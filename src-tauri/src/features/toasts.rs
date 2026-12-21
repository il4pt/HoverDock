//! Mirrors other apps' Windows notifications in the island. Off until the user turns it on.
//! Texts are only shown. Nothing is saved to disk and nothing is sent anywhere.
use crate::core::Core;
use serde_json::{json, Value};
use std::sync::Arc;

#[cfg(windows)]
mod win {
    use super::*;
    use std::collections::HashSet;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;
    use windows::UI::Notifications::Management::{UserNotificationListener, UserNotificationListenerAccessStatus as Access};
    use windows::UI::Notifications::{KnownNotificationBindings, NotificationKinds, UserNotification};

    static RUNNING: AtomicBool = AtomicBool::new(false);

    pub fn access(ask: bool) -> &'static str {
        let status = UserNotificationListener::Current().and_then(|l| if ask { l.RequestAccessAsync()?.join() } else { l.GetAccessStatus() });
        match status {
            Ok(Access::Allowed) => "allowed",
            Ok(Access::Denied) => "denied",
            Ok(_) => "unspecified",
            Err(_) => "unavailable",
        }
    }

    pub struct Toast {
        pub id: u32,
        pub app: String,
        pub aumid: String,
        pub lines: Vec<String>,
    }

    fn read(n: &UserNotification) -> windows::core::Result<Toast> {
        let info = n.AppInfo()?;
        let binding = n.Notification()?.Visual()?.GetBinding(&KnownNotificationBindings::ToastGeneric()?)?;
        let lines = binding.GetTextElements()?.into_iter().filter_map(|t| t.Text().ok()).map(|t| t.to_string()).collect();
        Ok(Toast { id: n.Id()?, app: info.DisplayInfo()?.DisplayName()?.to_string(), aumid: info.AppUserModelId()?.to_string(), lines })
    }

    pub fn current() -> Option<Vec<Toast>> {
        let list = UserNotificationListener::Current().ok()?.GetNotificationsAsync(NotificationKinds::Toast).ok()?.join().ok()?;
        Some(list.into_iter().filter_map(|n| read(&n).ok()).collect())
    }

    pub fn open(aumid: &str) -> bool {
        if aumid.is_empty() || aumid.chars().any(|c| c.is_control() || c == '"') {
            return false;
        }
        std::process::Command::new("explorer.exe").arg(format!("shell:AppsFolder\\{aumid}")).spawn().is_ok()
    }

    pub fn watch(core: &Arc<Core>) {
        if RUNNING.swap(true, Ordering::SeqCst) {
            return;
        }
        let core = core.clone();
        std::thread::spawn(move || {
            // Notifications that were already there are not news.
            let mut seen: Option<HashSet<u32>> = None;
            while crate::sys::running() && core.setting_b("toastMirror") {
                if let Some(list) = current() {
                    if let Some(old) = &seen {
                        for t in list.iter().filter(|t| !old.contains(&t.id)) {
                            show(&core, t);
                        }
                    }
                    seen = Some(list.iter().map(|t| t.id).collect());
                }
                std::thread::sleep(Duration::from_millis(1500));
            }
            RUNNING.store(false, Ordering::SeqCst);
        });
    }

    fn show(core: &Core, t: &Toast) {
        let muted = core.setting("toastMuted");
        if t.aumid.to_lowercase().contains("hoverdock") || muted.as_array().is_some_and(|l| l.iter().any(|m| m["id"] == t.aumid.as_str())) {
            return;
        }
        if let Some(n) = super::message(&t.app, &t.aumid, &t.lines, core.setting("toastPreview") != false) {
            core.notify(n);
        }
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
fn message(app: &str, aumid: &str, lines: &[String], preview: bool) -> Option<Value> {
    let clean: Vec<String> = lines.iter().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()).collect();
    if clean.is_empty() {
        return None;
    }
    let text: String = if preview { clean.join(": ").chars().take(300).collect() } else { "New notification".into() };
    // Windows already played the app's own sound.
    Some(json!({ "title": app, "text": text, "kind": "message", "quiet": true, "actions": [
        { "type": "open-app", "label": "Open", "aumid": aumid },
        { "type": "mute-app", "label": "Mute app", "aumid": aumid, "name": app }
    ] }))
}

pub fn action(core: &Core, a: &Value) -> bool {
    let aumid = a["aumid"].as_str().unwrap_or("");
    if a["type"] == "mute-app" && !aumid.is_empty() {
        let mut list = core.setting("toastMuted").as_array().cloned().unwrap_or_default();
        if !list.iter().any(|m| m["id"] == aumid) {
            list.push(json!({ "id": aumid, "name": a["name"] }));
            core.update_settings(json!({ "toastMuted": list }));
        }
        return true;
    }
    #[cfg(windows)]
    return win::open(aumid);
    #[cfg(not(windows))]
    false
}

pub fn start(core: &Arc<Core>) {
    #[cfg(windows)]
    if core.setting_b("toastMirror") {
        win::watch(core);
    }
    #[cfg(not(windows))]
    let _ = core;
}

pub fn stop(_core: &Core) {}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], label: &str) -> Option<Result<Value, String>> {
    match ch {
        #[cfg(windows)]
        "toasts:access" => Some(Ok(json!(tokio::task::spawn_blocking(|| win::access(false)).await.unwrap_or("unavailable")))),
        #[cfg(windows)]
        "toasts:set" if label == "menu" => {
            let on = crate::store::arg(args, 0) == true;
            let access = if on { tokio::task::spawn_blocking(|| win::access(true)).await.unwrap_or("unavailable") } else { "off" };
            let on = on && access == "allowed";
            core.update_settings(json!({ "toastMirror": on }));
            if on {
                win::watch(core);
            } else if access == "denied" {
                let _ = open::that_detached("ms-settings:privacy-notifications");
            }
            Some(Ok(json!({ "on": on, "access": access })))
        }
        _ => {
            let _ = (core, args, label);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_the_text_when_asked() {
        let lines = vec!["Ada".to_string(), "  see\nyou ".to_string()];
        assert_eq!(message("Chat", "a!b", &lines, true).unwrap()["text"], "Ada: see you");
        let hidden = message("Chat", "a!b", &lines, false).unwrap();
        assert_eq!(hidden["text"], "New notification");
        assert!(!hidden.to_string().contains("Ada"));
        assert!(message("Chat", "a!b", &[], true).is_none());
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "reads this computer's notification access"]
    fn listener_smoke() {
        println!("access: {}, readable: {:?}", win::access(false), win::current().map(|l| l.len()));
    }
}
