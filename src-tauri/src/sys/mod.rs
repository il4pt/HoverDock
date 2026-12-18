#[cfg(windows)]
pub mod win;
#[cfg(windows)]
pub use win::*;
#[cfg(target_os = "macos")]
pub mod mac;
#[cfg(not(windows))]
mod unix;
#[cfg(not(windows))]
pub use unix::*;

use crate::core::Core;
use crate::store::{arg, arg_s, now_ms};
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tauri::Manager;

const PROTECTED: [&str; 20] = [
    "system", "idle", "registry", "memory compression", "smss", "csrss", "wininit", "winlogon", "services", "lsass", "lsaiso", "svchost", "dwm", "fontdrvhost", "sihost", "ctfmon", "spoolsv", "audiodg",
    "secure system", "kernel_task",
];

pub static MEDIA: Mutex<Value> = Mutex::new(Value::Null);
pub static ART: Mutex<Value> = Mutex::new(Value::Null);
pub static VOLUME: Mutex<Value> = Mutex::new(Value::Null);
static PROC_WATCHERS: Mutex<Option<HashSet<String>>> = Mutex::new(None);
static RUNNING: AtomicBool = AtomicBool::new(true);
static ICONS: Mutex<Option<HashMap<String, Option<String>>>> = Mutex::new(None);

pub fn publish_media(core: &Core, mut m: Value, art: Option<String>) {
    let key = m["key"].as_str().unwrap_or("").to_string();
    if let Some(a) = art {
        let v = json!({ "key": key, "art": a });
        *ART.lock() = v.clone();
        core.broadcast("media:art", v);
    } else if m["has"].as_bool() == Some(true) && ART.lock()["key"].as_str().map(|k| k != key).unwrap_or(true) {
        let v = json!({ "key": key, "art": null });
        *ART.lock() = v.clone();
        core.broadcast("media:art", v);
    }
    m["received"] = json!(now_ms());
    *MEDIA.lock() = m.clone();
    core.broadcast("media", m);
}

pub fn publish_volume(core: &Core, v: f64, muted: bool, init: bool) {
    let vol = json!({ "v": v.round(), "muted": muted });
    let changed = *VOLUME.lock() != vol;
    if !changed {
        return;
    }
    *VOLUME.lock() = vol.clone();
    if !init && core.setting("volumeHud").as_bool() != Some(false) {
        let mut h = vol.clone();
        h["kind"] = json!("volume");
        core.broadcast("hud", h);
    }
    core.broadcast("volume", vol);
}

fn watching(core: &Core) -> bool {
    if core.win.lock().panel_open {
        return true;
    }
    core.app.get_webview_window("menu").map(|w| w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false)).unwrap_or(false)
}

fn stats_loop(core: Arc<Core>) {
    let mut sys = sysinfo::System::new().ok();
    let mut nets = sysinfo::Networks::new_with_refreshed_list().ok();
    let mut disks = sysinfo::Disks::new_with_refreshed_list().ok();
    let mut last_net: Option<(u64, u64, i64)> = None;
    let mut last_disk = 0i64;
    let mut disk_v = Value::Null;
    let mut rates = (0.0, 0.0);
    let cpu_name = sys.as_mut().map(|s| {
        s.refresh_cpu_all();
        s.cpus().first().map(|c| c.brand().trim().to_string()).unwrap_or_default()
    }).unwrap_or_default();
    let cores = sys.as_ref().map(|s| s.cpus().len()).unwrap_or(1);
    let mut gpu = Gpu::new();
    while RUNNING.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_secs(1));
        if !watching(&core) {
            continue;
        }
        let Some(s) = sys.as_mut() else { continue };
        s.refresh_cpu_usage();
        s.refresh_memory();
        if let Some(n) = nets.as_mut() {
            n.refresh(true);
            let (mut sent, mut recv) = (0u64, 0u64);
            for (name, d) in n.iter() {
                let l = name.to_string_lossy().to_lowercase();
                if l == "lo" || l.contains("loopback") {
                    continue;
                }
                sent += d.total_transmitted();
                recv += d.total_received();
            }
            let at = now_ms();
            if let Some((ps, pr, pa)) = last_net {
                let dt = (at - pa) as f64 / 1000.0;
                if dt > 0.0 {
                    rates = ((sent.saturating_sub(ps)) as f64 / dt, (recv.saturating_sub(pr)) as f64 / dt);
                }
            }
            last_net = Some((sent, recv, at));
        }
        if now_ms() - last_disk > 10_000 {
            last_disk = now_ms();
            if let Some(d) = disks.as_mut() {
                d.refresh(false);
                let root = if cfg!(windows) { std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into()) + "\\" } else { "/".into() };
                disk_v = d.iter().find(|x| x.mount_point().to_string_lossy().eq_ignore_ascii_case(&root)).or_else(|| d.iter().next()).map(|x| {
                    let total = x.total_space() as f64;
                    let used = total - x.available_space() as f64;
                    json!({ "total": total, "used": used, "pct": if total > 0.0 { used / total * 100.0 } else { 0.0 } })
                }).unwrap_or(Value::Null);
            }
        }
        core.broadcast("stats", json!({
            "cpu": s.global_cpu_usage().max(0.0).min(100.0), "cpuName": cpu_name, "cores": cores,
            "ramUsed": s.used_memory(), "ramTotal": s.total_memory(), "gpu": gpu.read(),
            "up": rates.0, "down": rates.1, "disk": disk_v, "uptime": sysinfo::System::uptime().unwrap_or(0)
        }));
    }
}

fn procs_loop(core: Arc<Core>) {
    let mut sys = sysinfo::System::new().ok();
    let own = std::process::id();
    while RUNNING.load(Ordering::SeqCst) {
        std::thread::sleep(Duration::from_secs(2));
        let watched = PROC_WATCHERS.lock().as_ref().map(|w| !w.is_empty()).unwrap_or(false);
        if !watched {
            continue;
        }
        send_procs(&core, sys.as_mut(), own);
    }
}

fn send_procs(core: &Core, sys: Option<&mut sysinfo::System>, own: u32) {
    let Some(s) = sys else { return };
    s.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    s.refresh_cpu_usage();
    let ncpu = s.cpus().len().max(1) as f32;
    let titles = window_titles();
    let mut own_pids: HashSet<u32> = HashSet::new();
    own_pids.insert(own);
    for (pid, p) in s.processes() {
        if p.parent().map(|x| x.as_u32()) == Some(own) {
            own_pids.insert(pid.as_u32());
        }
    }
    let mut groups: HashMap<String, Value> = HashMap::new();
    let total = s.processes().len();
    for (pid, p) in s.processes() {
        let mut name = p.name().to_string_lossy().to_string();
        if name.to_lowercase().ends_with(".exe") {
            name.truncate(name.len() - 4);
        }
        let key = name.to_lowercase();
        let g = groups.entry(key.clone()).or_insert_with(|| json!({ "name": name, "pids": [], "mem": 0, "cpu": 0.0, "title": "", "app": false, "own": false }));
        let id = pid.as_u32();
        g["pids"].as_array_mut().unwrap().push(json!(id));
        g["mem"] = json!(g["mem"].as_u64().unwrap_or(0) + p.memory());
        g["cpu"] = json!(g["cpu"].as_f64().unwrap_or(0.0) + (p.cpu_usage() / ncpu) as f64);
        if let Some(t) = titles.get(&id) {
            if g["title"].as_str() == Some("") {
                g["title"] = json!(t);
            }
            g["app"] = json!(true);
        }
        if own_pids.contains(&id) {
            g["own"] = json!(true);
        }
    }
    let list: Vec<Value> = groups.into_iter().map(|(key, mut g)| {
        let pids: Vec<u64> = g["pids"].as_array().map(|l| l.iter().filter_map(|x| x.as_u64()).collect()).unwrap_or_default();
        let protected = g["own"].as_bool() == Some(true) || PROTECTED.contains(&key.as_str()) || pids.contains(&0) || pids.contains(&4);
        g["cpu"] = json!(g["cpu"].as_f64().unwrap_or(0.0).min(100.0));
        g["protected"] = json!(protected);
        g
    }).collect();
    core.broadcast("procs", json!({ "list": list, "total": total, "at": now_ms() }));
}

pub fn kill(pids: &[u32]) -> Value {
    let mut ok = true;
    let mut message = String::new();
    if let Ok(mut s) = sysinfo::System::new() {
        s.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        for pid in pids {
            match s.process(sysinfo::Pid::from_u32(*pid)) {
                Some(p) => {
                    for (cpid, c) in s.processes() {
                        if c.parent() == Some(sysinfo::Pid::from_u32(*pid)) {
                            let _ = cpid;
                            c.kill();
                        }
                    }
                    if !p.kill() {
                        ok = false;
                        message = "Access is denied".into();
                    }
                }
                None => {}
            }
        }
    }
    json!({ "ok": ok, "message": message })
}

pub fn ports() -> Value {
    let mut out: Vec<Value> = Vec::new();
    let mut names: HashMap<u32, String> = HashMap::new();
    if let Ok(mut s) = sysinfo::System::new() {
        s.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        for (pid, p) in s.processes() {
            names.insert(pid.as_u32(), p.name().to_string_lossy().to_string());
        }
    }
    let (cmd, args): (&str, Vec<&str>) = if cfg!(windows) { ("netstat.exe", vec!["-ano", "-p", "TCP"]) } else if cfg!(target_os = "macos") { ("lsof", vec!["-nP", "-iTCP", "-sTCP:LISTEN"]) } else { ("ss", vec!["-ltnpH"]) };
    let Some((_, text, _)) = crate::platform::run(cmd, &args, 10) else { return json!([]) };
    let mut seen: HashMap<String, usize> = HashMap::new();
    for line in text.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        let (addr, port, pid) = if cfg!(windows) {
            if f.len() < 5 || !f[0].eq_ignore_ascii_case("TCP") || !f[3].eq_ignore_ascii_case("LISTENING") {
                continue;
            }
            let Some(i) = f[1].rfind(':') else { continue };
            (f[1][..i].to_string(), f[1][i + 1..].parse::<u32>().unwrap_or(0), f[4].parse::<u32>().unwrap_or(0))
        } else if cfg!(target_os = "macos") {
            if f.len() < 9 || f[0] == "COMMAND" {
                continue;
            }
            let a = f[8];
            let Some(i) = a.rfind(':') else { continue };
            (a[..i].to_string(), a[i + 1..].parse::<u32>().unwrap_or(0), f[1].parse::<u32>().unwrap_or(0))
        } else {
            if f.len() < 4 {
                continue;
            }
            let a = f[3];
            let Some(i) = a.rfind(':') else { continue };
            let pid = line.split("pid=").nth(1).and_then(|r| r.split(|c: char| !c.is_ascii_digit()).next()).and_then(|n| n.parse().ok()).unwrap_or(0);
            (a[..i].to_string(), a[i + 1..].parse::<u32>().unwrap_or(0), pid)
        };
        if port == 0 {
            continue;
        }
        let k = format!("{port}:{pid}");
        if let Some(i) = seen.get(&k) {
            out[*i]["addrs"].as_array_mut().unwrap().push(json!(addr));
            continue;
        }
        let name = names.get(&pid).cloned().unwrap_or_else(|| if pid == 4 { "System".into() } else { "?".into() });
        let local = addr == "127.0.0.1" || addr == "[::1]" || addr == "::1";
        let base = name.trim_end_matches(".exe").to_lowercase();
        seen.insert(k, out.len());
        out.push(json!({ "port": port, "pid": pid, "name": name, "addrs": [addr], "local": local, "protected": pid <= 4 || PROTECTED.contains(&base.as_str()) }));
    }
    out.sort_by_key(|x| x["port"].as_u64().unwrap_or(0));
    Value::Array(out)
}

pub fn file_icon(p: &std::path::Path) -> Option<String> {
    let key = p.to_string_lossy().to_string();
    if let Some(v) = ICONS.lock().get_or_insert_with(HashMap::new).get(&key) {
        return v.clone();
    }
    let v = file_icon_png(p).map(|png| {
        use base64::Engine;
        format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png))
    });
    if v.is_some() {
        let mut guard=ICONS.lock();let map=guard.get_or_insert_with(HashMap::new);if map.len()>=96{map.clear();} map.insert(key,v.clone());
    }
    v
}

pub fn app_icon(target: &str) -> Option<String> {
    let p = std::path::Path::new(target);
    let lower = target.to_lowercase();
    if lower.ends_with(".ico") || lower.ends_with(".png") {
        let img = image::open(p).ok()?.resize(48, 48, image::imageops::FilterType::Lanczos3);
        let mut png = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).ok()?;
        use base64::Engine;
        return Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)));
    }
    if let Some(cmd) = target.strip_prefix("cmd:") {
        return linux_icon_by_name(cmd);
    }
    if lower.ends_with(".desktop") {
        let txt = std::fs::read_to_string(p).ok()?;
        let name = txt.lines().find_map(|l| l.strip_prefix("Icon="))?.trim().to_string();
        return linux_icon_by_name(&name);
    }
    file_icon(p)
}

fn linux_icon_by_name(name: &str) -> Option<String> {
    if name.is_empty() || cfg!(windows) || cfg!(target_os = "macos") {
        return None;
    }
    use base64::Engine;
    let path = std::path::Path::new(name);
    let f = if path.is_absolute() {
        Some(path.to_path_buf()).filter(|p| p.exists())
    } else {
        let home = dirs::home_dir().unwrap_or_default();
        let bases = [home.join(".local/share/icons"), "/usr/share/icons".into(), "/usr/share/pixmaps".into()];
        let mut found = None;
        'o: for b in &bases {
            for ext in ["png", "svg"] {
                let f = b.join(format!("{name}.{ext}"));
                if f.exists() {
                    found = Some(f);
                    break 'o;
                }
            }
            for t in ["hicolor", "Adwaita", "breeze", "Papirus", "Yaru"] {
                for s in ["256x256", "128x128", "96x96", "64x64", "48x48", "scalable"] {
                    for ext in ["png", "svg"] {
                        let f = b.join(t).join(s).join("apps").join(format!("{name}.{ext}"));
                        if f.exists() {
                            found = Some(f);
                            break 'o;
                        }
                    }
                }
            }
        }
        found
    }?;
    let bytes = std::fs::read(&f).ok()?;
    if f.extension().map(|e| e == "svg").unwrap_or(false) {
        return Some(format!("data:image/svg+xml;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)));
    }
    let img = image::load_from_memory(&bytes).ok()?.resize(48, 48, image::imageops::FilterType::Lanczos3);
    let mut png = Vec::new();
    img.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).ok()?;
    Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))
}

pub fn start(core: &Arc<Core>) {
    *PROC_WATCHERS.lock() = Some(HashSet::new());
    let c = core.clone();
    std::thread::spawn(move || stats_loop(c));
    let c = core.clone();
    std::thread::spawn(move || procs_loop(c));
    let c = core.clone();
    std::thread::spawn(move || native_loop(c));
}

pub fn stop() {
    RUNNING.store(false, Ordering::SeqCst);
}

pub fn running() -> bool {
    RUNNING.load(Ordering::SeqCst)
}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], label: &str) -> Result<Value, String> {
    let a0 = arg(args, 0);
    Ok(match ch {
        "media:get" => json!({ "media": MEDIA.lock().clone(), "art": ART.lock().clone() }),
        "media:cmd" => {
            let cmd = arg_s(args, 0);
            let x = arg(args, 1).as_f64();
            let c = core.clone();
            std::thread::spawn(move || media_cmd(&c, &cmd, x));
            Value::Null
        }
        "volume:get" => VOLUME.lock().clone(),
        "volume:set" => {
            set_volume(a0.as_f64().unwrap_or(0.0).max(0.0).min(1.0));
            Value::Null
        }
        "volume:mute" => {
            toggle_mute();
            Value::Null
        }
        "procs:watch" => {
            let on = a0.as_bool().unwrap_or(false);
            {
                let mut g = PROC_WATCHERS.lock();
                let w = g.get_or_insert_with(HashSet::new);
                if on {
                    w.insert(label.to_string());
                } else {
                    w.remove(label);
                }
            }
            if on {
                let c = core.clone();
                std::thread::spawn(move || {
                    let mut s = sysinfo::System::new().ok();
                    send_procs(&c, s.as_mut(), std::process::id());
                });
            }
            Value::Null
        }
        "procs:kill" => {
            let pids: Vec<u32> = a0["pids"].as_array().map(|l| l.iter().filter_map(|x| x.as_u64()).map(|x| x as u32).filter(|p| *p > 4).collect()).unwrap_or_default();
            if pids.is_empty() {
                return Ok(json!({ "ok": false }));
            }
            let r = tokio::task::spawn_blocking(move || kill(&pids)).await.unwrap_or(json!({ "ok": false }));
            let name = a0["name"].as_str().unwrap_or("Task").to_string();
            let ok = r["ok"].as_bool() == Some(true);
            core.notify(json!({ "title": name, "text": if ok { "Task ended".to_string() } else { format!("Could not end task: {}", r["message"].as_str().unwrap_or("")) }, "kind": if ok { "done" } else { "error" } }));
            r
        }
        "ports:list" => tokio::task::spawn_blocking(ports).await.unwrap_or(json!([])),
        _ => Value::Null,
    })
}
