//! Optional lightweight Windows surfaces. Each HWND and its D2D target live on one thread.
use crate::{core::Core, desktop, plus, sys, wins};
use serde_json::{json, Value};
use std::{
    sync::{atomic::Ordering::Relaxed, Arc},
    time::{Duration, Instant},
};
use windows::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::{
            Direct2D::{Common::*, *},
            Dxgi::Common::*,
            Gdi::*,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};
pub fn start(c: &Arc<Core>) {
    let lean = c.setting_b("nativeCompact");
    plus::LEAN.store(lean, Relaxed);
    let c = c.clone();
    std::thread::spawn(move || unsafe {
        if let Err(e) = run(&c, lean) {
            eprintln!("Native surfaces: {e}");
            if plus::LEAN.swap(false, Relaxed) {
                wins::create_all(&c)
            }
        }
    });
}
unsafe extern "system" fn proc(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m == WM_MOUSEACTIVATE {
        return LRESULT(MA_NOACTIVATE as isize);
    }
    DefWindowProcW(h, m, w, l)
}
struct Surface {
    h: HWND,
    rt: ID2D1DCRenderTarget,
    bounds: RECT,
    content: Vec<String>,
    hover: i32,
    round: bool,
    shown: bool,
    alpha: u8,
}
impl Surface {
    unsafe fn new(factory: &ID2D1Factory, round: bool) -> windows::core::Result<Self> {
        let props = D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_IGNORE,
            },
            dpiX: 96.,
            dpiY: 96.,
            ..Default::default()
        };
        let rt = factory.CreateDCRenderTarget(&props)?;
        let h = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_LAYERED,
            w!("HoverDock.Native"),
            w!("HoverDock 4.0"),
            WS_POPUP,
            0,
            0,
            1,
            1,
            None,
            None,
            Some(GetModuleHandleW(None)?.into()),
            None,
        )?;
        Ok(Self {
            h,
            rt,
            bounds: RECT::default(),
            content: vec![],
            hover: -1,
            round,
            shown: false,
            alpha: 0,
        })
    }
    unsafe fn hide(&mut self) {
        if self.shown {
            let _ = ShowWindow(self.h, SW_HIDE);
            self.shown = false;
        }
    }
    unsafe fn draw(
        &mut self,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        content: Vec<String>,
        alpha: u8,
        cursor: POINT,
    ) {
        let b = RECT {
            left: x,
            top: y,
            right: x + width,
            bottom: y + height,
        };
        if self.alpha != alpha {
            let _ = SetLayeredWindowAttributes(self.h, COLORREF(0), alpha, LWA_ALPHA);
            self.alpha = alpha;
        }
        if self.bounds != b || !self.shown {
            let _ = SetWindowPos(
                self.h,
                Some(HWND_TOPMOST),
                x,
                y,
                width,
                height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            let region = if self.round {
                CreateEllipticRgn(0, 0, width + 1, height + 1)
            } else {
                CreateRoundRectRgn(0, 0, width + 1, height + 1, height, height)
            };
            if SetWindowRgn(self.h, Some(region), true) == 0 {
                let _ = DeleteObject(region.into());
            }
            self.bounds = b;
            self.shown = true;
            self.content.clear();
        }
        let hover = hit(b, cursor, self.round, content.len());
        if self.content == content && self.hover == hover {
            return;
        }
        self.content = content;
        self.hover = hover;
        let dc = GetDC(Some(self.h));
        let rect = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        if self.rt.BindDC(dc, &rect).is_ok() {
            self.rt.BeginDraw();
            self.rt.Clear(Some(&D2D1_COLOR_F {
                r: 0.078,
                g: 0.078,
                b: 0.094,
                a: 1.,
            }));
            if self.round {
                for i in -1..8 {
                    let (cx, cy) = point(width, i);
                    let mut e = D2D1_ELLIPSE::default();
                    e.point.X = cx as f32;
                    e.point.Y = cy as f32;
                    e.radiusX = width as f32 * if i < 0 { 0.18 } else { 0.109 };
                    e.radiusY = e.radiusX;
                    let col = if i == hover && i >= 0 {
                        [0.22, 0.31, 0.43]
                    } else if i < 0 {
                        [0.13, 0.13, 0.153]
                    } else {
                        [0.102, 0.103, 0.12]
                    };
                    if let Ok(brush) = self.rt.CreateSolidColorBrush(
                        &D2D1_COLOR_F {
                            r: col[0],
                            g: col[1],
                            b: col[2],
                            a: 1.,
                        },
                        None,
                    ) {
                        self.rt.FillEllipse(&e, &brush)
                    }
                }
            }
            let _ = self.rt.EndDraw(None, None);
        }
        let size = if self.round {
            width / 24
        } else {
            height * 2 / 5
        };
        let font = CreateFontW(
            -size,
            0,
            0,
            0,
            550,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            ANTIALIASED_QUALITY,
            DEFAULT_PITCH.0 as _,
            w!("Segoe UI"),
        );
        let old = SelectObject(dc, font.into());
        let _ = SetBkMode(dc, TRANSPARENT);
        for (i, t) in self.content.iter().enumerate() {
            let idx = i as i32;
            let mut r = if self.round {
                let (x, y) = point(width, if i == 8 { -1 } else { idx });
                RECT {
                    left: x - width / 10,
                    right: x + width / 10,
                    top: y - size,
                    bottom: y + size,
                }
            } else {
                let n = self.content.len() as i32;
                RECT {
                    left: idx * width / n + 6,
                    right: (idx + 1) * width / n - 6,
                    top: 0,
                    bottom: height,
                }
            };
            let _ = SetTextColor(dc, COLORREF(if hover == idx { 0xffdaba } else { 0xefeceb }));
            DrawTextW(
                dc,
                &mut t.encode_utf16().collect::<Vec<_>>(),
                &mut r,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
        }
        let _ = SelectObject(dc, old);
        let _ = DeleteObject(font.into());
        let _ = ReleaseDC(Some(self.h), dc);
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.h);
        }
    }
}
fn point(w: i32, i: i32) -> (i32, i32) {
    let a = i as f64 * std::f64::consts::FRAC_PI_4;
    let r = if i < 0 { 0. } else { w as f64 * 0.347 };
    (w / 2 + (a.sin() * r) as i32, w / 2 - (a.cos() * r) as i32)
}
fn hit(r: RECT, p: POINT, round: bool, n: usize) -> i32 {
    if p.x < r.left || p.y < r.top || p.x >= r.right || p.y >= r.bottom {
        return -1;
    }
    let w = r.right - r.left;
    if !round {
        return (p.x - r.left) * n as i32 / w;
    }
    let x = (p.x - r.left - w / 2) as f64;
    let y = (p.y - r.top - w / 2) as f64;
    if !(0.18..0.5).contains(&(x.hypot(y) / w as f64)) {
        return -1;
    }
    ((x.atan2(-y) / std::f64::consts::FRAC_PI_4).round() as i32).rem_euclid(8)
}
fn ring(c: &Core, kind: &str) -> Vec<String> {
    let all = c.setting("rings");
    let list = match kind {
        "tools" => json!([
            "shot",
            "note",
            "clipboard",
            "focus",
            "back",
            "awake",
            "taskbar",
            "launcher"
        ]),
        "Folder" if all[kind].is_null() => {
            json!(["shot", "music", "awake", "live", "back", "taskbar", "studio", "launcher"])
        }
        _ if !all[kind].is_null() => all[kind].clone(),
        _ if !all["Default"].is_null() => all["Default"].clone(),
        _ => json!([
            "launcher",
            "note",
            "clipboard",
            "focus",
            "palette",
            "settings",
            "tools",
            "shelf"
        ]),
    };
    list.as_array()
        .into_iter()
        .flatten()
        .take(8)
        .filter_map(|x| x.as_str().map(str::to_owned))
        .collect()
}
fn activate(c: &Arc<Core>, id: String) {
    let c = c.clone();
    tauri::async_runtime::spawn_blocking(move || run_action(c, id));
}
fn run_action(c: Arc<Core>, id: String) {
    if let Some(app) = id.strip_prefix("app:") {
        crate::features::launcher::launch(&c, app);
    } else if let Some(cmd) = id.strip_prefix("cmd:") {
        let v = c.state_view();
        if let Some(item) = v["commands"]
            .as_array()
            .and_then(|a| a.iter().find(|x| x["id"] == cmd))
        {
            c.run_command(item)
        }
    } else if let Some(m) = id.strip_prefix("macro:") {
        if let Some(steps) = c
            .setting("macros")
            .as_array()
            .and_then(|a| a.iter().find(|x| x["name"] == m))
            .and_then(|v| v["ids"].as_array())
        {
            for s in steps
                .iter()
                .take(8)
                .filter_map(|x| x.as_str())
                .filter(|s| s.starts_with("app:") || s.starts_with("cmd:"))
            {
                run_action(c.clone(), s.to_owned())
            }
        }
    } else if id == "note" {
        c.show_menu(Some("tasks".into()))
    } else if let Some(name) = id.strip_prefix("profile:") {
        let name = name.to_owned();
        tauri::async_runtime::spawn(async move {
            let _ = plus::workspace(&c, &name).await;
        });
    } else {
        let _ = crate::wheel::action(&c, &json!(id));
    }
}
unsafe fn run(c: &Arc<Core>, lean: bool) -> windows::core::Result<()> {
    let class = WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: GetModuleHandleW(None)?.into(),
        lpszClassName: w!("HoverDock.Native"),
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        ..Default::default()
    };
    RegisterClassW(&class);
    let mut bar = None;
    let mut pill: Option<Surface> = None;
    let mut wheel = None;
    let mut groups: Vec<(String, Vec<Value>)> = vec![];
    let mut last_refresh = Instant::now();
    let mut last = Instant::now() - Duration::from_secs(5);
    let mut origin = POINT::default();
    let mut entries = vec![];
    let mut names = std::collections::HashMap::<String, String>::new();
    let mut profile = String::new();
    let mut opened = Instant::now();
    let mut factory: Option<ID2D1Factory> = None;
    while sys::running() {
        let strip = c.setting_b("stripOn");
        if last_refresh.elapsed().as_secs() >= 5 {
            last_refresh = Instant::now();
            if let Some(v) = pill.as_mut() {
                v.content.clear()
            }
        }
        if !strip {
            last = Instant::now() - Duration::from_secs(5);
            bar = None;
            groups.clear()
        }
        if !strip && !lean {
            factory = None;
            std::thread::sleep(Duration::from_millis(900));
            continue;
        }
        if factory.is_none() {
            factory = Some(D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?)
        }
        let f = factory.as_ref().unwrap();
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let (b, s) = wins::primary(&c.app);
        let center = ((b.x + b.w / 2.) * s) as i32;
        if lean {
            if pill.is_none() {
                pill = Some(Surface::new(f, false)?)
            }
            let surf = pill.as_mut().unwrap();
            if c.notch_hidden() {
                surf.hide()
            } else {
                let mut title = sys::MEDIA.lock()["title"]
                    .as_str()
                    .unwrap_or("")
                    .to_string();
                if title.is_empty() {
                    title = format!(
                        "HoverDock 4.0   ·     {}",
                        chrono::Local::now().format("%H:%M")
                    )
                }
                if !c.setting_b("streamQuiet") {
                    if let Some(n) = plus::HISTORY.lock().first() {
                        if crate::store::now_ms() - n["at"].as_i64().unwrap_or(0) < 3500 {
                            title = format!(
                                "{}   {}",
                                n["title"].as_str().unwrap_or(""),
                                n["text"].as_str().unwrap_or("")
                            )
                        }
                    }
                }
                let w = (240. * s) as i32;
                surf.draw(
                    center - w / 2 + (c.setting_f("notchOffset", 0.) * s) as i32,
                    (b.y * s) as i32,
                    w,
                    (30. * s) as i32,
                    vec![title],
                    255,
                    p,
                );
            }
            if plus::RING.swap(false, Relaxed) {
                if wheel.is_some() {
                    wheel = None
                } else {
                    origin = p;
                    opened = Instant::now();
                    plus::RELEASE.store(false, Relaxed);
                    let app = desktop::foreground().to_lowercase();
                    profile = match app.as_str() {
                        "chrome" | "firefox" | "msedge" | "brave" | "opera" | "vivaldi" => {
                            "Browser"
                        }
                        "code" | "cursor" | "devenv" | "idea64" | "zed" | "windsurf" => "Editor",
                        _ if c
                            .setting("gameApps")
                            .as_str()
                            .unwrap_or("steam,valorant,cs2,robloxplayerbeta")
                            .split(',')
                            .any(|n| n.trim().eq_ignore_ascii_case(&app)) =>
                        {
                            "Game"
                        }
                        _ => "Default",
                    }
                    .into();
                    names.clear();
                    for x in crate::features::launcher::pinned() {
                        if let (Some(id), Some(name)) = (x["id"].as_str(), x["name"].as_str()) {
                            names.insert(format!("app:{id}"), name.to_owned());
                        }
                    }
                    if let Some(commands) = c.config.lock()["commands"].as_array() {
                        for cmd in commands {
                            if let (Some(id), Some(name)) =
                                (cmd["id"].as_str(), cmd["name"].as_str())
                            {
                                names.insert(format!("cmd:{id}"), name.to_owned());
                            }
                        }
                    }
                    entries = ring(c, &profile);
                    wheel = Some(Surface::new(f, true)?);
                }
            }
            if let Some(w) = wheel.as_mut() {
                let (b, s) = c
                    .app
                    .monitor_from_point(origin.x as _, origin.y as _)
                    .ok()
                    .flatten()
                    .map(|m| {
                        let s = m.scale_factor();
                        let a = m.work_area();
                        (
                            wins::Rect {
                                x: a.position.x as f64 / s,
                                y: a.position.y as f64 / s,
                                w: a.size.width as f64 / s,
                                h: a.size.height as f64 / s,
                            },
                            s,
                        )
                    })
                    .unwrap_or((b, s));
                let size = (3.6 * s * c.setting_f("wheelSize", 100.).clamp(70., 130.)) as i32;
                let mut labels = entries
                    .iter()
                    .map(|id| {
                        if let Some(label) = names.get(id) {
                            return label.clone();
                        }
                        match id.as_str() {
                            "palette" => "Search",
                            "clipboard" => "Clipboard",
                            "launcher" => "Apps",
                            "shot" => "Capture",
                            "studio" => "Spaces",
                            "awake" => "Awake",
                            _ => id.split(':').next_back().unwrap_or_default(),
                        }
                        .to_string()
                    })
                    .collect::<Vec<_>>();
                labels.push("Music".into());
                let x = (origin.x - size / 2).clamp(
                    (b.x * s) as _,
                    (((b.x + b.w) * s) as i32 - size).max((b.x * s) as _),
                );
                let y = (origin.y - size / 2).clamp(
                    (b.y * s) as _,
                    (((b.y + b.h) * s) as i32 - size).max((b.y * s) as _),
                );
                let duration = c.setting_f("wheelSpeed", 240.).max(1.);
                let fade = (opened.elapsed().as_millis() as f64 / duration).min(1.);
                w.draw(
                    x,
                    y,
                    size,
                    size,
                    labels,
                    (fade * c.setting_f("wheelOpacity", 98.) * 2.55) as u8,
                    p,
                );
            }
        }
        if strip {
            if bar.is_none() {
                bar = Some(Surface::new(f, false)?)
            }
            let surf = bar.as_mut().unwrap();
            let area = desktop::monitor(&c.app).or_else(|| c.app.primary_monitor().ok().flatten());
            let bottom = area
                .map(|m| m.work_area().position.y + m.work_area().size.height as i32)
                .unwrap_or(((b.y + b.h) * s) as i32);
            let height = (38. * s) as i32;
            if c.notch_hidden()
                || (c.setting_b("stripHide")
                    && (p.y < bottom - height - 14
                        || p.y > ((b.y + b.h) * s) as i32
                        || p.x < (b.x * s) as i32
                        || p.x >= ((b.x + b.w) * s) as i32))
            {
                surf.hide()
            } else {
                if last.elapsed().as_millis() > 1800 {
                    last = Instant::now();
                    groups.clear();
                    for row in desktop::windows().as_array().into_iter().flatten() {
                        let name = row["name"].as_str().unwrap_or("");
                        if let Some(g) = groups.iter_mut().find(|g| g.0 == name) {
                            g.1.push(row.clone())
                        } else if groups.len() < 7 {
                            groups.push((name.into(), vec![row.clone()]))
                        }
                    }
                }
                let mut labels = vec!["← Desk".into()];
                for (name, rows) in &groups {
                    labels.push(if rows.len() > 1 {
                        format!("{name} · {}", rows.len())
                    } else {
                        name.clone()
                    })
                }
                let media = sys::MEDIA.lock();
                labels.push(
                    media["title"]
                        .as_str()
                        .filter(|x| !x.is_empty())
                        .unwrap_or("Play / Pause")
                        .into(),
                );
                labels.push("Desk →".into());
                drop(media);
                let width = ((labels.len() as f64 * 105.).min(b.w - 24.) * s) as i32;
                surf.draw(
                    center - width / 2,
                    bottom - height - 6,
                    width,
                    height,
                    labels,
                    if c.setting_b("stripSmart") && !IsZoomed(GetForegroundWindow()).as_bool() {
                        185
                    } else {
                        252
                    },
                    p,
                );
            }
        }
        let mut msg = MSG::default();
        let mut picked = None;
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            if msg.message == WM_PAINT {
                for v in [&mut bar, &mut wheel, &mut pill].into_iter().flatten() {
                    if msg.hwnd == v.h {
                        v.content.clear()
                    }
                }
            }
            if msg.message == WM_LBUTTONUP
                || msg.message == WM_RBUTTONUP
                || msg.message == WM_MOUSEWHEEL
            {
                if let Some(v) = bar.as_ref().filter(|v| v.h == msg.hwnd) {
                    let i = hit(v.bounds, msg.pt, false, v.content.len());
                    if i >= 0 {
                        if msg.message == WM_MOUSEWHEEL {
                            let up = (msg.wParam.0 as i32 >> 16) > 0;
                            if let Some(group) =
                                groups.get((i as usize).wrapping_sub(1)).filter(|_| i > 0)
                            {
                                if let Ok(sessions) = desktop::audio(false, &Value::Null) {
                                    for a in sessions.as_array().into_iter().flatten().filter(|a| {
                                        a["name"] == group.0
                                            || group.1.iter().any(|w| w["pid"] == a["pid"])
                                    }) {
                                        let _ = desktop::audio(
                                            false,
                                            &json!({"pid":a["pid"],"level":a["level"].as_f64().unwrap_or(0.)+if up{0.04}else{-0.04}}),
                                        );
                                    }
                                }
                            } else if i == groups.len() as i32 + 1 {
                                sys::media_cmd(c, if up { "next" } else { "prev" }, None)
                            }
                        } else if i == 0 || i == groups.len() as i32 + 2 {
                            desktop::desktop(i != 0)
                        } else if let Some(g) = groups.get_mut(i as usize - 1) {
                            if !g.1.is_empty() {
                                let _ = desktop::window(&g.1[0]);
                                g.1.rotate_left(1)
                            }
                        } else {
                            sys::media_cmd(c, "toggle", None)
                        }
                    }
                }
                if pill.as_ref().is_some_and(|v| v.h == msg.hwnd) {
                    if msg.message == WM_RBUTTONUP {
                        plus::RING.store(true, Relaxed)
                    } else if msg.message == WM_LBUTTONUP {
                        c.toggle_island(json!({"tab":"live"}))
                    }
                }
                if let Some(w) = wheel.as_ref().filter(|w| w.h == msg.hwnd) {
                    if msg.message == WM_LBUTTONUP {
                        picked = Some(hit(w.bounds, msg.pt, true, 8))
                    }
                }
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if let Some(w) = wheel.as_ref() {
            if plus::RELEASE.swap(false, Relaxed)
                && c.setting_b("wheelRelease")
                && opened.elapsed().as_millis() > 150
                && w.hover >= 0
            {
                picked = Some(w.hover)
            }
            if GetAsyncKeyState(VK_ESCAPE.0 as _) < 0 || opened.elapsed().as_secs() > 20 {
                wheel = None
            } else if let Some(i) = picked {
                let id = entries
                    .get(i as usize)
                    .map(String::as_str)
                    .unwrap_or("music");
                if matches!(id, "folder" | "tools" | "back") {
                    entries = ring(
                        c,
                        match id {
                            "folder" => "Folder",
                            "tools" => "tools",
                            _ => &profile,
                        },
                    );
                } else {
                    activate(c, id.into());
                    wheel = None
                }
            }
        }
        let _ = MsgWaitForMultipleObjectsEx(
            None,
            if wheel.is_some() {
                20
            } else if strip {
                120
            } else {
                200
            },
            QS_ALLINPUT,
            MWMO_INPUTAVAILABLE,
        );
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sector_mapping() {
        let b = RECT {
            left: 0,
            top: 0,
            right: 400,
            bottom: 400,
        };
        for i in 0..8 {
            let (x, y) = point(400, i);
            assert_eq!(hit(b, POINT { x, y }, true, 8), i)
        }
        assert_eq!(hit(b, POINT { x: 200, y: 200 }, true, 8), -1);
        assert_eq!(hit(b, POINT { x: 399, y: 20 }, false, 4), 3);
    }
}
