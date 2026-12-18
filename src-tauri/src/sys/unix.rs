use crate::core::Core;
use crate::platform::{asq, first, osa, run, which};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

pub struct Gpu;

impl Gpu {
    pub fn new() -> Gpu {
        Gpu
    }

    pub fn read(&mut self) -> Value {
        Value::Null
    }
}

pub fn window_titles() -> HashMap<u32, String> {
    #[cfg(target_os = "macos")]
    return super::mac::apps();
    #[cfg(not(target_os = "macos"))]
    HashMap::new()
}

pub fn activate(needles: &[String]) -> String {
    if cfg!(target_os = "macos") {
        for n in needles.iter().filter(|n| !n.trim().is_empty()) {
            let script = format!("tell application \"System Events\"\nrepeat with p in (every process whose background only is false)\nrepeat with w in (every window of p)\nif name of w contains {} then\nset frontmost of p to true\nperform action \"AXRaise\" of w\nreturn name of w\nend if\nend repeat\nend repeat\nend tell\nreturn \"\"", asq(n.trim()));
            if let Some(t) = osa(&script) {
                if !t.trim().is_empty() {
                    return t.trim().to_string();
                }
            }
        }
        return String::new();
    }
    for n in needles.iter().filter(|n| !n.trim().is_empty()) {
        if which("wmctrl") && crate::platform::ok("wmctrl", &["-a", n.trim()]) {
            return n.trim().to_string();
        }
        if which("xdotool") {
            if let Some((0, out, _)) = run("xdotool", &["search", "--name", n.trim()], 3) {
                if let Some(id) = out.lines().next() {
                    if crate::platform::ok("xdotool", &["windowactivate", id]) {
                        return n.trim().to_string();
                    }
                }
            }
        }
    }
    String::new()
}

fn mac_player() -> Option<String> {
    #[cfg(target_os = "macos")]
    return super::mac::player();
    #[cfg(not(target_os = "macos"))]
    None
}

fn now_playing() -> (Value, String) {
    if cfg!(target_os = "macos") {
        let Some(app) = mac_player() else { return (json!({ "has": false }), String::new()) };
        let artwork = if app == "Spotify" { " & sep & artwork url of current track" } else { "" };
        let script = format!("set sep to character id 31\ntell application \"{app}\"\nif player state is stopped then return \"stopped\"\nreturn (player state as text) & sep & name of current track & sep & artist of current track & sep & album of current track & sep & (player position as text) & sep & ((duration of current track) as text){artwork}\nend tell");
        let Some(out) = osa(&script) else { return (json!({ "has": false }), String::new()) };
        let p: Vec<&str> = out.trim_end_matches('\n').split('\u{1f}').collect();
        if p.first() == Some(&"stopped") || p.len() < 6 {
            return (json!({ "has": false }), String::new());
        }
        let mut dur: f64 = p[5].replace(',', ".").parse().unwrap_or(0.0);
        if app == "Spotify" {
            dur /= 1000.0;
        }
        let pos: f64 = p[4].replace(',', ".").parse().unwrap_or(0.0);
        return (json!({ "has": true, "app": app, "playing": p[0] == "playing", "title": p[1], "artist": p[2], "album": p[3], "pos": (pos * 1000.0).round(), "dur": (dur * 1000.0).round() }), p.get(6).unwrap_or(&"").to_string());
    }
    if !which("playerctl") {
        return (json!({ "has": false }), String::new());
    }
    let Some((0, out, _)) = run("playerctl", &["metadata", "--format", "{{status}}\t{{title}}\t{{artist}}\t{{album}}\t{{position}}\t{{mpris:length}}\t{{mpris:artUrl}}\t{{playerName}}"], 3) else { return (json!({ "has": false }), String::new()) };
    let p: Vec<&str> = out.trim_end_matches('\n').split('\t').collect();
    if p.len() < 8 || p[1].is_empty() {
        return (json!({ "has": false }), String::new());
    }
    let pos: f64 = p[4].parse().unwrap_or(0.0);
    let dur: f64 = p[5].parse().unwrap_or(0.0);
    (json!({ "has": true, "app": p[7], "playing": p[0] == "Playing", "title": p[1], "artist": p[2], "album": p[3], "pos": (pos / 1000.0).round(), "dur": (dur / 1000.0).round() }), p[6].to_string())
}

fn art_data(url: &str) -> Option<String> {
    use base64::Engine;
    if url.starts_with("file://") {
        let path = url::Url::parse(url).ok()?.to_file_path().ok()?;
        let bytes = std::fs::read(path).ok()?;
        let mime = if url.to_lowercase().ends_with(".png") { "png" } else { "jpeg" };
        return Some(format!("data:image/{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)));
    }
    if url.starts_with("http") {
        let r = fetch::blocking_get(url)?;
        return Some(r);
    }
    None
}

mod fetch {
    pub fn blocking_get(url: &str) -> Option<String> {
        use base64::Engine;
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().ok()?;
        rt.block_on(async {
            let r = ::reqwest::get(url).await.ok()?;
            if !r.status().is_success() {
                return None;
            }
            let ty = r.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("image/jpeg").to_string();
            let b = r.bytes().await.ok()?;
            Some(format!("data:{ty};base64,{}", base64::engine::general_purpose::STANDARD.encode(b)))
        })
    }
}

fn get_volume() -> Option<(f64, bool)> {
    #[cfg(target_os = "macos")]
    return super::mac::volume();
    #[cfg(not(target_os = "macos"))]
    linux_volume()
}

#[cfg(not(target_os = "macos"))]
fn linux_volume() -> Option<(f64, bool)> {
    if which("pactl") {
        if let Some((0, v, _)) = run("pactl", &["get-sink-volume", "@DEFAULT_SINK@"], 3) {
            let pct = v.split('%').next().and_then(|s| s.rsplit(|c: char| !c.is_ascii_digit()).next()).and_then(|n| n.parse::<f64>().ok());
            let muted = run("pactl", &["get-sink-mute", "@DEFAULT_SINK@"], 3).map(|r| r.1.to_lowercase().contains("yes")).unwrap_or(false);
            if let Some(p) = pct {
                return Some((p, muted));
            }
        }
    }
    if which("wpctl") {
        if let Some((0, out, _)) = run("wpctl", &["get-volume", "@DEFAULT_AUDIO_SINK@"], 3) {
            let n: f64 = out.split_whitespace().nth(1)?.parse().ok()?;
            return Some(((n * 100.0).round(), out.contains("MUTED")));
        }
    }
    None
}

pub fn set_volume(v: f64) {
    std::thread::spawn(move || {
        #[cfg(target_os = "macos")]
        if super::mac::set_volume(v) {
            return;
        }
        let pct = (v * 100.0).round() as i64;
        if cfg!(target_os = "macos") {
            osa(&format!("set volume output volume {pct}"));
            return;
        }
        let p = format!("{pct}%");
        first(&[("pactl", &["set-sink-volume", "@DEFAULT_SINK@", &p]), ("wpctl", &["set-volume", "@DEFAULT_AUDIO_SINK@", &p]), ("amixer", &["-q", "set", "Master", &p])]);
    });
}

pub fn toggle_mute() {
    std::thread::spawn(|| {
        #[cfg(target_os = "macos")]
        if super::mac::toggle_mute() {
            return;
        }
        if cfg!(target_os = "macos") {
            osa("set volume output muted not (output muted of (get volume settings))");
            return;
        }
        first(&[("pactl", &["set-sink-mute", "@DEFAULT_SINK@", "toggle"]), ("wpctl", &["set-mute", "@DEFAULT_AUDIO_SINK@", "toggle"]), ("amixer", &["-q", "set", "Master", "toggle"])]);
    });
}

pub fn media_cmd(_core: &Arc<Core>, cmd: &str, arg: Option<f64>) {
    if cfg!(target_os = "macos") {
        let Some(app) = mac_player() else { return };
        let script = match cmd {
            "toggle" => format!("tell application \"{app}\" to playpause"),
            "next" => format!("tell application \"{app}\" to next track"),
            "prev" => format!("tell application \"{app}\" to previous track"),
            "seek" => format!("tell application \"{app}\" to set player position to {}", arg.unwrap_or(0.0) / 1000.0),
            _ => return,
        };
        osa(&script);
        return;
    }
    let secs = format!("{}", arg.unwrap_or(0.0) / 1000.0);
    let args: Vec<&str> = match cmd {
        "toggle" => vec!["play-pause"],
        "next" => vec!["next"],
        "prev" => vec!["previous"],
        "seek" => vec!["position", &secs],
        _ => return,
    };
    let _ = run("playerctl", &args, 3);
}

pub fn native_loop(core: Arc<Core>) {
    let mut art_key = String::new();
    let mut vol_init = true;
    let mut tick: u64 = 0;
    let mut playing = false;
    while super::running() {
        if tick % (if playing { 3 } else { 8 }) == 0 {
            let (mut m, art_url) = now_playing();
            let mut art = None;
            if m["has"].as_bool() == Some(true) {
                let key = format!("{}|{}", m["title"].as_str().unwrap_or(""), m["artist"].as_str().unwrap_or(""));
                if key != art_key {
                    art_key = key.clone();
                    art = art_data(&art_url);
                }
                m["key"] = json!(key);
                m["updated"] = json!(crate::store::now_ms());
                playing = m["playing"].as_bool().unwrap_or(false);
            } else {
                playing = false;
            }
            super::publish_media(&core, m, art);
        }
        if tick % 3 == 1 {
            if let Some((v, muted)) = get_volume() {
                super::publish_volume(&core, v, muted, vol_init);
                vol_init = false;
            }
        }
        tick += 1;
        std::thread::sleep(Duration::from_millis(500));
    }
}

pub fn set_wallpaper(file: &str, _style: &str) -> bool {
    if cfg!(target_os = "macos") {
        return osa(&format!("tell application \"System Events\" to tell every desktop to set picture to POSIX file {}", asq(file))).is_some();
    }
    let uri = format!("file://{file}");
    let de = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default().to_lowercase();
    if de.contains("kde") && which("plasma-apply-wallpaperimage") {
        return crate::platform::ok("plasma-apply-wallpaperimage", &[file]);
    }
    if which("gsettings") {
        let schema = if de.contains("mate") { "org.mate.background" } else if de.contains("cinnamon") { "org.cinnamon.desktop.background" } else { "org.gnome.desktop.background" };
        let mate = schema == "org.mate.background";
        let ok = crate::platform::ok("gsettings", &["set", schema, if mate { "picture-filename" } else { "picture-uri" }, if mate { file } else { &uri }]);
        if schema == "org.gnome.desktop.background" {
            crate::platform::ok("gsettings", &["set", schema, "picture-uri-dark", &uri]);
        }
        if ok {
            return true;
        }
    }
    first(&[("swaybg", &["-i", file, "-m", "fill"]), ("feh", &["--bg-fill", file]), ("nitrogen", &["--set-zoom-fill", file])])
}

pub fn current_wallpaper() -> String {
    if cfg!(target_os = "macos") {
        return osa("tell application \"System Events\" to get picture of desktop 1").map(|s| s.trim().to_string()).unwrap_or_default();
    }
    if which("gsettings") {
        if let Some((_, out, _)) = run("gsettings", &["get", "org.gnome.desktop.background", "picture-uri"], 3) {
            return out.trim().trim_matches('\'').trim_start_matches("file://").to_string();
        }
    }
    String::new()
}

pub fn paste() {
    if cfg!(target_os = "macos") {
        osa("tell application \"System Events\" to keystroke \"v\" using command down");
        return;
    }
    first(&[("xdotool", &["key", "--clearmodifiers", "ctrl+v"]), ("wtype", &["-M", "ctrl", "v", "-m", "ctrl"]), ("ydotool", &["key", "29:1", "47:1", "47:0", "29:0"])]);
}

pub fn file_icon_png(p: &std::path::Path) -> Option<Vec<u8>> {
    #[cfg(target_os = "macos")]
    return super::mac::file_icon_png(p);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = p;
        None
    }
}
