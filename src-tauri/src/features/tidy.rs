use crate::core::Core;
use crate::store::{arg, now_ms};
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tokio::sync::oneshot;

const KINDS: [(&str, &[&str]); 7] = [
    ("Images", &["png", "jpg", "jpeg", "gif", "webp", "bmp", "svg", "heic", "ico", "tif", "tiff", "psd", "avif"]),
    ("Videos", &["mp4", "mov", "mkv", "avi", "webm", "wmv", "m4v", "flv"]),
    ("Music", &["mp3", "wav", "flac", "ogg", "m4a", "aac", "wma", "opus"]),
    ("Documents", &["pdf", "doc", "docx", "txt", "rtf", "odt", "xls", "xlsx", "csv", "ppt", "pptx", "md", "epub", "pages", "numbers", "key"]),
    ("Archives", &["zip", "rar", "7z", "tar", "gz", "bz2", "xz", "iso"]),
    ("Installers", &["exe", "msi", "msix", "appx", "dmg", "pkg", "deb", "rpm", "appimage"]),
    ("Code", &["js", "ts", "py", "json", "html", "css", "lua", "luau", "cs", "cpp", "c", "h", "java", "go", "rs", "sh", "ps1", "bat", "rbxm", "rbxl", "rbxmx", "sql", "xml", "yml", "yaml"]),
];
const KEEP: [&str; 11] = ["lnk", "url", "appref-ms", "website", "desktop", "crdownload", "part", "partial", "tmp", "download", "ini"];

#[derive(Clone)]
struct Item {
    name: String,
    full: PathBuf,
    kind: String,
    x: Option<f64>,
    y: Option<f64>,
    done: bool,
    ok: bool,
    to: Option<PathBuf>,
}

static BUSY: AtomicBool = AtomicBool::new(false);
static PLAN: Mutex<Vec<Item>> = Mutex::new(Vec::new());
static FINISH: Mutex<Option<oneshot::Sender<&'static str>>> = Mutex::new(None);

fn desktop() -> PathBuf {
    if cfg!(debug_assertions) {
        if let Ok(d) = std::env::var("HD_DESKTOP") {
            return PathBuf::from(d);
        }
    }
    dirs::desktop_dir().unwrap_or_default()
}

fn kind_of(ext: &str) -> &'static str {
    KINDS.iter().find(|(_, e)| e.contains(&ext)).map(|k| k.0).unwrap_or("Other")
}

fn candidates() -> Vec<Item> {
    let Ok(rd) = std::fs::read_dir(desktop()) else { return vec![] };
    let mut out = Vec::new();
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else { continue };
        if !ft.is_file() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        let ext = Path::new(&name).extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
        if name.starts_with('.') || name.starts_with("~$") || KEEP.contains(&ext.as_str()) {
            continue;
        }
        let fresh = e.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.elapsed().ok()).map(|d| d.as_secs() < 30).unwrap_or(true);
        if fresh {
            continue;
        }
        out.push(Item { name, full: e.path(), kind: kind_of(&ext).to_string(), x: None, y: None, done: false, ok: false, to: None });
    }
    out
}

fn free_name(folder: &Path, name: &str) -> PathBuf {
    let p = Path::new(name);
    let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let ext = p.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let mut target = folder.join(name);
    let mut n = 2;
    while target.exists() {
        target = folder.join(format!("{stem} ({n}){ext}"));
        n += 1;
    }
    target
}

fn move_one(it: &mut Item) -> bool {
    if it.done {
        return it.ok;
    }
    it.done = true;
    let folder = desktop().join(&it.kind);
    if std::fs::create_dir_all(&folder).is_ok() {
        let to = free_name(&folder, &it.name);
        if std::fs::rename(&it.full, &to).is_ok() {
            it.to = Some(to);
            it.ok = true;
        }
    }
    it.ok
}

fn positions(core: &Core, items: &mut [Item]) {
    if cfg!(debug_assertions) && std::env::var("HD_DESKTOP").is_ok() {
        for (i, it) in items.iter_mut().enumerate() {
            if i % 4 != 0 {
                it.x = Some(60.0 + (i / 8) as f64 * 76.0);
                it.y = Some(50.0 + (i % 8) as f64 * 84.0);
            }
        }
        return;
    }
    let Some(data) = super::shell::desktop_icons(core) else { return };
    let Some(list) = data["items"].as_array() else { return };
    let (b, s) = crate::wins::primary(&core.app);
    let spacing = data["spacing"][0].as_f64().unwrap_or(76.0 * s);
    let (ox, oy) = (data["origin"][0].as_f64().unwrap_or(0.0), data["origin"][1].as_f64().unwrap_or(0.0));
    for it in items.iter_mut() {
        let key = it.full.to_string_lossy().to_lowercase();
        let Some(p) = list.iter().find(|i| i["p"].as_str().map(|x| x.to_lowercase() == key).unwrap_or(false)) else { continue };
        let px = ox + p["x"].as_f64().unwrap_or(0.0) + spacing / 2.0;
        let py = oy + p["y"].as_f64().unwrap_or(0.0) + 4.0 * s + 24.0 * s;
        if px < 0.0 || py < 0.0 || px > b.w * s || py > b.h * s {
            continue;
        }
        it.x = Some((px / s).round());
        it.y = Some((py / s).round());
    }
}

fn close_overlay(core: &Core) {
    if let Some(w) = core.app.get_webview_window("tidy") {
        let _ = w.destroy();
    }
}

pub async fn run(core: &Arc<Core>) -> Value {
    if BUSY.swap(true, Ordering::SeqCst) {
        return json!({ "busy": true });
    }
    let mut items = tokio::task::spawn_blocking(candidates).await.unwrap_or_default();
    if items.is_empty() {
        BUSY.store(false, Ordering::SeqCst);
        core.notify(json!({ "title": "Your desktop is already tidy", "text": "Only shortcuts and folders are left on it.", "kind": "ok" }));
        return json!({ "moved": 0 });
    }
    core.broadcast("tidy", json!({ "running": true }));
    let c = core.clone();
    items = tokio::task::spawn_blocking(move || {
        positions(&c, &mut items);
        items
    }).await.unwrap_or_default();
    let icons: Vec<String> = items.iter().map(|it| crate::sys::file_icon(&it.full).unwrap_or_default()).collect();
    *PLAN.lock() = items.clone();
    let (tx, rx) = oneshot::channel();
    *FINISH.lock() = Some(tx);
    let (b, _) = crate::wins::primary(&core.app);
    let floor = core.app.primary_monitor().ok().flatten().map(|m| {
        let s = m.scale_factor();
        (m.work_area().position.y as f64 + m.work_area().size.height as f64) / s - b.y
    }).unwrap_or(b.h - 48.0);
    let plan: Vec<Value> = items.iter().enumerate().map(|(i, it)| json!({ "i": i, "name": it.name, "kind": it.kind, "icon": icons[i], "x": it.x, "y": it.y })).collect();
    let payload = json!({ "floor": floor, "items": plan });
    let app = core.app.clone();
    let _ = core.app.run_on_main_thread(move || {
        if let Ok(w) = WebviewWindowBuilder::new(&app, "tidy", WebviewUrl::App("renderer/tidy.html".into()))
            .transparent(true)
            .decorations(false)
            .resizable(false)
            .skip_taskbar(true)
            .always_on_top(true)
            .shadow(false)
            .focused(false)
            .focusable(false)
            .visible(false)
            .position(b.x, b.y)
            .inner_size(b.w, b.h)
            .build()
        {
            let _ = w.set_ignore_cursor_events(true);
            let app2 = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(900));
                if let Some(w) = app2.get_webview_window("tidy") {
                    crate::wins::show_inactive(&w);
                    let _ = app2.emit_to("tidy", "tidy:plan", payload);
                }
            });
        }
    });
    let reason = tokio::time::timeout(std::time::Duration::from_secs(60), rx).await.ok().and_then(|r| r.ok()).unwrap_or("timeout");
    let mut plan = std::mem::take(&mut *PLAN.lock());
    for it in plan.iter_mut() {
        move_one(it);
    }
    close_overlay(core);
    let moved: Vec<&Item> = plan.iter().filter(|i| i.ok).collect();
    let mut kinds: Vec<String> = moved.iter().map(|i| i.kind.clone()).collect();
    kinds.dedup();
    kinds.sort();
    kinds.dedup();
    let log = json!({ "at": now_ms(), "moves": moved.iter().map(|i| json!({ "from": i.full.to_string_lossy(), "to": i.to.as_ref().map(|t| t.to_string_lossy().to_string()) })).collect::<Vec<_>>() });
    let _ = crate::store::write_json(&core.data.join("tidy-log.json"), &log);
    BUSY.store(false, Ordering::SeqCst);
    core.broadcast("tidy", json!({ "running": false, "moved": moved.len() }));
    if !moved.is_empty() {
        let n = moved.len();
        core.notify(json!({ "title": format!("Tidied {n} file{}", if n == 1 { "" } else { "s" }), "text": format!("Sorted into {} on your desktop.", kinds.join(", ")), "kind": "ok", "sound": "chime", "sticky": true,
            "actions": [{ "label": "Undo", "type": "tidy-undo" }, { "label": "Open desktop", "type": "tidy-open" }] }));
    } else {
        core.notify(json!({ "title": "Couldn't move the files", "text": "They may be open in another app.", "kind": "error" }));
    }
    json!({ "moved": moved.len(), "failed": plan.len() - moved.len(), "kinds": kinds, "reason": reason })
}

pub fn undo(core: &Arc<Core>) -> usize {
    let p = core.data.join("tidy-log.json");
    let Some(log) = crate::store::read_json(&p) else { return 0 };
    let mut n = 0;
    let mut folders: Vec<PathBuf> = Vec::new();
    for m in log["moves"].as_array().cloned().unwrap_or_default() {
        let (Some(from), Some(to)) = (m["from"].as_str(), m["to"].as_str()) else { continue };
        let (from, to) = (Path::new(from), Path::new(to));
        if !to.exists() || from.exists() {
            continue;
        }
        if std::fs::rename(to, from).is_ok() {
            if let Some(d) = to.parent() {
                folders.push(d.to_path_buf());
            }
            n += 1;
        }
    }
    for f in folders {
        let _ = std::fs::remove_dir(f);
    }
    let _ = std::fs::remove_file(&p);
    core.notify(json!({ "title": if n > 0 { format!("Put {n} file{} back", if n == 1 { "" } else { "s" }) } else { "Nothing to undo".into() }, "kind": "ok", "quiet": n == 0 }));
    n
}

pub fn open_desktop() {
    let _ = open::that_detached(desktop());
}

pub fn start(_core: &Arc<Core>) {}

pub fn stop(core: &Core) {
    close_overlay(core);
}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    let out = match ch {
        "tidy:pick" => {
            let i = arg(args, 0).as_u64().unwrap_or(u64::MAX) as usize;
            let mut plan = PLAN.lock();
            json!(plan.get_mut(i).map(move_one).unwrap_or(false))
        }
        "tidy:done" => {
            if let Some(tx) = FINISH.lock().take() {
                let _ = tx.send("done");
            }
            Value::Null
        }
        "tidy:run" => run(core).await,
        "tidy:undo" => json!(tokio::task::spawn_blocking({
            let c = core.clone();
            move || undo(&c)
        }).await.unwrap_or(0)),
        _ => return None,
    };
    Some(Ok(out))
}
