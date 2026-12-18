use crate::core::Core;
use crate::store::{arg, arg_s, now_ms};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

const DAY: u64 = 24 * 3600;

struct Place {
    id: &'static str,
    name: &'static str,
    desc: &'static str,
    dirs: Vec<PathBuf>,
    min_age: u64,
    safe: bool,
}

fn places() -> Vec<Place> {
    let home = dirs::home_dir().unwrap_or_default();
    let mut browsers = Vec::new();
    if cfg!(windows) {
        let local = dirs::data_local_dir().unwrap_or_else(|| home.join("AppData\\Local"));
        for b in ["Google\\Chrome", "Microsoft\\Edge", "BraveSoftware\\Brave-Browser", "Vivaldi"] {
            let root = local.join(b).join("User Data");
            if let Ok(rd) = std::fs::read_dir(&root) {
                for e in rd.flatten() {
                    let n = e.file_name().to_string_lossy().to_string();
                    if n == "Default" || (n.starts_with("Profile ") && n[8..].chars().all(|c| c.is_ascii_digit())) {
                        for c in ["Cache\\Cache_Data", "Code Cache", "GPUCache"] {
                            browsers.push(root.join(&n).join(c));
                        }
                    }
                }
            }
        }
        if let Ok(rd) = std::fs::read_dir(local.join("Mozilla\\Firefox\\Profiles")) {
            for e in rd.flatten() {
                browsers.push(e.path().join("cache2"));
            }
        }
    } else if cfg!(target_os = "macos") {
        browsers.push(home.join("Library/Caches/Google/Chrome"));
        browsers.push(home.join("Library/Caches/BraveSoftware/Brave-Browser"));
        browsers.push(home.join("Library/Caches/Microsoft Edge"));
        browsers.push(home.join("Library/Caches/Firefox"));
    } else {
        browsers.push(home.join(".cache/google-chrome"));
        browsers.push(home.join(".cache/mozilla/firefox"));
        browsers.push(home.join(".cache/chromium"));
    }
    let mut out = vec![Place { id: "temp", name: "Temporary files", desc: "Left behind by installers and apps", dirs: vec![std::env::temp_dir()], min_age: if cfg!(windows) { DAY } else { 7 * DAY }, safe: true }];
    if cfg!(windows) {
        let local = dirs::data_local_dir().unwrap_or_default();
        out.push(Place { id: "wintemp", name: "Windows temp", desc: "The shared temp folder", dirs: vec![PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into())).join("Temp")], min_age: DAY, safe: true });
        out.push(Place { id: "dumps", name: "Crash reports", desc: "Memory dumps from apps that crashed", dirs: vec![local.join("CrashDumps"), local.join("Microsoft\\Windows\\WER\\ReportArchive")], min_age: 0, safe: true });
    }
    out.push(Place { id: "browser", name: "Browser caches", desc: "Chrome, Edge, Brave, Firefox. Sites load again from the web", dirs: browsers, min_age: 0, safe: false });
    out
}

fn old_enough(m: &std::fs::Metadata, min_age: u64) -> bool {
    if min_age == 0 {
        return true;
    }
    m.modified().ok().and_then(|t| SystemTime::now().duration_since(t).ok()).map(|d| d >= Duration::from_secs(min_age)).unwrap_or(false)
}

fn measure(dir: &Path, min_age: u64, budget: &mut u32) -> (u64, u64) {
    let (mut size, mut files) = (0, 0);
    let Ok(rd) = std::fs::read_dir(dir) else { return (0, 0) };
    for e in rd.flatten() {
        *budget += 1;
        if *budget > 200_000 {
            break;
        }
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            let (s, f) = measure(&e.path(), min_age, budget);
            size += s;
            files += f;
            continue;
        }
        if let Ok(m) = e.metadata() {
            if old_enough(&m, min_age) {
                size += m.len();
                files += 1;
            }
        }
    }
    (size, files)
}

fn wipe(dir: &Path, min_age: u64) -> u64 {
    let mut freed = 0;
    let Ok(rd) = std::fs::read_dir(dir) else { return 0 };
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        let p = e.path();
        if ft.is_dir() {
            freed += wipe(&p, min_age);
            let _ = std::fs::remove_dir(&p);
            continue;
        }
        if let Ok(m) = e.metadata() {
            if old_enough(&m, min_age) && std::fs::remove_file(&p).is_ok() {
                freed += m.len();
            }
        }
    }
    freed
}

fn recycle_size() -> u64 {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::Shell::{SHQueryRecycleBinW, SHQUERYRBINFO};
        let mut info = SHQUERYRBINFO { cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
        if SHQueryRecycleBinW(windows::core::PCWSTR::null(), &mut info).is_ok() {
            return info.i64Size as u64;
        }
    }
    0
}

fn empty_recycle() {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::Shell::{SHEmptyRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND};
        let _ = SHEmptyRecycleBinW(None, windows::core::PCWSTR::null(), SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND);
    }
}

fn memory() -> Value {
    let Ok(mut s) = sysinfo::System::new() else { return Value::Null };
    s.refresh_memory();
    json!({ "total": s.total_memory(), "free": s.available_memory(), "used": s.total_memory() - s.available_memory() })
}

fn scan() -> Value {
    let mut out = Vec::new();
    for p in places() {
        let (mut size, mut files) = (0, 0);
        let mut budget = 0;
        for d in &p.dirs {
            let (s, f) = measure(d, p.min_age, &mut budget);
            size += s;
            files += f;
        }
        out.push(json!({ "id": p.id, "name": p.name, "desc": p.desc, "size": size, "files": files, "safe": p.safe }));
    }
    if cfg!(windows) {
        out.push(json!({ "id": "bin", "name": "Recycle Bin", "desc": "Deleted files. Emptying it cannot be undone", "size": recycle_size(), "files": null, "safe": false }));
    }
    json!({ "at": now_ms(), "places": out, "mem": memory() })
}

fn clean(ids: &[String]) -> u64 {
    let mut freed = 0;
    for p in places() {
        if ids.iter().any(|i| i == p.id) {
            for d in &p.dirs {
                freed += wipe(d, p.min_age);
            }
        }
    }
    if ids.iter().any(|i| i == "bin") {
        let before = recycle_size();
        empty_recycle();
        freed += before.saturating_sub(recycle_size());
    }
    freed
}

fn trim_memory() -> Value {
    let free_before = memory()["free"].as_u64().unwrap_or(0);
    #[cfg(windows)]
    unsafe {
        use windows::Win32::System::ProcessStatus::K32EmptyWorkingSet;
        use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
        use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_SET_QUOTA};
        use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
        let mut fg = 0u32;
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut fg));
        let skip = ["system", "idle", "registry", "smss", "csrss", "wininit", "winlogon", "services", "lsass", "svchost", "dwm", "explorer", "audiodg", "fontdrvhost", "msmpeng", "searchhost", "startmenuexperiencehost", "shellexperiencehost", "sihost", "ctfmon", "hoverdock", "msedgewebview2"];
        if let Ok(mut s) = sysinfo::System::new() {
            s.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
            let mut list: Vec<(u32, u64)> = s.processes().iter().filter(|(pid, p)| {
                let n = p.name().to_string_lossy().to_lowercase();
                let n = n.trim_end_matches(".exe");
                let mut sess = 0u32;
                let _ = ProcessIdToSessionId(pid.as_u32(), &mut sess);
                pid.as_u32() != fg && sess != 0 && p.memory() > 250 * 1024 * 1024 && !skip.contains(&n)
            }).map(|(pid, p)| (pid.as_u32(), p.memory())).collect();
            list.sort_by(|a, b| b.1.cmp(&a.1));
            for (pid, _) in list.into_iter().take(8) {
                if let Ok(h) = OpenProcess(PROCESS_SET_QUOTA | PROCESS_QUERY_INFORMATION, false, pid) {
                    let _ = K32EmptyWorkingSet(h);
                    let _ = windows::Win32::Foundation::CloseHandle(h);
                }
                std::thread::sleep(Duration::from_millis(250));
            }
        }
    }
    std::thread::sleep(Duration::from_millis(800));
    let m = memory();
    json!({ "freed": m["free"].as_u64().unwrap_or(0).saturating_sub(free_before), "mem": m })
}

fn flush_dns() -> bool {
    if cfg!(windows) {
        crate::platform::ok("ipconfig", &["/flushdns"])
    } else if cfg!(target_os = "macos") {
        crate::platform::ok("dscacheutil", &["-flushcache"])
    } else {
        crate::platform::ok("resolvectl", &["flush-caches"])
    }
}

const RUN_KEYS: [(&str, &str, &str, bool); 3] = [
    ("HKCU", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run", "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run", true),
    ("HKLM", "HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Run", "HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run", false),
    ("HKLM", "HKLM\\Software\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Run", "HKLM\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run32", false),
];

fn reg_values(key: &str) -> Vec<(String, String)> {
    let Some((_, out, _)) = crate::platform::run("reg", &["query", key], 15) else { return vec![] };
    out.lines().filter_map(|l| {
        let l = l.strip_prefix("    ")?;
        let i = l.find("    REG_")?;
        let name = l[..i].to_string();
        let rest = &l[i + 4..];
        let j = rest.find("    ").unwrap_or(rest.len());
        Some((name, rest.get(j + 4..).unwrap_or("").to_string()))
    }).collect()
}

fn enabled(approved: &[(String, String)], name: &str) -> bool {
    match approved.iter().find(|(n, _)| n == name) {
        None => true,
        Some((_, d)) => u8::from_str_radix(d.get(..2).unwrap_or("02"), 16).map(|b| b % 2 == 0).unwrap_or(true),
    }
}

fn exe_of(cmd: &str) -> String {
    let c = cmd.trim();
    if let Some(r) = c.strip_prefix('"') {
        return r.split('"').next().unwrap_or("").to_string();
    }
    let l = c.to_lowercase();
    l.find(".exe").map(|i| c[..i + 4].to_string()).unwrap_or_default()
}

fn startup_apps() -> Value {
    if !cfg!(windows) {
        return json!([]);
    }
    let mut list: Vec<Value> = Vec::new();
    for (hive, key, appr, user) in RUN_KEYS {
        let approved = reg_values(appr);
        for (name, data) in reg_values(key) {
            if name == "(Default)" {
                continue;
            }
            let exe = exe_of(&data);
            list.push(json!({ "id": format!("{hive}:{key}:{name}"), "name": name, "cmd": data, "exe": exe, "enabled": enabled(&approved, &name), "canToggle": user, "source": if user { "You" } else { "All users" } }));
        }
    }
    let folder = dirs::data_dir().unwrap_or_default().join("Microsoft\\Windows\\Start Menu\\Programs\\Startup");
    let approved = reg_values("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\StartupFolder");
    if let Ok(rd) = std::fs::read_dir(&folder) {
        for e in rd.flatten() {
            let f = e.file_name().to_string_lossy().to_string();
            if f.eq_ignore_ascii_case("desktop.ini") {
                continue;
            }
            let p = e.path().to_string_lossy().to_string();
            list.push(json!({ "id": format!("FOLDER:{f}"), "name": f.trim_end_matches(".lnk"), "cmd": p, "exe": p, "enabled": enabled(&approved, &f), "canToggle": true, "source": "Startup folder" }));
        }
    }
    for s in list.iter_mut() {
        let exe = s["exe"].as_str().unwrap_or("").to_string();
        s["icon"] = json!(if exe.is_empty() { String::new() } else { crate::sys::file_icon(Path::new(&exe)).unwrap_or_default() });
    }
    list.sort_by(|a, b| b["enabled"].as_bool().cmp(&a["enabled"].as_bool()).then(a["name"].as_str().unwrap_or("").to_lowercase().cmp(&b["name"].as_str().unwrap_or("").to_lowercase())));
    Value::Array(list)
}

fn set_startup(id: &str, on: bool) -> bool {
    if !cfg!(windows) {
        return false;
    }
    let data = format!("{}{}", if on { "02" } else { "03" }, "0".repeat(22));
    let (key, name) = if let Some(n) = id.strip_prefix("FOLDER:") {
        ("HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\StartupFolder".to_string(), n.to_string())
    } else {
        let Some(k) = RUN_KEYS.iter().find(|k| id.starts_with(&format!("{}:{}:", k.0, k.1))) else { return false };
        if !k.3 {
            return false;
        }
        (k.2.to_string(), id[format!("{}:{}:", k.0, k.1).len()..].to_string())
    };
    crate::platform::ok("reg", &["add", &key, "/v", &name, "/t", "REG_BINARY", "/d", &data, "/f"])
}

pub async fn quick(core: &Arc<Core>) -> Value {
    let r = tokio::task::spawn_blocking(|| {
        let safe: Vec<String> = places().iter().filter(|p| p.safe).map(|p| p.id.to_string()).collect();
        let disk = clean(&safe);
        let m = if cfg!(windows) { trim_memory() } else { json!({ "freed": 0, "mem": memory() }) };
        flush_dns();
        json!({ "freedDisk": disk, "freedMem": m["freed"], "mem": m["mem"] })
    }).await.unwrap_or(Value::Null);
    core.broadcast("optimize", r.clone());
    r
}

pub fn start(_core: &Arc<Core>) {}

pub fn stop(_core: &Core) {}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    let blocking = |f: fn() -> Value| async move { tokio::task::spawn_blocking(f).await.unwrap_or(Value::Null) };
    let out = match ch {
        "opt:scan" => blocking(scan).await,
        "opt:clean" => {
            let ids: Vec<String> = arg(args, 0).as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            tokio::task::spawn_blocking(move || json!({ "freed": clean(&ids), "scan": scan() })).await.unwrap_or(Value::Null)
        }
        "opt:memory" => blocking(trim_memory).await,
        "opt:mem" => memory(),
        "opt:dns" => json!(tokio::task::spawn_blocking(flush_dns).await.unwrap_or(false)),
        "opt:startup" => blocking(startup_apps).await,
        "opt:setStartup" => {
            let id = arg_s(args, 0);
            let on = arg(args, 1).as_bool().unwrap_or(false);
            tokio::task::spawn_blocking(move || json!({ "ok": set_startup(&id, on), "list": startup_apps() })).await.unwrap_or(Value::Null)
        }
        "opt:quick" => quick(core).await,
        _ => return None,
    };
    Some(Ok(out))
}
