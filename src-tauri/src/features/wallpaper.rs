use crate::core::Core;
use crate::store::{arg, arg_s, new_id, now_ms, Store};
use base64::Engine;
use once_cell::sync::OnceCell;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use tokio::sync::oneshot;

const GEN: i64 = 1;
const MAX_BYTES: u64 = 60 * 1024 * 1024;

static STORE: OnceCell<Arc<Store>> = OnceCell::new();
static LIST: Mutex<Option<Vec<Value>>> = Mutex::new(None);
static READY: Mutex<Vec<oneshot::Sender<()>>> = Mutex::new(Vec::new());
static PENDING: Mutex<Option<HashMap<u64, oneshot::Sender<String>>>> = Mutex::new(None);
static NEXT: AtomicU64 = AtomicU64::new(1);
static APPLYING: AtomicBool = AtomicBool::new(false);
static LAST_USE: Mutex<i64> = Mutex::new(0);
static THUMBS: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);

fn dirs_of(core: &Core) -> (PathBuf, PathBuf) {
    let d = core.data.join("wallpapers");
    let (b, m) = (d.join("builtin"), d.join("mine"));
    let _ = std::fs::create_dir_all(&b);
    let _ = std::fs::create_dir_all(&m);
    (b, m)
}

fn st() -> Value {
    STORE.get().map(|s| s.get()).unwrap_or(Value::Null)
}

async fn painter(core: &Arc<Core>) -> Option<Vec<Value>> {
    *LAST_USE.lock() = now_ms();
    if core.app.get_webview_window("wallgen").is_some() {
        if let Some(l) = LIST.lock().clone() {
            return Some(l);
        }
    }
    let (tx, rx) = oneshot::channel();
    READY.lock().push(tx);
    if core.app.get_webview_window("wallgen").is_none() {
        let app = core.app.clone();
        let _ = core.app.run_on_main_thread(move || {
            let _ = WebviewWindowBuilder::new(&app, "wallgen", WebviewUrl::App("renderer/wallgen.html".into())).visible(false).skip_taskbar(true).inner_size(400.0, 300.0).build();
        });
        let c = core.clone();
        tauri::async_runtime::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(20)).await;
                if now_ms() - *LAST_USE.lock() > 60_000 {
                    if let Some(w) = c.app.get_webview_window("wallgen") {
                        let _ = w.destroy();
                    }
                    *LIST.lock() = None;
                    break;
                }
            }
        });
    }
    let _ = tokio::time::timeout(std::time::Duration::from_secs(15), rx).await;
    LIST.lock().clone()
}

async fn paint(core: &Arc<Core>, id: &str, w: u32, h: u32, q: f64) -> Option<String> {
    painter(core).await?;
    let req = NEXT.fetch_add(1, Ordering::SeqCst);
    let (tx, rx) = oneshot::channel();
    PENDING.lock().get_or_insert_with(HashMap::new).insert(req, tx);
    let _ = core.app.emit_to("wallgen", "wallgen:paint", json!({ "req": req, "id": id, "w": w, "h": h, "q": q }));
    let url = tokio::time::timeout(std::time::Duration::from_secs(60), rx).await.ok()?.ok()?;
    *LAST_USE.lock() = now_ms();
    if url.is_empty() {
        None
    } else {
        Some(url)
    }
}

fn screen_size(core: &Core) -> (u32, u32) {
    if let Ok(Some(m)) = core.app.primary_monitor() {
        let s = m.size();
        return (s.width.min(7680), s.height.min(4320));
    }
    (1920, 1080)
}

fn thumb_from_file(file: &str) -> Option<String> {
    if let Some(v) = THUMBS.lock().get_or_insert_with(HashMap::new).get(file) {
        return v.clone();
    }
    let v = (|| {
        let img = image::open(file).ok()?;
        let h = (480.0 * img.height() as f64 / img.width().max(1) as f64).round() as u32;
        let t = img.resize_exact(480, h.max(1), image::imageops::FilterType::Triangle).to_rgb8();
        let mut out = Vec::new();
        t.write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Jpeg).ok()?;
        Some(format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(out)))
    })();
    THUMBS.lock().get_or_insert_with(HashMap::new).insert(file.to_string(), v.clone());
    v
}

async fn builtins(core: &Arc<Core>) -> Vec<Value> {
    let Some(list) = painter(core).await else { return vec![] };
    let mut out = Vec::new();
    for b in list {
        let id = b["id"].as_str().unwrap_or("").to_string();
        let mut thumb = st()["thumbs"][&id].as_str().map(String::from);
        if thumb.is_none() {
            thumb = paint(core, &id, 480, 270, 0.85).await;
            if let Some(t) = &thumb {
                STORE.get().unwrap().with(|v| {
                    if !v["thumbs"].is_object() {
                        v["thumbs"] = json!({});
                    }
                    v["thumbs"][&id] = json!(t);
                });
                STORE.get().unwrap().save_soon();
            }
        }
        out.push(json!({ "id": format!("b:{id}"), "name": b["name"], "thumb": thumb, "builtin": true }));
    }
    out
}

fn mine() -> Vec<Value> {
    STORE.get().unwrap().with(|v| {
        if let Some(l) = v["mine"].as_array_mut() {
            l.retain(|m| Path::new(m["file"].as_str().unwrap_or("")).exists());
        }
    });
    st()["mine"].as_array().cloned().unwrap_or_default().iter().map(|m| json!({ "id": m["id"], "name": m["name"], "thumb": thumb_from_file(m["file"].as_str().unwrap_or("")), "mine": true })).collect()
}

pub async fn list(core: &Arc<Core>) -> Value {
    let b = builtins(core).await;
    let m = tokio::task::spawn_blocking(mine).await.unwrap_or_default();
    let all: Vec<&Value> = b.iter().chain(m.iter()).collect();
    let recent: Vec<Value> = st()["recent"].as_array().cloned().unwrap_or_default().iter().filter_map(|id| all.iter().find(|x| x["id"] == *id).map(|x| (*x).clone())).collect();
    json!({ "builtin": b, "mine": m, "recent": recent, "current": st()["current"] })
}

async fn publish(core: &Arc<Core>) {
    STORE.get().unwrap().save_soon();
    let l = list(core).await;
    core.broadcast("wall", l);
}

async fn file_for(core: &Arc<Core>, id: &str) -> Option<String> {
    if let Some(key) = id.strip_prefix("b:") {
        let (w, h) = screen_size(core);
        let (bdir, _) = dirs_of(core);
        let file = bdir.join(format!("{key}-{w}x{h}-v{GEN}.jpg"));
        if !file.exists() {
            let list = painter(core).await?;
            if !list.iter().any(|b| b["id"].as_str() == Some(key)) {
                return None;
            }
            let url = paint(core, key, w, h, 0.93).await?;
            let b = base64::engine::general_purpose::STANDARD.decode(url.split(',').nth(1)?).ok()?;
            std::fs::write(&file, b).ok()?;
        }
        return Some(file.to_string_lossy().to_string());
    }
    st()["mine"].as_array()?.iter().find(|m| m["id"].as_str() == Some(id)).and_then(|m| m["file"].as_str().map(String::from)).filter(|f| Path::new(f).exists())
}

pub async fn apply(core: &Arc<Core>, id: &str, quiet: bool) -> bool {
    if APPLYING.swap(true, Ordering::SeqCst) {
        return false;
    }
    let mut ok = false;
    if let Some(file) = file_for(core, id).await {
        ok = tokio::task::spawn_blocking(move || crate::sys::set_wallpaper(&file, "fill")).await.unwrap_or(false);
        if ok {
            let id = id.to_string();
            STORE.get().unwrap().with(|v| {
                v["current"] = json!(id);
                let mut r: Vec<Value> = v["recent"].as_array().cloned().unwrap_or_default();
                r.retain(|x| x.as_str() != Some(&id));
                r.insert(0, json!(id));
                r.truncate(12);
                v["recent"] = Value::Array(r);
            });
            publish(core).await;
            core.broadcast("theme:desktop", Value::Null);
        }
        if !quiet {
            core.notify(json!({ "title": "Wallpaper", "text": if ok { "Wallpaper changed" } else { "The system did not accept the picture" }, "kind": if ok { "done" } else { "error" }, "quiet": true }));
        }
    }
    APPLYING.store(false, Ordering::SeqCst);
    ok
}

async fn add(core: &Arc<Core>, paths: Vec<String>) -> Value {
    let (_, mdir) = dirs_of(core);
    let mut n = 0;
    let mut last = Value::Null;
    for p in paths {
        let p = if p.starts_with("\\\\?\\") && p.len() < 264 { p[4..].to_string() } else { p };
        let path = Path::new(&p);
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if !path.is_absolute() || !["jpg", "jpeg", "png", "bmp", "webp", "gif"].contains(&ext.as_str()) || !path.exists() {
            continue;
        }
        if std::fs::metadata(path).map(|m| m.len() > MAX_BYTES).unwrap_or(true) {
            continue;
        }
        let raw = new_id();
        let file = mdir.join(format!("{raw}.{ext}"));
        if std::fs::copy(path, &file).is_err() {
            continue;
        }
        let name: String = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default().chars().take(60).collect();
        let id = format!("m:{raw}");
        STORE.get().unwrap().with(|v| {
            if !v["mine"].is_array() {
                v["mine"] = json!([]);
            }
            v["mine"].as_array_mut().unwrap().insert(0, json!({ "id": id, "name": name, "file": file.to_string_lossy(), "added": now_ms() }));
        });
        last = json!(id);
        n += 1;
    }
    if n > 0 {
        publish(core).await;
        core.notify(json!({ "title": "Wallpapers", "text": if n == 1 { "Added to My pictures".to_string() } else { format!("{n} pictures added") }, "kind": "done", "quiet": true }));
    }
    json!({ "added": n, "last": last })
}

pub async fn step(core: &Arc<Core>, dir: i64) -> bool {
    let l = list(core).await;
    let all: Vec<Value> = l["builtin"].as_array().into_iter().flatten().chain(l["mine"].as_array().into_iter().flatten()).cloned().collect();
    if all.is_empty() {
        return false;
    }
    let cur = st()["current"].clone();
    let i = all.iter().position(|x| x["id"] == cur).map(|i| i as i64).unwrap_or(-1);
    let n = all.len() as i64;
    let next = if dir == 0 { rand::random::<u64>() as i64 % n } else { ((i + dir) % n + n) % n };
    let id = all[next as usize]["id"].as_str().unwrap_or("").to_string();
    apply(core, &id, false).await
}

pub fn start(core: &Arc<Core>) {
    let s = Store::open(core.data.join("wallpapers.json"), json!({ "mine": [], "recent": [], "current": null, "thumbs": {} }));
    s.with(|v| {
        for k in ["mine", "recent"] {
            if !v[k].is_array() {
                v[k] = json!([]);
            }
        }
        if v["gen"].as_i64() != Some(GEN) || !v["thumbs"].is_object() {
            v["gen"] = json!(GEN);
            v["thumbs"] = json!({});
        }
    });
    let _ = STORE.set(s);
}

pub fn stop(_core: &Core) {
    if let Some(s) = STORE.get() {
        s.flush();
    }
}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    let out = match ch {
        "wallgen:ready" => {
            *LIST.lock() = arg(args, 0).as_array().cloned();
            for tx in READY.lock().drain(..) {
                let _ = tx.send(());
            }
            Value::Null
        }
        "wallgen:done" => {
            let req = arg(args, 0).as_u64().unwrap_or(0);
            if let Some(tx) = PENDING.lock().get_or_insert_with(HashMap::new).remove(&req) {
                let _ = tx.send(arg_s(args, 1));
            }
            Value::Null
        }
        "wall:list" => list(core).await,
        "wall:apply" => json!(apply(core, &arg_s(args, 0), false).await),
        "wall:add" => {
            let paths = arg(args, 0).as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            add(core, paths).await
        }
        "wall:pick" => {
            use tauri_plugin_dialog::DialogExt;
            let picked = core.app.dialog().file().set_title("Add pictures").add_filter("Pictures", &["jpg", "jpeg", "png", "webp", "bmp", "gif"]).blocking_pick_files().unwrap_or_default();
            let paths: Vec<String> = picked.into_iter().filter_map(|f| f.into_path().ok()).map(|p| p.to_string_lossy().to_string()).collect();
            if paths.is_empty() {
                json!({ "added": 0 })
            } else {
                add(core, paths).await
            }
        }
        "wall:remove" => {
            let id = arg_s(args, 0);
            let found = st()["mine"].as_array().and_then(|l| l.iter().find(|m| m["id"].as_str() == Some(&id)).cloned());
            if let Some(m) = found {
                let _ = std::fs::remove_file(m["file"].as_str().unwrap_or(""));
                STORE.get().unwrap().with(|v| {
                    if let Some(l) = v["mine"].as_array_mut() {
                        l.retain(|x| x["id"].as_str() != Some(&id));
                    }
                    if let Some(l) = v["recent"].as_array_mut() {
                        l.retain(|x| x.as_str() != Some(&id));
                    }
                });
                publish(core).await;
            }
            Value::Null
        }
        "wall:step" => json!(step(core, arg(args, 0).as_i64().filter(|d| *d != 0).unwrap_or(1)).await),
        _ => return None,
    };
    Some(Ok(out))
}
