use crate::core::Core;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use windows::core::{BOOL, HSTRING, PCWSTR};
use windows::Media::Control::{GlobalSystemMediaTransportControlsSession as Session, GlobalSystemMediaTransportControlsSessionManager as Manager, GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status};
use windows::Storage::Streams::{Buffer, DataReader, InputStreamOptions};
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{SHGetFileInfoW, SHQueryUserNotificationState, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON};
use windows::Win32::UI::WindowsAndMessaging::*;

pub struct Gpu {
    query: isize,
    counter: isize,
    made: i64,
}

impl Gpu {
    pub fn new() -> Gpu {
        Gpu { query: 0, counter: 0, made: 0 }
    }

    fn open(&mut self) {
        use windows::Win32::System::Performance::*;
        unsafe {
            if self.query != 0 {
                PdhCloseQuery(PDH_HQUERY(self.query as _));
                self.query = 0;
            }
            let mut q = PDH_HQUERY::default();
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut q) != 0 {
                return;
            }
            let mut c = PDH_HCOUNTER::default();
            if PdhAddEnglishCounterW(q, &HSTRING::from("\\GPU Engine(*engtype_3D)\\Utilization Percentage"), 0, &mut c) != 0 {
                PdhCloseQuery(q);
                return;
            }
            PdhCollectQueryData(q);
            self.query = q.0 as isize;
            self.counter = c.0 as isize;
            self.made = crate::store::now_ms();
        }
    }

    pub fn read(&mut self) -> Value {
        use windows::Win32::System::Performance::*;
        if self.query == 0 || crate::store::now_ms() - self.made > 20_000 {
            self.open();
            return Value::Null;
        }
        unsafe {
            let q = PDH_HQUERY(self.query as _);
            if PdhCollectQueryData(q) != 0 {
                return Value::Null;
            }
            let c = PDH_HCOUNTER(self.counter as _);
            let mut size = 0u32;
            let mut count = 0u32;
            let _ = PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut count, None);
            if size == 0 {
                return json!(0);
            }
            let mut buf = vec![0u8; size as usize];
            if PdhGetFormattedCounterArrayW(c, PDH_FMT_DOUBLE, &mut size, &mut count, Some(buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W)) != 0 {
                return Value::Null;
            }
            let items = std::slice::from_raw_parts(buf.as_ptr() as *const PDH_FMT_COUNTERVALUE_ITEM_W, count as usize);
            let sum: f64 = items.iter().map(|i| i.FmtValue.Anonymous.doubleValue).sum();
            json!((sum.min(100.0) * 10.0).round() / 10.0)
        }
    }
}

fn title_of(h: HWND) -> String {
    unsafe {
        let mut buf = [0u16; 512];
        let n = GetWindowTextW(h, &mut buf);
        String::from_utf16_lossy(&buf[..n.max(0) as usize])
    }
}

pub fn top_windows() -> Vec<(HWND, u32, String)> {
    unsafe extern "system" fn cb(h: HWND, l: LPARAM) -> BOOL {
        let out = &mut *(l.0 as *mut Vec<(HWND, u32, String)>);
        if IsWindowVisible(h).as_bool() && GetWindow(h, GW_OWNER).map(|o| o.0.is_null()).unwrap_or(true) {
            let t = title_of(h);
            if !t.is_empty() {
                let mut pid = 0u32;
                GetWindowThreadProcessId(h, Some(&mut pid));
                out.push((h, pid, t));
            }
        }
        BOOL(1)
    }
    let mut out: Vec<(HWND, u32, String)> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(cb), LPARAM(&mut out as *mut _ as isize));
    }
    out
}

pub fn window_titles() -> HashMap<u32, String> {
    let mut m = HashMap::new();
    for (_, pid, t) in top_windows() {
        m.entry(pid).or_insert(t);
    }
    m
}

pub fn activate(needles: &[String]) -> String {
    let wins = top_windows();
    for n in needles.iter().map(|n| n.trim().to_lowercase()).filter(|n| !n.is_empty()) {
        if let Some((h, _, t)) = wins.iter().find(|(_, _, t)| t.to_lowercase().contains(&n)) {
            unsafe {
                if IsIconic(*h).as_bool() {
                    let _ = ShowWindow(*h, SW_RESTORE);
                }
                keybd_event(VK_MENU.0 as u8, 0, KEYBD_EVENT_FLAGS(0), 0);
                keybd_event(VK_MENU.0 as u8, 0, KEYEVENTF_KEYUP, 0);
                let _ = SetForegroundWindow(*h);
            }
            return t.clone();
        }
    }
    String::new()
}

fn endpoint() -> Option<IAudioEndpointVolume> {
    unsafe {
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let dev = en.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
        dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None).ok()
    }
}

fn com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

pub fn set_volume(v: f64) {
    std::thread::spawn(move || {
        com();
        if let Some(e) = endpoint() {
            unsafe {
                let _ = e.SetMasterVolumeLevelScalar(v as f32, std::ptr::null());
                if v > 0.0 {
                    let _ = e.SetMute(false, std::ptr::null());
                }
            }
        }
    });
}

pub fn toggle_mute() {
    std::thread::spawn(|| {
        com();
        if let Some(e) = endpoint() {
            unsafe {
                let m = e.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                let _ = e.SetMute(!m, std::ptr::null());
            }
        }
    });
}

fn session(mgr: &Manager) -> Option<Session> {
    let all: Vec<Session> = mgr.GetSessions().ok().map(|v| v.into_iter().collect()).unwrap_or_default();
    if let Some(s) = all.iter().find(|s| s.SourceAppUserModelId().map(|a| a.to_string().to_lowercase().contains("spotify")).unwrap_or(false)) {
        return Some(s.clone());
    }
    mgr.GetCurrentSession().ok().or_else(|| all.first().cloned())
}

fn ticks_to_ms(t: i64) -> f64 {
    (t as f64 / 10_000.0).round()
}

fn read_art(p: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties) -> Option<String> {
    if crate::plus::LEAN.load(std::sync::atomic::Ordering::Relaxed){return None;}
    let thumb = p.Thumbnail().ok()?;
    let stream = thumb.OpenReadAsync().ok()?.join().ok()?;
    let size = stream.Size().ok()? as u32;
    if size == 0 || size > 2_000_000 {
        return None;
    }
    let buf = Buffer::Create(size).ok()?;
    let out = stream.ReadAsync(&buf, size, InputStreamOptions::None).ok()?.join().ok()?;
    let len = out.Length().ok()? as usize;
    let reader = DataReader::FromBuffer(&out).ok()?;
    let mut bytes = vec![0u8; len];
    reader.ReadBytes(&mut bytes).ok()?;
    let mime = if bytes.first() == Some(&0x89) { "image/png" } else { "image/jpeg" };
    use base64::Engine;
    Some(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

fn send_media(core: &Core, mgr: Option<&Manager>, last_key: &mut String) -> bool {
    let Some(s) = mgr.and_then(session) else {
        super::publish_media(core, json!({ "has": false }), None);
        return false;
    };
    let Some(p) = s.TryGetMediaPropertiesAsync().ok().and_then(|o| o.join().ok()) else {
        super::publish_media(core, json!({ "has": false }), None);
        return false;
    };
    let title = p.Title().map(|x| x.to_string()).unwrap_or_default();
    let artist = p.Artist().map(|x| x.to_string()).unwrap_or_default();
    let album = p.AlbumTitle().map(|x| x.to_string()).unwrap_or_default();
    let playing = s.GetPlaybackInfo().ok().and_then(|i| i.PlaybackStatus().ok()).map(|st| st == Status::Playing).unwrap_or(false);
    let (pos, dur, updated) = s.GetTimelineProperties().ok().map(|t| {
        let pos = t.Position().map(|d| ticks_to_ms(d.Duration)).unwrap_or(0.0);
        let dur = t.EndTime().map(|d| ticks_to_ms(d.Duration)).unwrap_or(0.0);
        let upd = t.LastUpdatedTime().map(|d| ((d.UniversalTime - 116_444_736_000_000_000) / 10_000) as f64).unwrap_or(0.0);
        (pos, dur, upd)
    }).unwrap_or((0.0, 0.0, 0.0));
    let key = format!("{title}|{artist}");
    let art = if key != *last_key {
        *last_key = key.clone();
        read_art(&p)
    } else {
        None
    };
    let app = s.SourceAppUserModelId().map(|x| x.to_string()).unwrap_or_default();
    super::publish_media(core, json!({ "has": true, "app": app, "title": title, "artist": artist, "album": album, "playing": playing, "pos": pos, "dur": dur, "updated": updated, "key": key }), art);
    playing
}

static CMD: parking_lot::Mutex<Vec<(String, Option<f64>)>> = parking_lot::Mutex::new(Vec::new());

pub fn media_cmd(_core: &Arc<Core>, cmd: &str, arg: Option<f64>) {
    if ["toggle", "next", "prev", "seek"].contains(&cmd) {
        CMD.lock().push((cmd.to_string(), arg));
    }
}

fn run_cmd(mgr: &Manager, cmd: &str, arg: Option<f64>) {
    let Some(s) = session(mgr) else { return };
    let _ = match cmd {
        "toggle" => s.TryTogglePlayPauseAsync().ok().map(|o| o.join()),
        "next" => s.TrySkipNextAsync().ok().map(|o| o.join()),
        "prev" => s.TrySkipPreviousAsync().ok().map(|o| o.join()),
        "seek" => s.TryChangePlaybackPositionAsync((arg.unwrap_or(0.0) * 10_000.0) as i64).ok().map(|o| o.join()),
        _ => None,
    };
}

/// Windows reports the brightness of the built-in screen, whichever way it was changed.
/// Computers without one never send a change.
fn watch_brightness(core: &Arc<Core>) {
    use windows::core::GUID;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Power::{PowerSettingRegisterNotification, DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, POWERBROADCAST_SETTING};
    const CURRENT_BRIGHTNESS: GUID = GUID::from_u128(0x8ffee2c6_2d01_46be_adb9_398addc5b4ff);
    static CORE: once_cell::sync::OnceCell<Arc<Core>> = once_cell::sync::OnceCell::new();
    static LAST: parking_lot::Mutex<Option<u32>> = parking_lot::Mutex::new(None);
    unsafe extern "system" fn changed(_: *const core::ffi::c_void, kind: u32, data: *const core::ffi::c_void) -> u32 {
        const PBT_POWERSETTINGCHANGE: u32 = 0x8013;
        if kind != PBT_POWERSETTINGCHANGE || data.is_null() {
            return 0;
        }
        let s = &*(data as *const POWERBROADCAST_SETTING);
        if s.PowerSetting != CURRENT_BRIGHTNESS || s.DataLength < 4 {
            return 0;
        }
        let v = (s.Data.as_ptr() as *const u32).read_unaligned().min(100);
        // The first report is the current level, not a change.
        let before = LAST.lock().replace(v);
        if let (Some(core), Some(b)) = (CORE.get(), before) {
            if b != v && core.setting("brightnessHud") != false {
                core.broadcast("hud", json!({ "kind": "brightness", "v": v }));
            }
        }
        0
    }
    if CORE.set(core.clone()).is_err() {
        return;
    }
    // Both live as long as the app, because the subscription does too.
    let params = Box::leak(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS { Callback: Some(changed), Context: std::ptr::null_mut() }));
    let mut handle = std::ptr::null_mut();
    unsafe {
        let _ = PowerSettingRegisterNotification(&CURRENT_BRIGHTNESS, DEVICE_NOTIFY_CALLBACK, HANDLE(params as *mut _ as *mut _), &mut handle);
    }
}

pub fn native_loop(core: Arc<Core>) {
    com();
    watch_brightness(&core);
    let mgr = Manager::RequestAsync().ok().and_then(|o| o.join().ok());
    let mut vol_ep = endpoint();
    let mut last_key = String::new();
    let mut playing = false;
    let mut last_keys: Option<(bool, bool)> = None;
    let mut last_fs: Option<bool> = None;
    let mut vol_init = true;
    let mut tick: u64 = 0;
    while super::running() {
        let cmds: Vec<(String, Option<f64>)> = std::mem::take(&mut *CMD.lock());
        if !cmds.is_empty() {
            if let Some(m) = mgr.as_ref() {
                for (c, a) in cmds {
                    run_cmd(m, &c, a);
                }
                std::thread::sleep(Duration::from_millis(150));
                playing = send_media(&core, Some(m), &mut last_key);
            }
        }
        unsafe {
            let caps = GetKeyState(VK_CAPITAL.0 as i32) & 1 == 1;
            let num = GetKeyState(VK_NUMLOCK.0 as i32) & 1 == 1;
            if let Some((pc, pn)) = last_keys {
                if core.setting("capsIndicator").as_bool() != Some(false) {
                    if pc != caps {
                        core.broadcast("hud", json!({ "kind": "caps", "on": caps }));
                    } else if pn != num {
                        core.broadcast("hud", json!({ "kind": "num", "on": num }));
                    }
                }
            }
            last_keys = Some((caps, num));
        }
        if tick % 2 == 0 {
            if tick % 40 == 0 {
                vol_ep = endpoint();
            }
            if let Some(e) = vol_ep.as_ref() {
                unsafe {
                    if let (Ok(v), Ok(m)) = (e.GetMasterVolumeLevelScalar(), e.GetMute()) {
                        super::publish_volume(&core, v as f64 * 100.0, m.as_bool(), vol_init);
                        vol_init = false;
                    }
                }
            }
        }
        if tick % (if playing { 4 } else { 12 }) == 0 {
            playing = send_media(&core, mgr.as_ref(), &mut last_key);
        }
        if tick % 10 == 3 {
            let fs = unsafe { SHQueryUserNotificationState().map(|s| [2, 3, 4].contains(&s.0)).unwrap_or(false) };
            if last_fs != Some(fs) {
                last_fs = Some(fs);
                core.set_fullscreen(fs);
                crate::plus::GAME.store(fs,std::sync::atomic::Ordering::Relaxed);core.broadcast("plus:game",json!(fs));
            }
        }
        tick += 1;
        std::thread::sleep(Duration::from_millis(if last_fs==Some(true)&&core.setting_b("gameEco"){800}else{250}));
    }
}

pub fn set_wallpaper(file: &str, style: &str) -> bool {
    use windows::Win32::System::Registry::*;
    let ws = match style {
        "fit" => "6",
        "stretch" => "2",
        "center" => "0",
        "span" => "22",
        _ => "10",
    };
    unsafe {
        let mut key = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from("Control Panel\\Desktop"), Some(0), KEY_SET_VALUE, &mut key).is_ok() {
            for (n, v) in [("WallpaperStyle", ws), ("TileWallpaper", "0")] {
                let w: Vec<u16> = v.encode_utf16().chain(std::iter::once(0)).collect();
                let b = std::slice::from_raw_parts(w.as_ptr() as *const u8, w.len() * 2);
                let _ = RegSetValueExW(key, &HSTRING::from(n), Some(0), REG_SZ, Some(b));
            }
            let _ = RegCloseKey(key);
        }
        let mut path: Vec<u16> = file.encode_utf16().chain(std::iter::once(0)).collect();
        SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, Some(path.as_mut_ptr() as *mut _), SPIF_UPDATEINIFILE | SPIF_SENDCHANGE).is_ok()
    }
}

pub fn current_wallpaper() -> String {
    let t = dirs::config_dir().unwrap_or_default().join("Microsoft").join("Windows").join("Themes").join("TranscodedWallpaper");
    let mut buf = [0u16; 1024];
    unsafe {
        if SystemParametersInfoW(SPI_GETDESKWALLPAPER, buf.len() as u32, Some(buf.as_mut_ptr() as *mut _), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0)).is_ok() {
            let n = buf.iter().position(|c| *c == 0).unwrap_or(0);
            let p = String::from_utf16_lossy(&buf[..n]);
            if !p.is_empty() && std::path::Path::new(&p).exists() {
                return p;
            }
        }
    }
    if t.exists() {
        return t.to_string_lossy().to_string();
    }
    String::new()
}

pub fn paste() {
    let key = |vk: VIRTUAL_KEY, up: bool| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) }, time: 0, dwExtraInfo: 0 } },
    };
    let inputs = [key(VK_CONTROL, false), key(VK_V, false), key(VK_V, true), key(VK_CONTROL, true)];
    unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
    std::thread::sleep(Duration::from_millis(120));
}

static ICON_LOCK: parking_lot::Mutex<()> = parking_lot::Mutex::new(());

pub fn file_icon_png(p: &std::path::Path) -> Option<Vec<u8>> {
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_ICONONLY};
    use windows::Win32::System::Com::{CoUninitialize, COINIT_APARTMENTTHREADED};
    let _guard = ICON_LOCK.lock();
    unsafe {
        let initialized=CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let w=HSTRING::from(p.as_os_str());
        let png = (|| {
            let item: IShellItemImageFactory=SHCreateItemFromParsingName(&w,None).ok()?;
            let bmp=item.GetImage(windows::Win32::Foundation::SIZE{cx:64,cy:64},SIIGBF_ICONONLY).ok()?;
            let out=bitmap_png(bmp,true);
            let _=DeleteObject(bmp.into());
            out
        })().or_else(|| {
            let mut info=SHFILEINFOW::default();
            if SHGetFileInfoW(&w,Default::default(),Some(&mut info),std::mem::size_of::<SHFILEINFOW>() as u32, SHGFI_ICON|SHGFI_LARGEICON)==0 || info.hIcon.is_invalid(){return None;}
            let mut ii=ICONINFO::default();
            let out=GetIconInfo(info.hIcon,&mut ii).ok().and_then(|_|bitmap_png(ii.hbmColor,false));
            if !ii.hbmColor.is_invalid(){let _=DeleteObject(ii.hbmColor.into());}
            if !ii.hbmMask.is_invalid(){let _=DeleteObject(ii.hbmMask.into());}
            let _=DestroyIcon(info.hIcon);
            out
        });
        if initialized{CoUninitialize()}
        png
    }
}

fn bitmap_png(bitmap: windows::Win32::Graphics::Gdi::HBITMAP, from_shell: bool)->Option<Vec<u8>>{
    use windows::Win32::Graphics::Gdi::*;
    unsafe {
            let mut bm = BITMAP::default();
            GetObjectW(bitmap.into(), std::mem::size_of::<BITMAP>() as i32, Some(&mut bm as *mut _ as *mut _));
            let (w, h) = (bm.bmWidth, bm.bmHeight);
            if w <= 0 || h <= 0 || w > 512 || h > 512 {
                return None;
            }
            let mut bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
            let mut px = vec![0u8; (w * h * 4) as usize];
            let dc = GetDC(None);
            let lines = GetDIBits(dc, bitmap, 0, h as u32, Some(px.as_mut_ptr() as *mut _), &mut bi, DIB_RGB_COLORS);
            ReleaseDC(None, dc);
            if lines == 0 {
                return None;
            }
            let has_alpha = px.chunks(4).any(|c| c[3] != 0);
            for c in px.chunks_mut(4) {
                c.swap(0, 2);
                if !has_alpha {
                    c[3] = 255;
                }
            }
            if !has_alpha && from_shell {return None;}
            let img = image::RgbaImage::from_raw(w as u32, h as u32, px)?;
            let mut png = Vec::new();
            image::DynamicImage::ImageRgba8(img).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).ok()?;
            Some(png)
    }
}
