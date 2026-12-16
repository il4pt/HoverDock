pub mod activity;
pub mod claude;
pub mod clipboard;
pub mod launcher;
pub mod optimize;
pub mod power;
pub mod productivity;
pub mod recorder;
pub mod shelf;
pub mod shell;
pub mod siteicon;
pub mod theme;
pub mod tidy;
pub mod updater;
pub mod voice;
pub mod wallpaper;
pub mod weather;
pub mod whatsnew;

use crate::core::Core;
use serde_json::Value;
use std::sync::Arc;

macro_rules! each {
    ($f:ident, $c:expr) => {
        activity::$f($c);
        claude::$f($c);
        clipboard::$f($c);
        launcher::$f($c);
        optimize::$f($c);
        power::$f($c);
        productivity::$f($c);
        recorder::$f($c);
        shelf::$f($c);
        shell::$f($c);
        theme::$f($c);
        tidy::$f($c);
        updater::$f($c);
        voice::$f($c);
        wallpaper::$f($c);
        weather::$f($c);
        whatsnew::$f($c);
    };
}

pub fn start_all(core: &Arc<Core>) {
    each!(start, core);
}

pub fn stop_all(core: &Core) {
    crate::sys::stop();
    each!(stop, core);
}

fn electron_installs() -> Vec<(bool, String, String)> {
    let mut out = Vec::new();
    let keys = [
        (false, r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall"),
        (true, r"HKLM\Software\Microsoft\Windows\CurrentVersion\Uninstall"),
        (true, r"HKLM\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
    ];
    for (machine, key) in keys {
        let Some((_, text, _)) = crate::platform::run("reg", &["query", key, "/s", "/f", "Uninstall HoverDock.exe", "/d"], 15) else { continue };
        for block in text.split("HKEY_").skip(1) {
            let field = |name: &str| block.lines().find_map(|l| {
                let t = l.trim_start();
                t.strip_prefix(name).and_then(|r| r.trim_start().strip_prefix("REG_SZ")).map(|v| v.trim().to_string())
            });
            if let Some(quiet) = field("QuietUninstallString").or_else(|| field("UninstallString").map(|u| format!("{u} /S"))) {
                let exe = quiet.split('"').nth(1).unwrap_or("").to_string();
                out.push((machine, quiet, exe));
            }
        }
    }
    out
}

pub fn migrate(core: &Arc<Core>) {
    if !cfg!(windows) || cfg!(debug_assertions) {
        return;
    }
    let me = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default();
    let found: Vec<(bool, String, String)> = electron_installs().into_iter().filter(|(_, _, exe)| {
        let dir = std::path::Path::new(exe).parent().map(|d| d.to_path_buf()).unwrap_or_default();
        !exe.is_empty() && std::path::Path::new(exe).exists() && dir != me
    }).collect();
    if found.is_empty() {
        return;
    }
    let c = core.clone();
    std::thread::spawn(move || {
        for (machine, quiet, exe) in found {
            if machine {
                c.notify(serde_json::json!({ "title": "The old HoverDock is still installed", "text": "HoverDock 3 runs on its own now. You can remove the old version in Settings, Apps.", "kind": "attention", "sticky": true }));
                continue;
            }
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                let _ = std::process::Command::new("cmd.exe").raw_arg(format!("/d /c \"{quiet}\"")).creation_flags(crate::platform::NO_WINDOW).spawn();
            }
            let dir = std::path::Path::new(&exe).parent().map(|d| d.to_path_buf()).unwrap_or_default();
            for _ in 0..60 {
                std::thread::sleep(std::time::Duration::from_secs(1));
                if !dir.join("HoverDock.exe").exists() {
                    break;
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
        crate::platform::apply_autostart(c.setting_b("autoStart"));
        claude::repoint_hooks();
    });
}

pub fn shortcut(core: &Arc<Core>, sc: &tauri_plugin_global_shortcut::Shortcut) {
    use tauri_plugin_global_shortcut::{Code, Modifiers};
    if !voice::on_shortcut(core, sc) && !recorder::on_shortcut(core, sc) {
        let alt = sc.mods.contains(Modifiers::ALT);
        if alt && sc.key == Code::KeyQ {
            crate::wheel::toggle(core);
        } else if alt && sc.key == Code::Space {
            core.toggle_island(Value::Null);
        } else if alt && sc.key == Code::KeyK {
            core.toggle_island(serde_json::json!({ "palette": true }));
        } else if alt && sc.key == Code::KeyV {
            core.toggle_island(serde_json::json!({ "tab": "clipboard" }));
        }
    }
}

pub async fn dispatch(core: &Arc<Core>, ch: &str, args: &[Value], label: &str) -> Result<Value, String> {
    if let Some(r) = activity::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = claude::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = clipboard::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = launcher::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = optimize::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = power::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = productivity::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = recorder::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = shelf::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = shell::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = theme::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = tidy::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = updater::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = voice::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = wallpaper::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = weather::handle(core, ch, args, label).await {
        return r;
    }
    if let Some(r) = whatsnew::handle(core, ch, args, label).await {
        return r;
    }
    if ch.starts_with("media:") || ch.starts_with("volume:") || ch.starts_with("procs:") || ch == "ports:list" {
        return crate::sys::handle(core, ch, args, label).await;
    }
    Ok(Value::Null)
}
