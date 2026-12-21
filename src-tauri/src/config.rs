use crate::store::{read_json, write_json};
use serde_json::{json, Map, Value};
use std::path::PathBuf;

pub fn default_theme() -> Value {
    json!({
        "id": "soft", "name": "Soft", "accent": "#8cc4d0", "base": "#121216", "g1": "#d8dbe6", "g2": "#3a3f52", "g3": "#8f97b3",
        "glass": false, "animate": false, "speed": 1, "image": false, "imageDim": 0.5, "imageBlur": 0, "imageVer": 0, "imageExt": ".png",
        "soft": true, "backdrop": "wallpaper"
    })
}

fn default_island() -> Value {
    json!({ "style": "solid", "bg": "#050507", "glow": "music", "glowColor": "#9d7bff", "glowStrength": 0.24, "opacity": 1, "imageDim": 0.45, "imageBlur": 0, "image": false, "imageExt": ".png", "imageVer": 0 })
}

pub fn default_settings() -> Value {
    let home = dirs::home_dir().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
    json!({
        "autoStart": true, "openOnHover": false, "hoverPeek": true, "sounds": true, "volume": 0.6,
        "workDir": home, "showNowPlaying": true, "capsIndicator": true, "volumeHud": true,
        "language": "auto", "shortcuts": {}, "brightnessHud": true, "toastMirror": false, "toastPreview": true, "toastMuted": [],
        "pillBadges": true, "notifyCommandDone": true, "clipboardHistory": true, "clipboardPersist": false, "cleanLinks": true,
        "wheelSize": 100, "wheelOpacity": 98, "wheelSpeed": 240, "wheelTab": true, "trayWheel": false, "focusProgress": true, "keepAwake": false, "hideInFullscreen": true, "powerAuto": false, "catPersona": "calm",
        "taskbar": { "on": false, "style": "island", "margin": 5, "radius": 0 },
        "performance": "auto",
        "islandTabs": ["home", "assistant", "music", "tasks", "focus", "clipboard", "launcher", "system"],
        "agentActivity": true, "autoUpdate": true, "notchOffset": 0, "notchSize": "regular", "animSpeed": "normal",
        "focus": { "work": 25, "short": 5, "long": 15, "every": 4, "autoStart": true },
        "weather": { "enabled": false, "name": "", "lat": null, "lon": null, "unit": "c" },
        "theme": default_theme(),
        "island": default_island(),
        "softDone": true
    })
}

pub fn default_commands() -> Value {
    if cfg!(windows) {
        json!([
            { "id": "ps", "name": "PowerShell", "icon": "powershell", "color": "#5aa9ff", "cmd": "powershell -NoLogo", "mode": "terminal" },
            { "id": "cmd", "name": "Command Prompt", "icon": "terminal", "color": "#9aa4b2", "cmd": "ver", "mode": "terminal" },
            { "id": "git", "name": "Git Status", "icon": "git", "color": "#f97316", "cmd": "git status", "mode": "terminal" },
            { "id": "ip", "name": "IP Config", "icon": "wifi", "color": "#2fd39a", "cmd": "ipconfig", "mode": "terminal" },
            { "id": "dns", "name": "Flush DNS", "icon": "globe", "color": "#a78bfa", "cmd": "ipconfig /flushdns", "mode": "silent" },
            { "id": "ping", "name": "Ping Test", "icon": "activity", "color": "#38bdf8", "cmd": "ping google.com", "mode": "terminal" },
            { "id": "sys", "name": "System Info", "icon": "info", "color": "#f472b6", "cmd": "systeminfo", "mode": "terminal" },
            { "id": "temp", "name": "Clean Temp", "icon": "trash", "color": "#facc15", "cmd": "del /q /f /s \"%TEMP%\\*\" >nul 2>&1 & echo Temp folder cleaned.", "mode": "silent" },
            { "id": "spotify", "name": "Spotify", "icon": "spotify", "color": "#1ed760", "cmd": "start \"\" spotify:", "mode": "silent" },
            { "id": "exp", "name": "File Explorer", "icon": "folder", "color": "#fbbf24", "cmd": "start \"\" explorer", "mode": "silent" },
            { "id": "lock", "name": "Lock PC", "icon": "lock", "color": "#94a3b8", "cmd": "rundll32.exe user32.dll,LockWorkStation", "mode": "silent" }
        ])
    } else {
        let mac = cfg!(target_os = "macos");
        json!([
            { "id": "term", "name": "Terminal", "icon": "terminal", "color": "#9aa4b2", "cmd": "echo \"Hi from HoverDock\"", "mode": "terminal" },
            { "id": "git", "name": "Git Status", "icon": "git", "color": "#f97316", "cmd": "git status", "mode": "terminal" },
            { "id": "ip", "name": "Network", "icon": "wifi", "color": "#2fd39a", "cmd": if mac { "ifconfig | grep \"inet \"" } else { "ip -brief address" }, "mode": "terminal" },
            { "id": "ping", "name": "Ping Test", "icon": "activity", "color": "#38bdf8", "cmd": "ping -c 5 google.com", "mode": "terminal" },
            { "id": "sys", "name": "System Info", "icon": "info", "color": "#f472b6", "cmd": if mac { "sw_vers && uname -a" } else { "uname -a && (lsb_release -a 2>/dev/null || cat /etc/os-release)" }, "mode": "terminal" },
            { "id": "top", "name": "Top Processes", "icon": "cpu", "color": "#facc15", "cmd": "top", "mode": "terminal" },
            { "id": "spotify", "name": "Spotify", "icon": "spotify", "color": "#1ed760", "cmd": if mac { "open -a Spotify" } else { "spotify || xdg-open https://open.spotify.com" }, "mode": "silent" },
            { "id": "exp", "name": "Home Folder", "icon": "folder", "color": "#fbbf24", "cmd": if mac { "open ~" } else { "xdg-open ~" }, "mode": "silent" }
        ])
    }
}

fn hex(v: &Value) -> bool {
    v.as_str().map(|s| s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())).unwrap_or(false)
}

fn clamp(v: Option<&Value>, lo: f64, hi: f64, d: f64) -> Value {
    let x = v.and_then(|x| x.as_f64()).unwrap_or(d);
    json!(x.max(lo).min(hi))
}

pub fn clean_theme(t: &Value) -> Value {
    let mut out = default_theme();
    if !t.is_object() {
        return out;
    }
    let o = out.as_object_mut().unwrap();
    for k in ["accent", "base", "g1", "g2", "g3"] {
        if let Some(v) = t.get(k) {
            if hex(v) {
                o.insert(k.into(), v.clone());
            }
        }
    }
    let id = t.get("id").and_then(|x| x.as_str()).map(|s| s.chars().take(30).collect::<String>()).unwrap_or_else(|| "custom".into());
    let name = t.get("name").and_then(|x| x.as_str()).map(|s| s.chars().take(40).collect::<String>()).unwrap_or_else(|| "Custom".into());
    o.insert("id".into(), json!(id));
    o.insert("name".into(), json!(name));
    o.insert("glass".into(), json!(t.get("glass").and_then(|x| x.as_bool()).unwrap_or(false)));
    o.insert("soft".into(), json!(t.get("soft").and_then(|x| x.as_bool()).unwrap_or(false)));
    o.insert("backdrop".into(), json!(if t.get("backdrop").and_then(|x| x.as_str()) == Some("wallpaper") { "wallpaper" } else { "none" }));
    o.insert("animate".into(), json!(t.get("animate").and_then(|x| x.as_bool()) != Some(false)));
    o.insert("speed".into(), clamp(t.get("speed"), 0.2, 3.0, 1.0));
    o.insert("imageDim".into(), clamp(t.get("imageDim"), 0.0, 0.9, 0.5));
    o.insert("imageBlur".into(), clamp(t.get("imageBlur"), 0.0, 40.0, 0.0));
    o.insert("image".into(), json!(t.get("image").and_then(|x| x.as_bool()).unwrap_or(false)));
    o.insert("imageVer".into(), clamp(t.get("imageVer"), 0.0, 9.0e15, 0.0));
    let ext = t.get("imageExt").and_then(|x| x.as_str()).unwrap_or(".png");
    o.insert("imageExt".into(), json!(if [".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp"].contains(&ext) { ext } else { ".png" }));
    out
}

pub fn clean_island(cur: &Value, patch: &Value) -> Value {
    let mut i = default_island();
    crate::store::merge(&mut i, cur);
    crate::store::merge(&mut i, patch);
    let o = i.as_object_mut().unwrap();
    let style = o.get("style").and_then(|x| x.as_str()).unwrap_or("");
    if !["solid", "lights", "image"].contains(&style) {
        o.insert("style".into(), json!("solid"));
    }
    let glow = o.get("glow").and_then(|x| x.as_str()).unwrap_or("");
    if !["music", "accent", "custom", "off"].contains(&glow) {
        o.insert("glow".into(), json!("music"));
    }
    if !hex(o.get("bg").unwrap_or(&Value::Null)) {
        o.insert("bg".into(), json!("#050507"));
    }
    if !hex(o.get("glowColor").unwrap_or(&Value::Null)) {
        o.insert("glowColor".into(), json!("#9d7bff"));
    }
    let gs = clamp(o.get("glowStrength"), 0.0, 0.8, 0.24);
    let op = clamp(o.get("opacity"), 0.5, 1.0, 1.0);
    let dim = clamp(o.get("imageDim"), 0.0, 0.9, 0.45);
    let blur = clamp(o.get("imageBlur"), 0.0, 30.0, 0.0);
    o.insert("glowStrength".into(), gs);
    o.insert("opacity".into(), op);
    o.insert("imageDim".into(), dim);
    o.insert("imageBlur".into(), blur);
    for k in ["image", "imageExt", "imageVer"] {
        if let Some(v) = cur.get(k) {
            o.insert(k.into(), v.clone());
        }
    }
    i
}

pub fn data_dir() -> PathBuf {
    if let Ok(d) = std::env::var("HD_USER_DATA").map_err(|_| ()).and_then(|d| if cfg!(debug_assertions) { Ok(d) } else { Err(()) }) {
        if !d.is_empty() {
            return PathBuf::from(d);
        }
    }
    dirs::config_dir().unwrap_or_else(std::env::temp_dir).join("HoverDock")
}

pub fn load(path: &PathBuf) -> Value {
    let raw = read_json(path).unwrap_or(Value::Null);
    let commands = raw.get("commands").filter(|c| c.is_array()).cloned().unwrap_or_else(default_commands);
    let saved = raw.get("settings").cloned().unwrap_or(json!({}));
    let mut settings = default_settings();
    crate::store::merge(&mut settings, &saved);
    let o = settings.as_object_mut().unwrap();
    let defaults = default_settings();
    for k in ["focus", "weather", "taskbar"] {
        let mut m = defaults[k].clone();
        if let Some(v) = saved.get(k) {
            crate::store::merge(&mut m, v);
        }
        o.insert(k.into(), m);
    }
    o.insert("theme".into(), clean_theme(saved.get("theme").unwrap_or(&Value::Null)));
    let isl = clean_island(saved.get("island").unwrap_or(&json!({})), &json!({}));
    o.insert("island".into(), isl);
    let mut out = Map::new();
    out.insert("commands".into(), commands);
    out.insert("settings".into(), settings);
    Value::Object(out)
}

pub fn save(path: &PathBuf, config: &Value) {
    let _ = write_json(path, config);
}
