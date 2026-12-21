//! Global shortcuts the user can change. Clips and Voice register their own keys.
use crate::core::Core;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicU32, Ordering},
    Arc,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

/// Name and default keys. An empty default leaves the action without a shortcut.
/// macOS gets Control + Option: Command + Option + Space and V already belong to Finder.
const ACTIONS: &[(&str, &str)] = &[
    ("island", "Ctrl+Alt+Space"),
    ("palette", "Ctrl+Alt+K"),
    ("clipboard", "Ctrl+Alt+V"),
    ("wheel", "Ctrl+Alt+Q"),
    #[cfg(windows)]
    ("ocr", "Alt+Shift+T"),
    ("play", ""),
    ("tasks", ""),
    ("focus", ""),
    ("assistant", ""),
    ("shelf", ""),
    ("prompter", ""),
    ("awake", ""),
];

static ACTIVE: Mutex<Vec<(&str, Shortcut)>> = Mutex::new(Vec::new());
static TAKEN: Mutex<Vec<&str>> = Mutex::new(Vec::new());
static PAUSE: AtomicU32 = AtomicU32::new(0);

fn default_of(id: &str) -> Option<(&'static str, &'static str)> {
    ACTIONS.iter().find(|a| a.0 == id).copied()
}

fn chosen(saved: &Value, id: &str) -> String {
    saved[id].as_str().map(String::from).unwrap_or_else(|| default_of(id).map(|a| a.1).unwrap_or("").to_string())
}

pub fn parse(keys: &str) -> Option<Shortcut> {
    super::voice::to_shortcut(keys).parse().ok()
}

/// Ctrl + Alt is also AltGr. On many keyboards that types a character, such as @ or €.
#[cfg(windows)]
fn types(sc: &Shortcut) -> Option<String> {
    use tauri_plugin_global_shortcut::Modifiers;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, MapVirtualKeyExW, ToUnicodeEx, MAPVK_VK_TO_VSC, VK_CONTROL, VK_MENU, VK_SHIFT};
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    if !sc.mods.contains(Modifiers::CONTROL | Modifiers::ALT) || sc.mods.contains(Modifiers::SUPER) {
        return None;
    }
    let name = sc.key.to_string();
    let vk = name.strip_prefix("Key").or(name.strip_prefix("Digit"))?.bytes().next()? as u32;
    unsafe {
        let layout = GetKeyboardLayout(GetWindowThreadProcessId(GetForegroundWindow(), None));
        let mut down = [0u8; 256];
        down[VK_CONTROL.0 as usize] = 0x80;
        down[VK_MENU.0 as usize] = 0x80;
        if sc.mods.contains(Modifiers::SHIFT) {
            down[VK_SHIFT.0 as usize] = 0x80;
        }
        let mut out = [0u16; 8];
        // Flag 4 keeps the keyboard state as it is.
        let n = ToUnicodeEx(vk, MapVirtualKeyExW(vk, MAPVK_VK_TO_VSC, Some(layout)), &down, &mut out, 4, Some(layout));
        let text = String::from_utf16_lossy(&out[..n.unsigned_abs().min(8) as usize]);
        (n != 0 && !text.chars().any(|c| c.is_control() || c.is_whitespace())).then_some(text)
    }
}
#[cfg(not(windows))]
fn types(_: &Shortcut) -> Option<String> {
    None
}

pub fn view(core: &Core) -> Value {
    let saved = core.setting("shortcuts");
    let taken = TAKEN.lock().clone();
    json!(ACTIONS.iter().map(|&(id, default)| {
        let keys = chosen(&saved, id);
        json!({ "id": id, "keys": keys, "default": default, "taken": taken.contains(&id), "types": parse(&keys).as_ref().and_then(types) })
    }).collect::<Vec<_>>())
}

/// The keys of one action, for example for the tray menu.
pub fn of(core: &Core, id: &str) -> String {
    chosen(&core.setting("shortcuts"), id)
}

fn release(core: &Core) {
    for (_, sc) in ACTIVE.lock().drain(..) {
        let _ = core.app.global_shortcut().unregister(sc);
    }
}

pub fn register(core: &Arc<Core>) {
    release(core);
    let saved = core.setting("shortcuts");
    let mut taken = Vec::new();
    for &(id, _) in ACTIONS {
        let Some(sc) = parse(&chosen(&saved, id)) else { continue };
        match core.app.global_shortcut().register(sc) {
            Ok(_) => ACTIVE.lock().push((id, sc)),
            Err(_) => taken.push(id),
        }
    }
    *TAKEN.lock() = taken;
}

/// Registered shortcuts never reach the page, so all of them rest while the user picks new keys.
fn pause(core: &Arc<Core>, on: bool) {
    let turn = PAUSE.fetch_add(1, Ordering::SeqCst) + 1;
    if !on {
        resume(core);
        return;
    }
    release(core);
    super::voice::release_hotkeys(core);
    super::recorder::release_hotkeys(core);
    let c = core.clone();
    // A closed window cannot ask for them back.
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(20));
        if PAUSE.load(Ordering::SeqCst) == turn {
            resume(&c);
        }
    });
}

fn resume(core: &Arc<Core>) {
    register(core);
    super::voice::register_hotkeys(core);
    super::recorder::register_hotkeys(core);
}

fn conflict(saved: &Value, id: &str, sc: &Shortcut) -> Option<&'static str> {
    ACTIONS.iter().map(|a| a.0).find(|other| *other != id && parse(&chosen(saved, other)).is_some_and(|o| o.id() == sc.id()))
}

fn set(core: &Arc<Core>, id: &str, keys: &str) -> Result<Value, String> {
    let (id, _) = default_of(id).ok_or("Unknown action")?;
    if !keys.is_empty() {
        let sc = parse(keys).ok_or("This key cannot be used")?;
        let gs = core.app.global_shortcut();
        let mine = ACTIVE.lock().iter().any(|(a, s)| *a == id && s.id() == sc.id());
        if conflict(&core.setting("shortcuts"), id, &sc).is_some() || (!mine && gs.is_registered(sc)) {
            return Err("HoverDock already uses these keys".into());
        }
        if !mine {
            gs.register(sc).map_err(|_| "Another app already uses these keys")?;
            let _ = gs.unregister(sc);
        }
    }
    core.update_settings(json!({ "shortcuts": { id: keys } }));
    register(core);
    crate::tray::update(core);
    let now = view(core);
    core.broadcast("keys", now.clone());
    Ok(now)
}

pub fn on_release(core: &Core, sc: &Shortcut) {
    use tauri::Emitter;
    if ACTIVE.lock().iter().any(|(id, s)| *id == "wheel" && s.id() == sc.id()) {
        crate::plus::RELEASE.store(true, Ordering::Relaxed);
        let _ = core.app.emit_to("wheel", "wheel:release", ());
    }
}

pub fn on_shortcut(core: &Arc<Core>, sc: &Shortcut) {
    let Some(id) = ACTIVE.lock().iter().find(|(_, s)| s.id() == sc.id()).map(|a| a.0) else { return };
    match id {
        "island" => core.toggle_island(Value::Null),
        "palette" => core.toggle_island(json!({ "palette": true })),
        "wheel" => crate::wheel::toggle(core),
        #[cfg(windows)]
        "ocr" => super::ocr::pick(core),
        "awake" => {
            let on = !core.setting_b("keepAwake");
            core.update_settings(json!({ "keepAwake": on }));
            core.apply_keep_awake();
            crate::tray::update(core);
        }
        "play" | "prompter" => {
            let c = core.clone();
            tauri::async_runtime::spawn(async move {
                let _ = if id == "play" { super::dispatch(&c, "media:cmd", &[json!("toggle")], "island").await } else { super::dispatch(&c, "prompter:open", &[], "island").await };
            });
        }
        tab => core.toggle_island(json!({ "tab": tab })),
    }
}

pub fn start(_core: &Arc<Core>) {}
pub fn stop(core: &Core) {
    release(core);
}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], label: &str) -> Option<Result<Value, String>> {
    let a = args.first().cloned().unwrap_or(Value::Null);
    let out = match ch {
        "keys:get" => view(core),
        "keys:pause" if label == "menu" => {
            pause(core, a.as_bool() == Some(true));
            Value::Null
        }
        "keys:set" if label == "menu" => return Some(set(core, a["id"].as_str().unwrap_or(""), a["keys"].as_str().unwrap_or(""))),
        "keys:reset" if label == "menu" => {
            let mut all = serde_json::Map::new();
            for (id, keys) in ACTIONS {
                all.insert(id.to_string(), json!(keys));
            }
            core.update_settings(json!({ "shortcuts": all }));
            register(core);
            crate::tray::update(core);
            let now = view(core);
            core.broadcast("keys", now.clone());
            now
        }
        _ => return None,
    };
    Some(Ok(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_parse_and_do_not_collide() {
        for (id, keys) in ACTIONS {
            assert!(keys.is_empty() || parse(keys).is_some(), "{id}");
            if let Some(sc) = parse(keys) {
                assert_eq!(conflict(&Value::Null, id, &sc), None, "{id}");
            }
        }
    }

    #[test]
    fn saved_keys_win_and_empty_means_none() {
        let saved = json!({ "island": "Ctrl+Shift+Up", "palette": "", "tasks": "Ctrl+Alt+Q" });
        assert_eq!(chosen(&saved, "island"), "Ctrl+Shift+Up");
        assert_eq!(chosen(&saved, "palette"), "");
        assert_eq!(chosen(&saved, "wheel"), "Ctrl+Alt+Q");
        assert_eq!(conflict(&saved, "wheel", &parse("Ctrl+Alt+Q").unwrap()), Some("tasks"));
        for keys in ["Ctrl+Shift+Up", "F9", "Alt+1", "Ctrl+,", "Super+Shift+A", "Ctrl+Alt+-", "Ctrl+PageUp", "Alt+Enter"] {
            assert!(parse(keys).is_some(), "{keys}");
        }
    }
}
