use crate::core::Core;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Duration;
use tauri::{Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const ISLAND_H: f64 = 560.0;
pub const ISLAND_W: f64 = 1000.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

static ISLAND: parking_lot::Mutex<Rect> = parking_lot::Mutex::new(Rect { x: 0.0, y: 0.0, w: 0.0, h: 0.0 });

/// Last position given to the island, in points.
#[cfg(target_os = "macos")]
pub fn island_rect() -> Rect {
    *ISLAND.lock()
}

/// Top edge for the island. Below the camera housing on notched MacBooks.
fn top(b: Rect) -> f64 {
    #[cfg(target_os = "macos")]
    return b.y + crate::sys::mac::top_inset();
    #[cfg(not(target_os = "macos"))]
    b.y
}

pub fn primary(app: &tauri::AppHandle) -> (Rect, f64) {
    #[cfg(windows)] let active=crate::desktop::monitor(app);
    #[cfg(not(windows))] let active=None;
    if let Some(m) = active.or_else(||app.primary_monitor().ok().flatten()) {
        let s = m.scale_factor();
        let p = m.position();
        let z = m.size();
        return (Rect { x: p.x as f64 / s, y: p.y as f64 / s, w: z.width as f64 / s, h: z.height as f64 / s }, s);
    }
    (Rect { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0 }, 1.0)
}

pub fn show_inactive(w: &WebviewWindow) {
    if w.is_visible().unwrap_or(false) {
        return;
    }
    #[cfg(target_os = "macos")]
    if w.label() != "menu" {
        crate::sys::mac::elevate(w, over_fullscreen(w), true);
        return;
    }
    let refocus = matches!(w.label(), "island" | "menu");
    if refocus {
        let _ = w.set_focusable(false);
    }
    let _ = w.show();
    if refocus {
        let _ = w.set_focusable(true);
    }
}

#[cfg(target_os = "macos")]
fn over_fullscreen(w: &WebviewWindow) -> bool {
    use std::sync::Arc;
    let Some(core) = w.app_handle().try_state::<Arc<Core>>() else { return false };
    let open = core.win.lock().panel_open;
    match w.label() {
        "wheel" => true,
        "island" | "hotzone" => open || core.setting("hideInFullscreen").as_bool() == Some(false),
        _ => false,
    }
}

pub fn raise_top(w: &WebviewWindow) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE};
        if let Ok(h) = w.hwnd() {
            unsafe {
                let _ = SetWindowPos(windows::Win32::Foundation::HWND(h.0 as _), Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
    }
    #[cfg(target_os = "macos")]
    crate::sys::mac::elevate(w, over_fullscreen(w), false);
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = w.set_always_on_top(true);
    }
}

pub(crate) fn overlay(app: &tauri::AppHandle, label: &str, page: &str, r: Rect, focusable: bool) -> tauri::Result<WebviewWindow> {
    let b = WebviewWindowBuilder::new(app, label, WebviewUrl::App(format!("renderer/{page}").into()))
        .title("HoverDock 4.0")
        .transparent(true)
        .decorations(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .shadow(false)
        .visible(false)
        .focused(false)
        .focusable(focusable)
        .visible_on_all_workspaces(true)
        .position(r.x, r.y)
        .accept_first_mouse(true)
        .inner_size(r.w, r.h);
    let w = b.build()?;
    #[cfg(target_os = "macos")]
    raise_top(&w);
    Ok(w)
}

pub fn island_place(core: &Core) -> (Rect, f64) {
    let (b, _) = primary(&core.app);
    let w = ISLAND_W.min(b.w);
    let off = core.setting_f("notchOffset", 0.0);
    let want = b.x + b.w / 2.0 + off - w / 2.0;
    let x = want.min(b.x + b.w - w).max(b.x).round();
    let r = Rect { x, y: top(b), w, h: ISLAND_H };
    *ISLAND.lock() = r;
    (r, (want - x).round())
}

pub fn place_island(core: &Core) {
    if let Some(w) = core.app.get_webview_window("island") {
        let (r, nx) = island_place(core);
        let _ = w.set_position(LogicalPosition::new(r.x, r.y));
        let _ = w.set_size(LogicalSize::new(r.w, r.h));
        let _ = core.app.emit_to("island", "island:nx", nx);
    }
}

pub fn create_all(core: &Arc<Core>) {
    let app = &core.app;
    let (r, _) = island_place(core);
    if let Ok(w) = overlay(app, "island", "island.html", r, true) {
        let _ = w.set_ignore_cursor_events(true);
        allow_mic(&w);
        let c = core.clone();
        w.on_window_event(move |e| {
            if let tauri::WindowEvent::Focused(false) = e {
                let _ = c.app.emit_to("island", "island:collapse", Value::Null);
            }
        });
        let c = core.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(900));
            if let Some(w) = c.app.get_webview_window("island") {
                show_inactive(&w);
                place_island(&c);
            }
        });
    }
    if let Ok(hot) = overlay(app, "hotzone", "hotzone.html", Rect { x: 0.0, y: 0.0, w: 80.0, h: 16.0 }, false) {
        memory_target(&hot, true);
    }
    let c = core.clone();
    std::thread::spawn(move || {
        let mut last = (0.0, 0.0, 0.0, 0.0);
        loop {
            std::thread::sleep(Duration::from_secs(3));
            #[cfg(target_os = "macos")]
            crate::sys::mac::refresh_inset(&c.app);
            let (b, _) = primary(&c.app);
            let now = (b.x, top(b), b.w, b.h);
            if now != last {
                last = now;
                place_island(&c);
                place_hotzone(&c);
            }
        }
    });
}

pub fn place_hotzone(core: &Core) {
    let Some(hot) = core.app.get_webview_window("hotzone") else { return };
    let st = core.win.lock().clone();
    if st.island_open || core.notch_hidden() {
        let _ = hot.hide();
        return;
    }
    let Some(rect) = st.hot_rect.clone() else {
        let _ = hot.hide();
        return;
    };
    let r = if st.hot_drop { &rect["drop"] } else { &rect["pill"] };
    let (b, _) = primary(&core.app);
    let ix = core.app.get_webview_window("island").and_then(|w| {
        let s = w.scale_factor().unwrap_or(1.0);
        w.outer_position().ok().map(|p| p.x as f64 / s)
    }).unwrap_or(b.x);
    let x = (ix + r["x"].as_f64().unwrap_or(0.0)).round();
    let w = r["w"].as_f64().unwrap_or(80.0).round().max(20.0);
    let h = r["h"].as_f64().unwrap_or(16.0).round().max(8.0);
    let _ = hot.set_position(LogicalPosition::new(x, top(b)));
    let _ = hot.set_size(LogicalSize::new(w, h));
    if !hot.is_visible().unwrap_or(false) {
        show_inactive(&hot);
    }
    raise_top(&hot);
}

pub fn refresh_island(core: &Core) {
    let hidden = core.notch_hidden();
    let panel_open = core.win.lock().panel_open;
    if let Some(w) = core.app.get_webview_window("island") {
        let hide = hidden && !panel_open;
        let vis = w.is_visible().unwrap_or(false);
        if hide && vis {
            let _ = w.hide();
        } else if !hide && !vis {
            show_inactive(&w);
        }
        #[cfg(target_os = "macos")]
        raise_top(&w);
    }
    place_hotzone(core);
}

pub fn start_cursor_poll(core: &Arc<Core>) {
    let c = core.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(150));
        if !c.win.lock().panel_open {
            c.win.lock().polling = false;
            return;
        }
        let Some(w) = c.app.get_webview_window("island") else { continue };
        let Ok(p) = c.app.cursor_position() else { continue };
        let s = w.scale_factor().unwrap_or(1.0);
        let Ok(pos) = w.outer_position() else { continue };
        let (x, y) = ((p.x - pos.x as f64) / s, (p.y - pos.y as f64) / s);
        if y >= 0.0 && y < ISLAND_H && x >= 0.0 && x < ISLAND_W {
            let _ = c.app.emit_to("island", "island:cursor", json!({ "x": x, "y": y }));
        }
    });
}

pub fn menu_window(app: &tauri::AppHandle) -> Option<WebviewWindow> {
    if let Some(w) = app.get_webview_window("menu") {
        return Some(w);
    }
    let b = WebviewWindowBuilder::new(app, "menu", WebviewUrl::App("renderer/menu.html".into())).title("HoverDock 4.0");
    // Native window buttons and corners, drawn over the page.
    #[cfg(target_os = "macos")]
    let b = b.title_bar_style(tauri::TitleBarStyle::Overlay).hidden_title(true).traffic_light_position(LogicalPosition::new(22.0, 26.0));
    #[cfg(not(target_os = "macos"))]
    let b = b.decorations(false);
    b
        .inner_size(1120.0, 740.0)
        .min_inner_size(940.0, 600.0)
        .center()
        .visible(false)
        .background_color(tauri::window::Color(11, 11, 13, 255))
        .build()
        .ok()
        .inspect(allow_mic)
}

// Keep hidden renderers eligible for aggressive reclamation without losing drafts.
pub fn memory_target(w: &WebviewWindow, low: bool) {
    #[cfg(windows)]
    let _ = w.with_webview(move |wv| unsafe {
        use windows::core::Interface;
        use webview2_com::Microsoft::Web::WebView2::Win32::*;
        let Ok(view) = wv.controller().CoreWebView2() else { return };
        if let Ok(v) = view.cast::<ICoreWebView2_19>() {
            let level = if low { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW }
                        else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL };
            let _ = v.SetMemoryUsageTargetLevel(level);
        }
    });
}

pub fn allow_mic(w: &WebviewWindow) {
    #[cfg(windows)]
    {
        let _ = w.with_webview(|wv| unsafe {
            use webview2_com::Microsoft::Web::WebView2::Win32::*;
            use webview2_com::PermissionRequestedEventHandler;
            let Ok(core) = wv.controller().CoreWebView2() else { return };
            let handler = PermissionRequestedEventHandler::create(Box::new(|_, args| {
                if let Some(a) = args {
                    let mut kind = COREWEBVIEW2_PERMISSION_KIND::default();
                    a.PermissionKind(&mut kind)?;
                    if kind == COREWEBVIEW2_PERMISSION_KIND_MICROPHONE {
                        a.SetState(COREWEBVIEW2_PERMISSION_STATE_ALLOW)?;
                    }
                }
                Ok(())
            }));
            let mut token = 0i64;
            let _ = core.add_PermissionRequested(&handler, &mut token);
        });
    }
    #[cfg(not(windows))]
    {
        let _ = w;
    }
}
