use crate::core::Core;
use crate::store::arg;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Stdio};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Duration;

struct Helper {
    child: Child,
    stdin: ChildStdin,
    rx: mpsc::Receiver<Value>,
}

static HELPER: Mutex<Option<Helper>> = Mutex::new(None);
static GUARD: AtomicBool = AtomicBool::new(false);
static STOPPED: AtomicBool = AtomicBool::new(false);
static LAST_USE: AtomicI64 = AtomicI64::new(0);

fn tb(core: &Core) -> Value {
    let mut c = json!({ "on": false, "style": "island", "margin": 5, "radius": 0 });
    crate::store::merge(&mut c, &core.setting("taskbar"));
    c
}

fn spawn(core: &Core) -> Option<Helper> {
    let ps1 = super::power::helper(core, "shell.ps1")?;
    let cs = core.data.join("hd-shell.cs");
    let src = super::power::helper(core, "shell.cs")?;
    let _ = std::fs::copy(&src, &cs);
    let mut child = crate::platform::hidden("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-STA", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&ps1)
        .arg(&cs)
        .arg(std::process::id().to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let stdin = child.stdin.take()?;
    let stdout = child.stdout.take()?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if let Ok(v) = serde_json::from_str::<Value>(line.trim()) {
                if tx.send(v).is_err() {
                    break;
                }
            }
        }
    });
    let ready = rx.recv_timeout(Duration::from_secs(30)).ok()?;
    if ready["t"].as_str() != Some("ready") || ready["ok"].as_bool() != Some(true) {
        let _ = child.kill();
        return None;
    }
    Some(Helper { child, stdin, rx })
}

fn ask(core: &Core, cmd: &str, kind: &str, timeout: u64) -> Option<Value> {
    if !cfg!(windows) || STOPPED.load(Ordering::SeqCst) {
        return None;
    }
    let mut g = HELPER.lock();
    let alive = g.as_mut().map(|h| h.child.try_wait().ok().flatten().is_none()).unwrap_or(false);
    if !alive {
        *g = spawn(core);
    }
    let h = g.as_mut()?;
    LAST_USE.store(crate::store::now_ms(), Ordering::SeqCst);
    writeln!(h.stdin, "{cmd}").ok()?;
    let _ = h.stdin.flush();
    let deadline = std::time::Instant::now() + Duration::from_secs(timeout);
    while let Some(left) = deadline.checked_duration_since(std::time::Instant::now()) {
        match h.rx.recv_timeout(left) {
            Ok(v) if v["t"].as_str() == Some(kind) => return Some(v),
            Ok(_) => continue,
            Err(_) => break,
        }
    }
    None
}

pub fn desktop_icons(core: &Core) -> Option<Value> {
    ask(core, "icons", "icons", 6).and_then(|m| if m["data"].is_null() { None } else { Some(m["data"].clone()) })
}

fn start_guard(core: &Core) {
    if GUARD.swap(true, Ordering::SeqCst) {
        return;
    }
    let Some(g) = super::power::helper(core, "taskbar-guard.ps1") else {
        GUARD.store(false, Ordering::SeqCst);
        return;
    };
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let line = format!("/d /c start /b powershell.exe -NoProfile -NonInteractive -WindowStyle Hidden -ExecutionPolicy Bypass -File \"{}\" {}", g.display(), std::process::id());
        if std::process::Command::new("cmd.exe").raw_arg(line).creation_flags(crate::platform::NO_WINDOW | 0x0000_0008).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().is_err() {
            GUARD.store(false, Ordering::SeqCst);
        }
    }
}

pub fn apply_taskbar(core: &Core) -> Value {
    if !cfg!(windows) {
        return json!({ "on": false, "supported": false });
    }
    let c = tb(core);
    let on = c["on"].as_bool() == Some(true);
    if !on && HELPER.lock().is_none() {
        return json!({ "on": false, "supported": true });
    }
    if on {
        start_guard(core);
    }
    let m = ask(core, &format!("taskbar {}", json!({ "on": on, "style": c["style"], "margin": c["margin"], "radius": c["radius"] })), "taskbar", 15);
    json!({ "on": m.map(|m| m["on"].as_bool() == Some(true)).unwrap_or(false), "supported": true })
}

pub fn start(core: &Arc<Core>) {
    let c = core.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(2500));
        if tb(&c)["on"].as_bool() == Some(true) {
            apply_taskbar(&c);
        }
        loop {
            std::thread::sleep(Duration::from_secs(20));
            if STOPPED.load(Ordering::SeqCst) {
                break;
            }
            let on = tb(&c)["on"].as_bool() == Some(true);
            let mut g = HELPER.lock();
            let dead = g.as_mut().map(|h| h.child.try_wait().ok().flatten().is_some()).unwrap_or(false);
            if dead {
                *g = None;
                drop(g);
                if on {
                    apply_taskbar(&c);
                }
                continue;
            }
            if !on && g.is_some() && crate::store::now_ms() - LAST_USE.load(Ordering::SeqCst) > 60_000 {
                if let Some(mut h) = g.take() {
                    let _ = writeln!(h.stdin, "quit");
                    let _ = h.child.wait();
                }
            }
        }
    });
}

pub fn stop(_core: &Core) {
    STOPPED.store(true, Ordering::SeqCst);
    if let Some(mut h) = HELPER.lock().take() {
        let _ = writeln!(h.stdin, "quit");
        let _ = h.stdin.flush();
        let deadline = std::time::Instant::now() + Duration::from_millis(1500);
        while std::time::Instant::now() < deadline {
            if h.child.try_wait().ok().flatten().is_some() {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = h.child.kill();
    }
}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    let out = match ch {
        "taskbar:get" => {
            let mut v = tb(core);
            v["supported"] = json!(cfg!(windows));
            v
        }
        "taskbar:set" => {
            let c = tb(core);
            let p = arg(args, 0);
            let style = p["style"].as_str().filter(|s| *s == "island" || *s == "floating").map(|s| json!(s)).unwrap_or(c["style"].clone());
            let num = |k: &str, max: f64| p[k].as_f64().map(|v| json!(v.round().max(0.0).min(max))).unwrap_or(c[k].clone());
            let next = json!({ "on": p["on"].as_bool().map(Value::Bool).unwrap_or(c["on"].clone()), "style": style, "margin": num("margin", 12.0), "radius": num("radius", 24.0) });
            core.update_settings(json!({ "taskbar": next }));
            let c2 = core.clone();
            let r = tokio::task::spawn_blocking(move || apply_taskbar(&c2)).await.unwrap_or(json!({ "on": false }));
            let mut v = tb(core);
            v["supported"] = json!(cfg!(windows));
            core.broadcast("taskbar", v.clone());
            v["applied"] = r["on"].clone();
            v
        }
        _ => return None,
    };
    Some(Ok(out))
}
