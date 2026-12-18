use crate::{core::Core, wins};
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use tauri::{Emitter, Manager, PhysicalPosition, PhysicalSize};

static OPENING: AtomicBool = AtomicBool::new(false);
pub static FOREGROUND: parking_lot::Mutex<String> = parking_lot::Mutex::new(String::new());
const SIZE: f64 = 560.;

fn axis(cursor: i32, origin: i32, span: u32, size: u32) -> i32 {
    (cursor - size as i32 / 2).clamp(origin, origin + span.saturating_sub(size) as i32)
}

pub fn toggle(core: &Arc<Core>) {
    if crate::plus::LEAN.load(Ordering::Relaxed) {
        crate::plus::RING.store(true, Ordering::Relaxed);
        return;
    }
    if OPENING.swap(true, Ordering::AcqRel) {
        return;
    }
    let c = core.clone();
    // WebView2 construction must run outside the Windows event handler.
    tauri::async_runtime::spawn_blocking(move || {
        if let Err(e) = show(&c) {
            eprintln!("Quick wheel: {e}");
        }
        OPENING.store(false, Ordering::Release);
    });
}

fn show(core: &Core) -> tauri::Result<()> {
    let app = &core.app;
    #[cfg(windows)]
    {
        *FOREGROUND.lock() = crate::desktop::foreground();
    }
    #[cfg(target_os = "macos")]
    {
        *FOREGROUND.lock() = crate::sys::mac::foreground();
    }
    let w = if let Some(w) = app.get_webview_window("wheel") {
        if w.is_visible()? {
            wins::memory_target(&w, true);
            return w.hide();
        }
        w
    } else {
        let w = wins::overlay(
            app,
            "wheel",
            "wheel.html",
            wins::Rect {
                x: 0.,
                y: 0.,
                w: SIZE,
                h: SIZE,
            },
            true,
        )?;
        let handle = app.clone();
        w.on_window_event(move |e| {
            if matches!(e, tauri::WindowEvent::Focused(false)) {
                if let Some(v) = handle.get_webview_window("wheel") {
                    let _ = v.hide();
                    wins::memory_target(&v, true);
                }
            }
        });
        w
    };
    let p = app.cursor_position()?;
    if let Some(m) = app.monitor_from_point(p.x, p.y)?.or(app.primary_monitor()?) {
        let a = m.work_area();
        let size = ((SIZE * core.setting_f("wheelSize", 100.).clamp(70., 130.) / 100.
            * m.scale_factor())
        .round() as u32)
            .min(a.size.width)
            .min(a.size.height);
        w.set_position(PhysicalPosition::new(
            axis(p.x as i32, a.position.x, a.size.width, size),
            axis(p.y as i32, a.position.y, a.size.height, size),
        ))?;
        w.set_size(PhysicalSize::new(size, size))?;
    }
    w.emit_to("wheel", "wheel:show", core.setting_b("keepAwake"))?;
    wins::memory_target(&w, false);
    w.show()?;
    w.set_focus()
}

pub fn action(core: &Arc<Core>, a: &Value) -> Result<Value, String> {
    let id = a.as_str().unwrap_or("");
    if id == "state" {
        return Ok(json!({"awake":core.setting_b("keepAwake"),"windows":cfg!(any(windows, target_os = "macos"))}));
    }
    if id == "awake" {
        let on = !core.setting_b("keepAwake");
        core.update_settings(json!({"keepAwake":on}));
        core.apply_keep_awake();
        return Ok(json!(on));
    }
    if let Some(w) = core.app.get_webview_window("wheel") {
        let _ = w.hide();
        wins::memory_target(&w, true);
    }
    match id {
        "close" => {}
        "studio" | "live" | "settings" | "taskbar" => core.show_menu(Some(id.to_owned())),
        "palette" => core.toggle_island(json!({"palette":true})),
        "clipboard" | "focus" | "music" | "launcher" | "shelf" => {
            core.toggle_island(json!({"tab":id,"force":true}))
        }
        #[cfg(target_os = "macos")]
        "shot" => crate::sys::mac::screenshot(),
        #[cfg(windows)]
        "shot" => {
            open::that("ms-screenclip:").map_err(|e| e.to_string())?;
        }
        _ => return Err("Unavailable action".into()),
    }
    Ok(Value::Null)
}

fn percent(f: &Value) -> Option<u64> {
    let total = f["total"].as_f64()?;
    if total <= 0. || !matches!(f["mode"].as_str(), Some("countdown" | "pomodoro")) {
        return None;
    }
    Some(((1. - f["remaining"].as_f64()? / total) * 100.).clamp(0., 100.) as u64)
}

pub fn progress(core: &Core, f: &Value) {
    #[cfg(windows)]
    {
        use tauri::window::{ProgressBarState, ProgressBarStatus as Status};
        let Some(w) = core.app.get_webview_window("menu") else {
            return;
        };
        let progress = percent(f).filter(|_| core.setting_b("focusProgress"));
        let status = if progress.is_none() {
            Status::None
        } else if f["running"] == true {
            Status::Normal
        } else {
            Status::Paused
        };
        let _ = w.set_progress_bar(ProgressBarState {
            status: Some(status),
            progress,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn placement() {
        assert_eq!(axis(-1919, -1920, 1920, 500), -1920);
        assert_eq!(axis(-1, -1920, 1920, 500), -500);
        assert_eq!(axis(900, 0, 1920, 400), 700);
        assert_eq!(axis(100, 0, 300, 400), 0);
    }
    #[test]
    fn timers() {
        for (mode, left, want) in [
            ("countdown", 50, Some(50)),
            ("pomodoro", -1, Some(100)),
            ("countdown", 120, Some(0)),
            ("idle", 0, None),
            ("stopwatch", 0, None),
        ] {
            assert_eq!(
                percent(&json!({"mode":mode,"remaining":left,"total":100})),
                want
            );
        }
    }
}
