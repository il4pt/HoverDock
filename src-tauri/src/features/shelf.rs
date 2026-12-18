use crate::core::Core;
use crate::store::{arg, arg_s, new_id, now_ms, Store};
use base64::Engine;
use once_cell::sync::OnceCell;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const SHARE_TTL: i64 = 15 * 60 * 1000;

static STORE: OnceCell<Arc<Store>> = OnceCell::new();
static SHARES: Mutex<Option<(u16, HashMap<String, (PathBuf, String, i64)>)>> = Mutex::new(None);

fn items() -> Vec<Value> {
    STORE.get().map(|s| s.get()["items"].as_array().cloned().unwrap_or_default()).unwrap_or_default()
}

fn set_items(v: Vec<Value>) {
    if let Some(s) = STORE.get() {
        s.set(json!({ "items": v }));
    }
}

fn list() -> Value {
    Value::Array(items().into_iter().map(|mut it| {
        let p = PathBuf::from(it["path"].as_str().unwrap_or(""));
        let meta = std::fs::metadata(&p).ok();
        it["exists"] = json!(meta.is_some());
        it["isDir"] = json!(meta.as_ref().map(|m| m.is_dir()).unwrap_or(false));
        it["size"] = meta.as_ref().filter(|m| !m.is_dir()).map(|m| json!(m.len())).unwrap_or(Value::Null);
        it["icon"] = if meta.is_some() { crate::sys::file_icon(&p).map(Value::String).unwrap_or(Value::Null) } else { Value::Null };
        it
    }).collect())
}

fn publish(core: &Core) {
    let c = core.app.clone();
    std::thread::spawn(move || {
        use tauri::Emitter;
        let _ = c.emit("shelf", list());
    });
}

pub fn add(core: &Arc<Core>, paths: Vec<String>) -> usize {
    let mut cur = items();
    let mut added = 0;
    for p in paths {
        let p = if p.starts_with("\\\\?\\") && p.len() < 264 { p[4..].to_string() } else { p };
        let path = Path::new(&p);
        if !path.is_absolute() || !path.exists() || cur.iter().any(|x| x["path"].as_str().map(|s| s.eq_ignore_ascii_case(&p)).unwrap_or(false)) {
            continue;
        }
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| p.clone());
        cur.insert(0, json!({ "id": new_id(), "path": p, "name": name, "added": now_ms() }));
        added += 1;
    }
    if added > 0 {
        set_items(cur);
        publish(core);
        core.notify(json!({ "title": "Shelf", "text": if added == 1 { "Added 1 item to the shelf".to_string() } else { format!("Added {added} items to the shelf") }, "kind": "done", "quiet": true }));
    }
    added
}

fn lan_address() -> Option<String> {
    let nets = sysinfo::Networks::new_with_refreshed_list().ok()?;
    let mut best: Option<(i32, String)> = None;
    for (name, data) in nets.iter() {
        let n = name.to_string_lossy().to_lowercase();
        if ["vethernet", "virtualbox", "vmware", "wsl", "hyper-v", "loopback", "tailscale", "zerotier", "docker", "veth", "br-"].iter().any(|x| n.contains(x)) {
            continue;
        }
        for ip in data.ip_networks() {
            let std::net::IpAddr::V4(v4) = ip.addr else { continue };
            if v4.is_loopback() || v4.is_link_local() {
                continue;
            }
            let o = v4.octets();
            let score = if o[0] == 192 && o[1] == 168 { 3 } else if o[0] == 10 { 2 } else if o[0] == 172 && (16..32).contains(&o[1]) { 1 } else { 0 };
            if best.as_ref().map(|b| score > b.0).unwrap_or(true) {
                best = Some((score, v4.to_string()));
            }
        }
    }
    best.map(|b| b.1)
}

fn ensure_server(core: &Arc<Core>) -> Result<u16, String> {
    if let Some((port, _)) = SHARES.lock().as_ref() {
        return Ok(*port);
    }
    let l = TcpListener::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    let port = l.local_addr().map_err(|e| e.to_string())?.port();
    *SHARES.lock() = Some((port, HashMap::new()));
    let c = core.clone();
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            if SHARES.lock().is_none() {
                break;
            }
            let c = c.clone();
            std::thread::spawn(move || serve(&c, s));
        }
    });
    Ok(port)
}

fn serve(core: &Core, mut s: std::net::TcpStream) {
    let mut buf = [0u8; 2048];
    let n = s.read(&mut buf).unwrap_or(0);
    let req = String::from_utf8_lossy(&buf[..n]).to_string();
    let path = req.split_whitespace().nth(1).unwrap_or("").to_string();
    let token = path.strip_prefix("/s/").map(|r| r.split('/').next().unwrap_or("").to_string()).unwrap_or_default();
    let share = SHARES.lock().as_ref().and_then(|(_, m)| m.get(&token).cloned());
    match share {
        Some((p, name, exp)) if exp > now_ms() && p.is_file() => {
            let Ok(mut f) = std::fs::File::open(&p) else { return };
            let len = f.metadata().map(|m| m.len()).unwrap_or(0);
            let enc = url::form_urlencoded::byte_serialize(name.as_bytes()).collect::<String>().replace('+', "%20");
            let head = format!("HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: {len}\r\nContent-Disposition: attachment; filename*=UTF-8''{enc}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n");
            if s.write_all(head.as_bytes()).is_ok() && std::io::copy(&mut f, &mut s).is_ok() {
                core.notify(json!({ "title": "Shelf", "text": format!("Sent “{name}” to your phone"), "kind": "done" }));
            }
        }
        _ => {
            let body = "This HoverDock link has expired.";
            let _ = s.write_all(format!("HTTP/1.1 404 Not Found\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes());
        }
    }
}

pub fn qr_data_url(text: &str) -> Option<String> {
    let code = qrcode::QrCode::new(text.as_bytes()).ok()?;
    let svg = code.render::<qrcode::render::svg::Color>().min_dimensions(360, 360).quiet_zone(true).dark_color(qrcode::render::svg::Color("#0b0b10")).light_color(qrcode::render::svg::Color("#ffffff")).build();
    Some(format!("data:image/svg+xml;base64,{}", base64::engine::general_purpose::STANDARD.encode(svg)))
}

pub fn share_qr(core: &Arc<Core>, file: &Path, name: &str) -> Value {
    if !file.is_file() {
        return json!({ "error": "Only files can be shared" });
    }
    let Some(ip) = lan_address() else { return json!({ "error": "No local network connection found" }) };
    let port = match ensure_server(core) {
        Ok(p) => p,
        Err(e) => return json!({ "error": format!("Could not start sharing: {e}") }),
    };
    let token: String = (0..32).map(|_| format!("{:x}", rand::random::<u8>() % 16)).collect();
    if let Some((_, m)) = SHARES.lock().as_mut() {
        m.insert(token.clone(), (file.to_path_buf(), name.to_string(), now_ms() + SHARE_TTL));
    }
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(SHARE_TTL as u64));
        let mut g = SHARES.lock();
        let expired = g.as_ref().map(|(_, m)| m.values().all(|v| v.2 <= now_ms())).unwrap_or(false);
        if expired {
            *g = None;
            drop(g);
            let _ = std::net::TcpStream::connect(("127.0.0.1", 0));
        }
    });
    let enc = url::form_urlencoded::byte_serialize(name.as_bytes()).collect::<String>().replace('+', "%20");
    let url = format!("http://{ip}:{port}/s/{token}/{enc}");
    json!({ "url": url, "qr": qr_data_url(&url), "name": name, "minutes": SHARE_TTL / 60000 })
}

pub fn start_drag(core: &Arc<Core>, label: &str, files: Vec<PathBuf>) {
    if files.is_empty() {
        return;
    }
    let app = core.app.clone();
    let label = label.to_string();
    let icon = crate::sys::file_icon_png(&files[0]).unwrap_or_else(|| include_bytes!("../../../src/assets/tray.png").to_vec());
    let _ = core.app.run_on_main_thread(move || {
        use tauri::Manager;
        if let Some(w) = app.get_webview_window(&label) {
            #[cfg(target_os = "linux")]
            let Ok(w) = w.gtk_window() else { return };
            let _ = drag::start_drag(&w, drag::DragItem::Files(files), drag::Image::Raw(icon), |_, _| {}, drag::Options::default());
        }
    });
}

pub fn start(core: &Arc<Core>) {
    let _ = STORE.set(Store::open(core.data.join("shelf.json"), json!({ "items": [] })));
}

pub fn stop(_core: &Core) {
    if let Some(s) = STORE.get() {
        s.flush();
    }
    *SHARES.lock() = None;
}

pub fn find(id: &str) -> Option<Value> {
    items().into_iter().find(|x| x["id"].as_str() == Some(id))
}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], label: &str) -> Option<Result<Value, String>> {
    let id = arg_s(args, 0);
    let out = match ch {
        "shelf:list" => tokio::task::spawn_blocking(list).await.unwrap_or(json!([])),
        "shelf:add" => {
            let paths: Vec<String> = arg(args, 0).as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            json!(add(core, paths))
        }
        "shelf:pick" => {
            use tauri_plugin_dialog::DialogExt;
            let picked = core.app.dialog().file().set_title("Add to the shelf").blocking_pick_files().unwrap_or_default();
            let paths: Vec<String> = picked.into_iter().filter_map(|f| f.into_path().ok()).map(|p| p.to_string_lossy().to_string()).collect();
            json!(add(core, paths))
        }
        "shelf:remove" => {
            let mut v = items();
            v.retain(|x| x["id"].as_str() != Some(&id));
            set_items(v);
            publish(core);
            Value::Null
        }
        "shelf:clear" => {
            set_items(vec![]);
            publish(core);
            Value::Null
        }
        "shelf:open" => {
            if let Some(it) = find(&id) {
                let _ = open::that_detached(it["path"].as_str().unwrap_or(""));
            }
            Value::Null
        }
        "shelf:reveal" => {
            if let Some(it) = find(&id) {
                crate::platform::reveal(Path::new(it["path"].as_str().unwrap_or("")));
            }
            Value::Null
        }
        "shelf:drag" => {
            let ids: Vec<String> = arg(args, 0).as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            let files: Vec<PathBuf> = items().iter().filter(|x| ids.iter().any(|i| x["id"].as_str() == Some(i))).map(|x| PathBuf::from(x["path"].as_str().unwrap_or(""))).filter(|p| p.exists()).collect();
            start_drag(core, label, files);
            Value::Null
        }
        "shelf:qr" => match find(&id) {
            Some(it) => share_qr(core, Path::new(it["path"].as_str().unwrap_or("")), it["name"].as_str().unwrap_or("file")),
            None => json!({ "error": "Only files can be shared" }),
        },
        _ => return None,
    };
    Some(Ok(out))
}
