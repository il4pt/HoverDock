use crate::core::Core;
use crate::store::{arg_s, new_id, now_ms, Store};
use base64::Engine;
use once_cell::sync::OnceCell;
use parking_lot::Mutex;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const MAX_ITEMS: usize = 80;
const MAX_IMAGES: usize = 20;
const TRACKING: [&str; 28] = [
    "fbclid", "gclid", "gclsrc", "dclid", "msclkid", "mc_eid", "mc_cid", "igshid", "igsh", "yclid", "twclid", "ttclid", "_hsenc", "_hsmi", "ref_src", "ref_url", "s_cid",
    "mkt_tok", "vero_id", "oly_enc_id", "oly_anon_id", "wickedid", "rb_clickid", "utm_source", "utm_medium", "utm_campaign", "utm_term", "utm_content",
];

static STORE: OnceCell<Arc<Store>> = OnceCell::new();
static ITEMS: Mutex<Vec<Value>> = Mutex::new(Vec::new());
static LAST_SIG: Mutex<String> = Mutex::new(String::new());
static PAUSED: AtomicBool = AtomicBool::new(false);
static RUNNING: AtomicBool = AtomicBool::new(true);

fn sha(b: &[u8]) -> String {
    let h = Sha256::digest(b);
    h.iter().take(12).map(|x| format!("{x:02x}")).collect()
}

fn per_host(host: &str) -> &'static [&'static str] {
    match host {
        "open.spotify.com" => &["si"],
        "youtu.be" => &["si", "feature"],
        "youtube.com" | "www.youtube.com" => &["si", "feature", "pp"],
        "twitter.com" | "x.com" => &["s", "t"],
        "www.instagram.com" => &["igsh", "img_index"],
        "www.amazon.com" => &["ref", "tag", "psc"],
        "www.reddit.com" => &["share_id", "utm_source"],
        _ => &[],
    }
}

pub fn clean_url(text: &str) -> Option<String> {
    let t = text.trim();
    if !(t.starts_with("http://") || t.starts_with("https://")) || t.chars().any(char::is_whitespace) {
        return None;
    }
    let mut u = url::Url::parse(t).ok()?;
    let host = u.host_str().unwrap_or("").to_lowercase();
    let extra = per_host(&host);
    let pairs: Vec<(String, String)> = u.query_pairs().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    let keep: Vec<&(String, String)> = pairs.iter().filter(|(k, _)| {
        let l = k.to_lowercase();
        !(TRACKING.contains(&l.as_str()) || l.starts_with("utm_") || extra.contains(&k.as_str()))
    }).collect();
    if keep.len() == pairs.len() {
        return None;
    }
    if keep.is_empty() {
        u.set_query(None);
    } else {
        let mut q = u.query_pairs_mut();
        q.clear();
        for (k, v) in keep {
            q.append_pair(k, v);
        }
    }
    Some(u.to_string())
}

fn dir(core: &Core) -> std::path::PathBuf {
    core.data.join("clips")
}

fn list() -> Value {
    let items: Vec<Value> = ITEMS.lock().iter().map(|i| {
        let mut x = i.clone();
        if let Some(o) = x.as_object_mut() {
            o.remove("file");
        }
        x
    }).collect();
    json!({ "items": items, "paused": PAUSED.load(Ordering::SeqCst) })
}

fn save(core: &Core) {
    let persist = core.setting_b("clipboardPersist");
    let keep: Vec<Value> = ITEMS.lock().iter().filter(|i| persist || i["pinned"].as_bool() == Some(true)).cloned().collect();
    if let Some(s) = STORE.get() {
        s.set(json!({ "items": keep }));
    }
    core.broadcast("clips", list());
}

fn remove_file(it: &Value) {
    if let Some(f) = it["file"].as_str() {
        let _ = std::fs::remove_file(f);
    }
}

fn trim(items: &mut Vec<Value>) {
    let mut imgs = 0;
    let mut out = Vec::new();
    for it in items.drain(..) {
        if it["pinned"].as_bool() == Some(true) {
            out.push(it);
            continue;
        }
        if it["type"].as_str() == Some("image") {
            imgs += 1;
            if imgs > MAX_IMAGES {
                remove_file(&it);
                continue;
            }
        }
        if out.len() >= MAX_ITEMS {
            remove_file(&it);
            continue;
        }
        out.push(it);
    }
    *items = out;
}

fn image_sig(img: &arboard::ImageData) -> String {
    let step = (img.bytes.len() / 4096).max(1);
    let sample: Vec<u8> = img.bytes.iter().step_by(step).copied().collect();
    format!("i:{}x{}:{}", img.width, img.height, sha(&sample))
}

fn png_and_thumb(img: &arboard::ImageData) -> Option<(Vec<u8>, String)> {
    let buf = image::RgbaImage::from_raw(img.width as u32, img.height as u32, img.bytes.to_vec())?;
    let mut png = Vec::new();
    image::DynamicImage::ImageRgba8(buf.clone()).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).ok()?;
    let tw = (img.width as u32).min(260);
    let th = ((img.height as f64) * tw as f64 / img.width.max(1) as f64).round().max(1.0) as u32;
    let thumb = image::imageops::thumbnail(&buf, tw, th);
    let mut t = Vec::new();
    image::DynamicImage::ImageRgba8(thumb).write_to(&mut std::io::Cursor::new(&mut t), image::ImageFormat::Png).ok()?;
    Some((png, format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(t))))
}

#[cfg(windows)]
fn seq() -> u32 {
    unsafe { windows::Win32::System::DataExchange::GetClipboardSequenceNumber() }
}

#[cfg(target_os = "macos")]
fn seq() -> u32 {
    crate::sys::mac::clipboard_seq()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn seq() -> u32 {
    0
}

fn poll(core: &Core, cb: &mut arboard::Clipboard) {
    if PAUSED.load(Ordering::SeqCst) || !core.setting_b("clipboardHistory") {
        return;
    }
    #[cfg(target_os = "macos")]
    if crate::sys::mac::clipboard_private() {
        return;
    }
    let text = cb.get_text().unwrap_or_default();
    let add;
    if !text.trim().is_empty() {
        let sig = format!("t:{}", sha(text.as_bytes()));
        if *LAST_SIG.lock() == sig {
            return;
        }
        *LAST_SIG.lock() = sig;
        let mut value = text.clone();
        if core.setting_b("cleanLinks") {
            if let Some(c) = clean_url(&text) {
                value = c.clone();
                let _ = cb.set_text(c.clone());
                *LAST_SIG.lock() = format!("t:{}", sha(c.as_bytes()));
                core.notify(json!({ "title": "Clean Links", "text": "Removed tracking from the copied link", "kind": "done", "quiet": true }));
            }
        }
        let value: String = value.chars().take(20000).collect();
        let t = value.trim();
        let is_link = (t.starts_with("http://") || t.starts_with("https://")) && !t.chars().any(char::is_whitespace);
        add = json!({ "type": if is_link { "link" } else { "text" }, "text": value });
    } else if let Ok(img) = cb.get_image() {
        let sig = image_sig(&img);
        if *LAST_SIG.lock() == sig {
            return;
        }
        *LAST_SIG.lock() = sig;
        let Some((png, thumb)) = png_and_thumb(&img) else { return };
        let id = new_id();
        let _ = std::fs::create_dir_all(dir(core));
        let file = dir(core).join(format!("{id}.png"));
        if std::fs::write(&file, png).is_err() {
            return;
        }
        add = json!({ "id": id, "type": "image", "thumb": thumb, "file": file.to_string_lossy(), "w": img.width, "h": img.height });
    } else {
        return;
    }
    {
        let mut items = ITEMS.lock();
        if let Some(t) = add["text"].as_str() {
            if let Some(i) = items.iter().position(|x| x["text"].as_str() == Some(t)) {
                let mut old = items.remove(i);
                old["at"] = json!(now_ms());
                items.insert(0, old);
                drop(items);
                return save(core);
            }
        }
        let mut item = json!({ "id": add["id"].as_str().map(String::from).unwrap_or_else(new_id), "at": now_ms(), "pinned": false });
        crate::store::merge(&mut item, &add);
        items.insert(0, item);
        trim(&mut items);
    }
    save(core);
}

pub fn copy_text(text: &str) {
    if let Ok(mut cb) = arboard::Clipboard::new() {
        let _ = cb.set_text(text.to_string());
        *LAST_SIG.lock() = format!("t:{}", sha(text.as_bytes()));
    }
}

pub fn read_text() -> String {
    arboard::Clipboard::new().and_then(|mut c| c.get_text()).unwrap_or_default()
}

pub fn start(core: &Arc<Core>) {
    let store = Store::open(core.data.join("clipboard.json"), json!({ "items": [] }));
    let mut items: Vec<Value> = store.get()["items"].as_array().cloned().unwrap_or_default();
    if !core.setting_b("clipboardPersist") {
        items.retain(|i| i["pinned"].as_bool() == Some(true));
    }
    let keep: Vec<String> = items.iter().filter_map(|i| i["file"].as_str()).filter_map(|f| std::path::Path::new(f).file_name().map(|n| n.to_string_lossy().to_string())).collect();
    if let Ok(rd) = std::fs::read_dir(dir(core)) {
        for e in rd.flatten() {
            if !keep.contains(&e.file_name().to_string_lossy().to_string()) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    *ITEMS.lock() = items;
    let _ = STORE.set(store);
    let t = read_text();
    if !t.is_empty() {
        *LAST_SIG.lock() = format!("t:{}", sha(t.as_bytes()));
    }
    let c = core.clone();
    std::thread::spawn(move || {
        let mut cb = arboard::Clipboard::new().ok();
        let mut last_seq = seq();
        while RUNNING.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(700));
            let s = seq();
            if cfg!(any(windows, target_os = "macos")) && s == last_seq {
                continue;
            }
            last_seq = s;
            if cb.is_none() {
                cb = arboard::Clipboard::new().ok();
            }
            if let Some(cb) = cb.as_mut() {
                poll(&c, cb);
            }
        }
    });
}

pub fn stop(core: &Core) {
    RUNNING.store(false, Ordering::SeqCst);
    save(core);
    if let Some(s) = STORE.get() {
        s.flush();
    }
}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    let id = arg_s(args, 0);
    let out = match ch {
        "clips:list" => list(),
        "clips:copy" => {
            let it = ITEMS.lock().iter().find(|x| x["id"].as_str() == Some(&id)).cloned();
            let Some(it) = it else { return Some(Ok(json!(false))) };
            let Ok(mut cb) = arboard::Clipboard::new() else { return Some(Ok(json!(false))) };
            if it["type"].as_str() == Some("image") {
                let Ok(img) = image::open(it["file"].as_str().unwrap_or("")) else { return Some(Ok(json!(false))) };
                let rgba = img.to_rgba8();
                let data = arboard::ImageData { width: rgba.width() as usize, height: rgba.height() as usize, bytes: rgba.into_raw().into() };
                *LAST_SIG.lock() = image_sig(&data);
                let _ = cb.set_image(data);
            } else {
                let t = it["text"].as_str().unwrap_or("").to_string();
                *LAST_SIG.lock() = format!("t:{}", sha(t.as_bytes()));
                let _ = cb.set_text(t);
            }
            {
                let mut items = ITEMS.lock();
                items.retain(|x| x["id"].as_str() != Some(&id));
                let mut it = it;
                it["at"] = json!(now_ms());
                items.insert(0, it);
            }
            save(core);
            json!(true)
        }
        "clips:pin" => {
            for x in ITEMS.lock().iter_mut() {
                if x["id"].as_str() == Some(&id) {
                    x["pinned"] = json!(x["pinned"].as_bool() != Some(true));
                }
            }
            save(core);
            Value::Null
        }
        "clips:delete" => {
            ITEMS.lock().retain(|x| {
                if x["id"].as_str() == Some(&id) {
                    remove_file(x);
                    false
                } else {
                    true
                }
            });
            save(core);
            Value::Null
        }
        "clips:clear" => {
            ITEMS.lock().retain(|x| {
                let keep = x["pinned"].as_bool() == Some(true);
                if !keep {
                    remove_file(x);
                }
                keep
            });
            save(core);
            Value::Null
        }
        "clips:pause" => {
            let p = !PAUSED.load(Ordering::SeqCst);
            PAUSED.store(p, Ordering::SeqCst);
            core.broadcast("clips", list());
            json!(p)
        }
        _ => return None,
    };
    Some(Ok(out))
}
