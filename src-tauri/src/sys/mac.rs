//! macOS integrations that have no cross-platform crate in the project:
//! window level, pointer tracking, app icons, window list, battery and Bluetooth.
use crate::core::Core;
use crate::platform::{osa, run};
use objc2::rc::autoreleasepool;
use objc2::{AllocAnyThread, MainThreadMarker};
use objc2_app_kit::*;
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::ffi::c_void;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tauri::{Emitter, WebviewWindow};

/// Same level as status items, so the island draws over the menu bar.
const LEVEL: isize = 25;
static INSET: AtomicU32 = AtomicU32::new(0);
static POCKET: Mutex<Vec<i64>> = Mutex::new(Vec::new());
static MIC_LEVEL: AtomicU32 = AtomicU32::new(75);

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventCreate(source: *const c_void) -> *const c_void;
    fn CGEventGetLocation(event: *const c_void) -> NSPoint;
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(cf: *const c_void);
}

#[repr(C)]
struct Address {
    selector: u32,
    scope: u32,
    element: u32,
}
#[link(name = "CoreAudio", kind = "framework")]
extern "C" {
    fn AudioObjectGetPropertyData(id: u32, at: *const Address, qualifier_size: u32, qualifier: *const c_void, size: *mut u32, data: *mut c_void) -> i32;
    fn AudioObjectSetPropertyData(id: u32, at: *const Address, qualifier_size: u32, qualifier: *const c_void, size: u32, data: *const c_void) -> i32;
}
const OUTPUT: u32 = u32::from_be_bytes(*b"outp");
const VOLUME: Address = Address { selector: u32::from_be_bytes(*b"vmvc"), scope: OUTPUT, element: 0 };
const MUTE: Address = Address { selector: u32::from_be_bytes(*b"mute"), scope: OUTPUT, element: 0 };

// Every property used here is four bytes wide.
fn audio_get<T: Copy + Default>(id: u32, at: &Address) -> Option<T> {
    let mut v = T::default();
    let mut size = std::mem::size_of::<T>() as u32;
    let r = unsafe { AudioObjectGetPropertyData(id, at, 0, std::ptr::null(), &mut size, &mut v as *mut T as *mut c_void) };
    (r == 0).then_some(v)
}

fn audio_set<T: Copy>(id: u32, at: &Address, v: T) -> bool {
    unsafe { AudioObjectSetPropertyData(id, at, 0, std::ptr::null(), std::mem::size_of::<T>() as u32, &v as *const T as *const c_void) == 0 }
}

fn output_device() -> Option<u32> {
    let at = Address { selector: u32::from_be_bytes(*b"dOut"), scope: u32::from_be_bytes(*b"glob"), element: 0 };
    audio_get::<u32>(1, &at).filter(|d| *d != 0)
}

/// Output volume in percent and mute state, read from CoreAudio. Starting osascript
/// for every poll cost more CPU than the rest of the app.
pub fn volume() -> Option<(f64, bool)> {
    let d = output_device()?;
    let v = audio_get::<f32>(d, &VOLUME)?;
    Some(((v as f64 * 100.0).round(), audio_get::<u32>(d, &MUTE).unwrap_or(0) != 0))
}

pub fn set_volume(v: f64) -> bool {
    output_device().is_some_and(|d| audio_set(d, &VOLUME, v.clamp(0.0, 1.0) as f32))
}

pub fn toggle_mute() -> bool {
    output_device().is_some_and(|d| audio_get::<u32>(d, &MUTE).is_some_and(|m| audio_set(d, &MUTE, u32::from(m == 0))))
}

/// Global pointer position in points, measured from the top left of the main display.
fn pointer() -> Option<(f64, f64)> {
    unsafe {
        let e = CGEventCreate(std::ptr::null());
        if e.is_null() {
            return None;
        }
        let p = CGEventGetLocation(e);
        CFRelease(e);
        Some((p.x, p.y))
    }
}

/// Height hidden by the camera housing on notched MacBooks, or 0.
pub fn top_inset() -> f64 {
    INSET.load(Ordering::Relaxed) as f64
}

pub fn refresh_inset(app: &tauri::AppHandle) {
    let _ = app.run_on_main_thread(|| {
        let Some(mtm) = MainThreadMarker::new() else { return };
        let top = NSScreen::screens(mtm).iter().next().map(|s| s.safeAreaInsets().top).unwrap_or(0.0);
        INSET.store(top.max(0.0).round() as u32, Ordering::Relaxed);
    });
}

/// Puts an overlay above the menu bar on every space. `fullscreen` also allows it over full-screen apps.
pub fn elevate(w: &WebviewWindow, fullscreen: bool, show: bool) {
    let win = w.clone();
    let _ = w.run_on_main_thread(move || {
        let Ok(ptr) = win.ns_window() else { return };
        if ptr.is_null() {
            return;
        }
        let ns = unsafe { &*(ptr as *const NSWindow) };
        let mut b = NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::Stationary | NSWindowCollectionBehavior::IgnoresCycle;
        b |= if fullscreen { NSWindowCollectionBehavior::FullScreenAuxiliary } else { NSWindowCollectionBehavior::FullScreenNone };
        if ns.collectionBehavior() != b {
            ns.setCollectionBehavior(b);
        }
        if ns.level() != LEVEL {
            ns.setLevel(LEVEL);
        }
        if show {
            // Shows the window without activating HoverDock or taking keyboard focus.
            ns.orderFrontRegardless();
        }
    });
}

/// WebKit only reports hover to the key window, so the island gets the pointer from here.
pub fn track_pointer(core: Arc<Core>) {
    std::thread::spawn(move || {
        let mut last = (f64::MIN, f64::MIN);
        let mut inside = false;
        let mut caps = caps_lock();
        let mut moved = std::time::Instant::now();
        while crate::sys::running() {
            let still = moved.elapsed() > Duration::from_secs(2);
            std::thread::sleep(Duration::from_millis(if still { 160 } else if inside { 33 } else { 80 }));
            let now = caps_lock();
            if now != caps {
                caps = now;
                if core.setting_b("capsIndicator") {
                    core.broadcast("hud", json!({ "kind": "caps", "on": caps }));
                }
            }
            let Some(p) = pointer() else { continue };
            if p == last {
                continue;
            }
            last = p;
            moved = std::time::Instant::now();
            let r = crate::wins::island_rect();
            // The closed island only covers the top of its window.
            let h = if core.win.lock().panel_open { r.h } else { 150.0 };
            let (x, y) = (p.0 - r.x, p.1 - r.y);
            let hit = x >= 0.0 && x < r.w && y >= 0.0 && y < h;
            if hit || inside {
                let _ = core.app.emit_to("island", "island:pointer", json!({ "x": x, "y": y, "inside": hit }));
            }
            inside = hit;
        }
    });
}

fn caps_lock() -> bool {
    NSEvent::modifierFlags_class().contains(NSEventModifierFlags::CapsLock)
}

pub fn file_icon_png(p: &Path) -> Option<Vec<u8>> {
    const SIZE: isize = 96;
    if !p.exists() {
        return None;
    }
    autoreleasepool(|_| unsafe {
        let img = NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(&p.to_string_lossy()));
        let rep = NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(), std::ptr::null_mut(), SIZE, SIZE, 8, 4, true, false, NSDeviceRGBColorSpace, 0, 0,
        )?;
        let ctx = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
        NSGraphicsContext::saveGraphicsState_class();
        NSGraphicsContext::setCurrentContext(Some(&ctx));
        img.drawInRect(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(SIZE as f64, SIZE as f64)));
        ctx.flushGraphics();
        NSGraphicsContext::restoreGraphicsState_class();
        rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()).map(|d| d.to_vec())
    })
}

/// Apps with a Dock icon, by process id.
pub fn apps() -> HashMap<u32, String> {
    autoreleasepool(|_| {
        NSWorkspace::sharedWorkspace()
            .runningApplications()
            .iter()
            .filter(|a| a.activationPolicy() == NSApplicationActivationPolicy::Regular)
            .filter_map(|a| Some((a.processIdentifier() as u32, a.localizedName()?.to_string())))
            .collect()
    })
}

/// Spotify or Music if one is open. The bundle id does not depend on the system language.
pub fn player() -> Option<String> {
    autoreleasepool(|_| {
        let ids: Vec<String> = NSWorkspace::sharedWorkspace().runningApplications().iter().filter_map(|a| a.bundleIdentifier()).map(|s| s.to_string()).collect();
        [("com.spotify.client", "Spotify"), ("com.apple.Music", "Music")].iter().find(|(id, _)| ids.iter().any(|x| x == id)).map(|p| p.1.to_string())
    })
}

pub fn foreground() -> String {
    autoreleasepool(|_| NSWorkspace::sharedWorkspace().frontmostApplication().and_then(|a| a.localizedName()).map(|n| n.to_string()).unwrap_or_default())
}

pub fn clipboard_seq() -> u32 {
    autoreleasepool(|_| NSPasteboard::generalPasteboard().changeCount() as u32)
}

/// Password managers mark secrets with these types so that clipboard history skips them.
pub fn clipboard_private() -> bool {
    autoreleasepool(|_| {
        NSPasteboard::generalPasteboard().types().is_some_and(|l| {
            l.iter().any(|t| matches!(t.to_string().as_str(), "org.nspasteboard.ConcealedType" | "org.nspasteboard.TransientType"))
        })
    })
}

/// Battery percentage and whether the Mac is plugged in. `None` on a Mac without a battery.
pub fn power() -> Option<(u8, bool)> {
    parse_power(&run("pmset", &["-g", "batt"], 5)?.1)
}

fn parse_power(text: &str) -> Option<(u8, bool)> {
    let line = text.lines().find(|l| l.contains("InternalBattery"))?;
    let pct = line.split('%').next()?.rsplit(|c: char| !c.is_ascii_digit()).next()?.parse().ok()?;
    Some((pct, text.contains("'AC Power'")))
}

pub fn bluetooth() -> Option<Vec<String>> {
    let (_, out, _) = run("system_profiler", &["SPBluetoothDataType", "-json"], 15)?;
    parse_bluetooth(&serde_json::from_str(&out).ok()?)
}

fn parse_bluetooth(v: &Value) -> Option<Vec<String>> {
    let mut list: Vec<String> = v["SPBluetoothDataType"].as_array()?.iter()
        .flat_map(|c| c["device_connected"].as_array().cloned().unwrap_or_default())
        .filter_map(|d| {
            let (name, info) = d.as_object()?.iter().next()?;
            let level = ["device_batteryLevelMain", "device_batteryLevel", "device_batteryLevelLeft"].iter().find_map(|k| info[*k].as_str());
            Some(match level {
                Some(l) => format!("{name} · {l}"),
                None => name.clone(),
            })
        })
        .collect();
    list.sort();
    list.dedup();
    Some(list)
}

const WINDOWS: &str = r#"const out=[];
for (const p of Application('System Events').processes.whose({backgroundOnly:false})()) {
  try {
    const pid=p.unixId(), name=p.name(), titles=p.windows.name();
    let file=''; try { file=p.applicationFile().posixPath(); } catch (e) {}
    titles.forEach((title,i)=>{ let min=false; try { min=p.windows[i].attributes.byName('AXMinimized').value(); } catch (e) {}
      if (title) out.push({pid,name,file,title,index:i,min}); });
  } catch (e) {}
}
JSON.stringify(out)"#;
const DENIED: &str = "Allow HoverDock in System Settings, Privacy & Security, under Accessibility and Automation. Then refresh.";

fn jxa(script: &str) -> Result<String, String> {
    match run("osascript", &["-l", "JavaScript", "-e", script], 15) {
        Some((0, out, _)) => Ok(out.trim().to_string()),
        _ => Err(DENIED.into()),
    }
}

fn window_id(pid: i64, title: &str, nth: usize) -> i64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (pid, title, nth).hash(&mut h);
    // JavaScript numbers hold 53 bits.
    (h.finish() >> 12) as i64
}

fn raw_windows() -> Result<Vec<Value>, String> {
    let mut list: Vec<Value> = serde_json::from_str(&jxa(WINDOWS)?).map_err(|e| e.to_string())?;
    list.retain(|w| w["pid"].as_i64() != Some(std::process::id() as i64));
    let mut seen: HashMap<(i64, String), usize> = HashMap::new();
    for w in list.iter_mut() {
        let key = (w["pid"].as_i64().unwrap_or(0), w["title"].as_str().unwrap_or("").to_string());
        let n = seen.entry(key.clone()).or_insert(0);
        w["id"] = json!(window_id(key.0, &key.1, *n));
        *n += 1;
    }
    Ok(list)
}

pub fn window_list() -> Result<Value, String> {
    if !accessible() {
        return Err(DENIED.into());
    }
    let all = raw_windows()?;
    let mut saved = POCKET.lock();
    saved.retain(|id| all.iter().any(|w| w["id"].as_i64() == Some(*id) && w["min"] == true));
    Ok(Value::Array(all.iter().map(|w| {
        let icon = w["file"].as_str().filter(|f| !f.is_empty()).and_then(crate::sys::app_icon);
        json!({ "id": w["id"], "pid": w["pid"], "name": w["name"], "icon": icon, "title": w["title"], "saved": w["id"].as_i64().is_some_and(|i| saved.contains(&i)) })
    }).collect()))
}

/// Minimises a listed window, or brings it back.
pub fn window(a: &Value) -> Result<Value, String> {
    let id = a["id"].as_i64().ok_or("Missing window")?;
    let w = raw_windows()?.into_iter().find(|w| w["id"].as_i64() == Some(id) && w["pid"] == a["pid"]).ok_or("Window closed")?;
    let save = a["save"] == true;
    let after = if save { "" } else { "p.frontmost=true; w.actions.byName('AXRaise').perform();" };
    jxa(&format!(
        "const p=Application('System Events').processes.whose({{unixId:{}}})()[0]; const w=p.windows[{}]; w.attributes.byName('AXMinimized').value={save}; {after} 'ok'",
        w["pid"], w["index"]
    ))?;
    let mut pocket = POCKET.lock();
    pocket.retain(|i| *i != id);
    if save {
        pocket.push(id);
    }
    Ok(Value::Null)
}

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> u8;
}

fn accessible() -> bool {
    unsafe { AXIsProcessTrusted() != 0 }
}

/// Control + arrow, the system shortcut for the space to the left or right.
pub fn desktop(right: bool) {
    osa(&format!("tell application \"System Events\" to key code {} using control down", if right { 124 } else { 123 }));
}

pub fn mute_mic(mute: bool) -> Result<Value, String> {
    let level: u32 = osa("input volume of (get volume settings)").and_then(|s| s.trim().parse().ok()).ok_or("This input device has no volume control.")?;
    if mute && level > 0 {
        MIC_LEVEL.store(level, Ordering::Relaxed);
    }
    let next = if mute { 0 } else if level > 0 { level } else { MIC_LEVEL.load(Ordering::Relaxed) };
    osa(&format!("set volume input volume {next}")).ok_or("Could not change the microphone.")?;
    Ok(json!(mute))
}

/// The system region picker. The picture goes to the clipboard.
pub fn screenshot() {
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(250));
        if let Ok(mut c) = std::process::Command::new("screencapture").args(["-i", "-c"]).spawn() {
            let _ = c.wait();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn battery() {
        let on = "Now drawing from 'AC Power'\n -InternalBattery-0 (id=1234)\t95%; charging; 0:20 remaining present: true\n";
        let off = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1234)\t8%; discharging; 1:02 remaining present: true\n";
        assert_eq!(parse_power(on), Some((95, true)));
        assert_eq!(parse_power(off), Some((8, false)));
        assert_eq!(parse_power("Now drawing from 'AC Power'\n"), None);
    }
    #[test]
    fn devices() {
        let v = json!({"SPBluetoothDataType":[{"device_connected":[{"Mouse":{"device_batteryLevelMain":"80%"}},{"Keys":{}}]}]});
        assert_eq!(parse_bluetooth(&v).unwrap(), vec!["Keys", "Mouse · 80%"]);
        assert!(parse_bluetooth(&json!({"SPBluetoothDataType":[{}]})).unwrap().is_empty());
    }
    #[test]
    fn ids_are_safe_in_javascript() {
        let a = window_id(10, "Inbox", 0);
        assert!(a > 0 && a < 1 << 53);
        assert_ne!(a, window_id(10, "Inbox", 1));
    }
    #[test]
    fn finder_icon() {
        let png = file_icon_png(Path::new("/System/Library/CoreServices/Finder.app")).unwrap();
        let img = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!(img.width(), 96);
        assert!(img.pixels().any(|p| p[3] > 200));
        assert!(file_icon_png(Path::new("/nope")).is_none());
    }
    #[test]
    fn volume_is_a_percentage() {
        // None on a Mac whose output has no volume control.
        if let Some((v, _)) = volume() {
            assert!((0.0..=100.0).contains(&v));
        }
    }
    #[test]
    fn clipboard_counter() {
        assert_eq!(clipboard_seq(), clipboard_seq());
    }
}
