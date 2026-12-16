use crate::{core::Core, sys::win};
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::sync::Arc;
use windows::{
    core::Interface,
    Win32::{
        Foundation::*,
        Media::Audio::*,
        System::{Com::*, Power::*, Threading::*},
        UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};

static LAST: Mutex<Option<(i32, i32)>> = Mutex::new(None);
static POCKET: Mutex<Vec<(isize, u32)>> = Mutex::new(Vec::new());
pub fn monitor(app: &tauri::AppHandle) -> Option<tauri::Monitor> {
    let (x, y) = (*LAST.lock())?;
    app.monitor_from_point(x as _, y as _).ok().flatten()
}
fn image_path(pid: u32) -> Option<String> {
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
            return None;
        };
        let mut b = [0u16; 1024];
        let mut n = b.len() as u32;
        let ok = QueryFullProcessImageNameW(
            h,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(b.as_mut_ptr()),
            &mut n,
        )
        .is_ok();
        let _ = CloseHandle(h);
        ok.then(|| String::from_utf16_lossy(&b[..n as usize]))
    }
}
fn process_label(path: Option<&str>, pid: u32) -> String {
    path.and_then(|s| std::path::Path::new(s).file_stem())
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| format!("PID {pid}"))
}
fn name(pid: u32) -> String {
    process_label(image_path(pid).as_deref(), pid)
}
fn pid(h: HWND) -> u32 {
    let mut p = 0;
    unsafe {
        GetWindowThreadProcessId(h, Some(&mut p));
    }
    p
}
pub fn foreground() -> String {
    unsafe { name(pid(GetForegroundWindow())) }
}
pub fn audio(capture: bool, request: &Value) -> windows::core::Result<Value> {
    unsafe {
        let init = CoInitializeEx(None, COINIT_MULTITHREADED);
        struct Guard(bool);
        impl Drop for Guard {
            fn drop(&mut self) {
                if self.0 {
                    unsafe { CoUninitialize() }
                }
            }
        }
        let _guard = Guard(init.is_ok());
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let dev =
            en.GetDefaultAudioEndpoint(if capture { eCapture } else { eRender }, eMultimedia)?;
        if capture && request["mute"].is_boolean() {
            let endpoint = dev.Activate::<Endpoints::IAudioEndpointVolume>(CLSCTX_ALL, None)?;
            endpoint.SetMute(request["mute"] == true, std::ptr::null())?;
            return Ok(json!(endpoint.GetMute()?.as_bool()));
        }
        let mgr = dev.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)?;
        let sessions = mgr.GetSessionEnumerator()?;
        let mut out = Vec::new();
        for i in 0..sessions.GetCount()? {
            let Ok(s) = sessions.GetSession(i) else {
                continue;
            };
            if capture && s.GetState()? != AudioSessionStateActive {
                continue;
            }
            let Ok(p) = s.cast::<IAudioSessionControl2>()?.GetProcessId() else {
                continue;
            };
            if p == 0 || out.iter().any(|v: &Value| v["pid"] == p) && request.is_null() {
                continue;
            }
            let v = s.cast::<ISimpleAudioVolume>()?;
            if !capture && request["pid"] == p {
                if let Some(x) = request["level"].as_f64() {
                    v.SetMasterVolume(x.clamp(0., 1.) as f32, std::ptr::null())?;
                }
            }
            if !out.iter().any(|v: &Value| v["pid"] == p) {
                out.push(json!({"pid":p,"name":name(p),"level":v.GetMasterVolume()?}));
            }
        }
        Ok(json!(out))
    }
}
pub fn power() -> Option<(u8, bool)> {
    unsafe {
        let mut s = SYSTEM_POWER_STATUS::default();
        GetSystemPowerStatus(&mut s).ok()?;
        (s.BatteryLifePercent <= 100 && s.BatteryFlag != 128)
            .then_some((s.BatteryLifePercent, s.ACLineStatus == 1))
    }
}
pub fn bluetooth() -> windows::core::Result<Vec<String>> {
    use windows::{
        core::HSTRING,
        Devices::{Bluetooth::*, Enumeration::*},
        Foundation::IPropertyValue,
    };
    let mut list = vec![];
    let key = HSTRING::from("{104EA319-6EE2-4701-BD47-8DDBF425BBE5} 2");
    for query in [
        BluetoothDevice::GetDeviceSelectorFromConnectionStatus(
            BluetoothConnectionStatus::Connected,
        )?,
        BluetoothLEDevice::GetDeviceSelectorFromConnectionStatus(
            BluetoothConnectionStatus::Connected,
        )?,
    ] {
        let props = windows_collections::IIterable::<HSTRING>::from(vec![key.clone()]);
        let devices =
            DeviceInformation::FindAllAsyncAqsFilterAndAdditionalProperties(&query, &props)?
                .join()?;
        for d in devices {
            let mut n = d.Name()?.to_string();
            if n.is_empty() {
                continue;
            }
            if let Ok(b) = d
                .Properties()?
                .Lookup(&key)
                .and_then(|p| p.cast::<IPropertyValue>())
                .and_then(|p| p.GetUInt8())
            {
                if b <= 100 {
                    n.push_str(&format!(" · {b}%"));
                }
            }
            list.push(n)
        }
    }
    list.sort();
    list.dedup();
    Ok(list)
}
pub fn windows() -> Value { window_list(false) }
pub fn window_list(icons: bool) -> Value {
    let mut out = vec![];
    let all = win::top_windows();
    let mut saved = POCKET.lock();
    saved.retain(|(id, p)| {
        all.iter()
            .any(|(h, k, _)| h.0 as isize == *id && k == p && unsafe { IsIconic(*h).as_bool() })
    });
    let ids = saved.clone();
    drop(saved);
    for (h, p, t) in all {
        if p == std::process::id() || t == "Program Manager" {
            continue;
        }
        let id = h.0 as isize;
        let path = image_path(p);
        let icon = if icons { path.as_deref().and_then(crate::sys::app_icon) } else { None };
        out.push(json!({"id":id,"pid":p,"name":process_label(path.as_deref(),p),"icon":icon,"title":t,"saved":ids.contains(&(id,p))}));
    }
    json!(out)
}
pub fn window(a: &Value) -> Result<Value, String> {
    for (h, p, _) in win::top_windows() {
        let id = h.0 as isize;
        if p == std::process::id() || a["id"] != id as i64 || a["pid"] != p {
            continue;
        }
        let mut saved = POCKET.lock();
        saved.retain(|i| *i != (id, p));
        unsafe {
            if a["save"] == true {
                saved.push((id, p));
                let _ = ShowWindowAsync(h, SW_MINIMIZE);
            } else {
                if IsIconic(h).as_bool() {
                    let _ = ShowWindowAsync(h, SW_RESTORE);
                }
                let _ = SetForegroundWindow(h);
            }
        }
        return Ok(Value::Null);
    }
    Err("Window closed".into())
}
pub fn desktop(right: bool) {
    unsafe {
        let arrow = if right { VK_RIGHT } else { VK_LEFT };
        let keys = [VK_LWIN, VK_CONTROL, arrow, arrow, VK_CONTROL, VK_LWIN];
        let mut input = [INPUT::default(); 6];
        for (i, k) in keys.iter().enumerate() {
            input[i].r#type = INPUT_KEYBOARD;
            input[i].Anonymous.ki = KEYBDINPUT {
                wVk: *k,
                dwFlags: if i >= 3 {
                    KEYEVENTF_KEYUP
                } else {
                    Default::default()
                },
                ..Default::default()
            };
        }
        SendInput(&input, std::mem::size_of::<INPUT>() as _);
    }
}
pub fn track(c: &Arc<Core>) {
    let mut side = false;
    let mut drag = None;
    let mut screen = None;
    while crate::sys::running() {
        unsafe {
            let follow = c.setting_b("followDisplay");
            let pocket = c.setting_b("dropPocket");
            let mouse = c.setting_b("mouseWheelKey");
            if !follow && !pocket && !mouse && screen.is_none() && !side && drag.is_none() {
                std::thread::sleep(std::time::Duration::from_millis(950));
                continue;
            }
            let h = GetForegroundWindow();
            let p = pid(h);
            let mut r = RECT::default();
            if follow
                && p != 0
                && p != std::process::id()
                && GetWindowRect(h, &mut r).is_ok()
                && !IsIconic(h).as_bool()
            {
                *LAST.lock() = Some(((r.left + r.right) / 2, (r.top + r.bottom) / 2));
            } else if !follow {
                *LAST.lock() = None;
            }
            if follow || screen.is_some() {
                let next = monitor(&c.app).map(|m| *m.position());
                if next != screen {
                    screen = next;
                    crate::wins::place_island(c);
                    crate::wins::place_hotzone(c);
                }
            }
            let down = mouse && GetAsyncKeyState(VK_XBUTTON1.0 as _) < 0;
            if down && !side {
                crate::wheel::toggle(c)
            } else if !down && side {
                crate::plus::RELEASE.store(true, std::sync::atomic::Ordering::Relaxed);
                use tauri::Emitter;
                let _ = c.app.emit_to("wheel", "wheel:release", ());
            }
            side = down;
            if pocket
                && GetAsyncKeyState(VK_LBUTTON.0 as _) < 0
                && p != std::process::id()
                && GetWindowRect(h, &mut r).is_ok()
            {
                if drag.is_none() {
                    drag = Some((h, p, r.left, r.top))
                }
            } else if let Some((w, k, x, y)) = drag.take() {
                if pocket
                    && h == w
                    && p == k
                    && GetWindowRect(h, &mut r).is_ok()
                    && ((r.left - x).abs() > 12 || (r.top - y).abs() > 12)
                {
                    if let Ok(pos) = c.app.cursor_position() {
                        let (b, s) = crate::wins::primary(&c.app);
                        if (pos.x / s - b.x - b.w / 2. - c.setting_f("notchOffset", 0.)).abs()
                            < 112.
                            && (0.0..42.).contains(&(pos.y / s - b.y))
                        {
                            let _ = window(&json!({"id":h.0 as isize,"pid":p,"save":true}));
                            c.notify(json!({"title":"Window Pocket","text":name(p),"kind":"done"}));
                        }
                    }
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(if mouse || pocket {
                55
            } else if follow {
                500
            } else {
                1500
            }));
        }
    }
}
