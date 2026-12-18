use crate::core::Core;
use crate::store::{arg, arg_s};
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

static INFO: Mutex<Value> = Mutex::new(Value::Null);
static BUSY: AtomicBool = AtomicBool::new(false);
static FULLSCREEN: AtomicBool = AtomicBool::new(false);
static REASON: Mutex<String> = Mutex::new(String::new());

pub fn helper(core: &Core, name: &str) -> Option<std::path::PathBuf> {
    use tauri::Manager;
    let mut tries = Vec::new();
    if let Ok(r) = core.app.path().resource_dir() {
        tries.push(r.join("helper").join(name));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            tries.push(d.join("helper").join(name));
        }
    }
    tries.push(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("helper").join(name));
    let src = tries.into_iter().find(|p| p.exists())?;
    let dst = core.data.join(format!("hd-{name}"));
    let text = std::fs::read_to_string(&src).ok()?;
    let body = format!("\u{feff}{}", text.trim_start_matches('\u{feff}'));
    if std::fs::read_to_string(&dst).ok().as_deref() != Some(body.as_str()) {
        std::fs::write(&dst, body).ok()?;
    }
    Some(dst)
}

async fn run(core: &Core, args: Vec<String>) -> Option<Value> {
    if !cfg!(windows) {
        return None;
    }
    let script = helper(core, "power.ps1")?;
    tokio::task::spawn_blocking(move || {
        let s = script.to_string_lossy().to_string();
        let mut a: Vec<&str> = vec!["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File", &s];
        a.extend(args.iter().map(|x| x.as_str()));
        let (_, out, _) = crate::platform::run("powershell.exe", &a, 20)?;
        serde_json::from_str(out.trim().lines().last()?).ok()
    }).await.ok().flatten()
}

fn mode_of(i: &Value) -> Value {
    if i.is_null() {
        return Value::Null;
    }
    let ov = match i["overlay"].as_str().unwrap_or("").to_lowercase().as_str() {
        "961cc777-2547-4f9d-8174-7d86181b8a7a" => "silent",
        "00000000-0000-0000-0000-000000000000" => "balanced",
        "ded574b5-45a0-4f42-8737-46345c09c238" => "performance",
        _ => "",
    };
    if i["balancedPlan"].as_bool() != Some(true) {
        return json!("custom");
    }
    if ov == "silent" && i["maxState"]["ac"].as_f64().unwrap_or(100.0) < 100.0 {
        return json!("silent");
    }
    if ov == "performance" || ov == "balanced" {
        return json!(ov);
    }
    json!(if ov.is_empty() { "custom" } else { ov })
}

fn view(core: &Core) -> Value {
    let info = INFO.lock().clone();
    json!({ "info": info, "mode": mode_of(&info), "auto": core.setting_b("powerAuto"), "busy": BUSY.load(Ordering::SeqCst), "autoReason": REASON.lock().clone() })
}

async fn refresh(core: &Core) -> Value {
    if let Some(i) = run(core, vec!["info".into()]).await {
        *INFO.lock() = i;
    }
    let v = view(core);
    core.broadcast("power", v.clone());
    v
}

pub async fn apply(core: &Arc<Core>, mode: &str, why: &str) -> Value {
    if !["silent", "balanced", "performance", "default"].contains(&mode) || BUSY.swap(true, Ordering::SeqCst) {
        return view(core);
    }
    core.broadcast("power", view(core));
    let r = run(core, vec!["apply".into(), mode.into()]).await;
    BUSY.store(false, Ordering::SeqCst);
    let v = refresh(core).await;
    if why != "auto" {
        let ok = r.map(|r| r["ok"].as_bool() == Some(true)).unwrap_or(false);
        let mut c = mode.chars();
        let name = c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default();
        core.notify(json!({ "title": "Performance", "text": if ok { format!("{name} profile on") } else { "Could not change the profile".into() }, "kind": if ok { "done" } else { "error" }, "quiet": true }));
    }
    v
}

fn on_battery() -> bool {
    #[cfg(windows)]
    unsafe {
        let mut s = windows::Win32::System::Power::SYSTEM_POWER_STATUS::default();
        if windows::Win32::System::Power::GetSystemPowerStatus(&mut s).is_ok() {
            return s.ACLineStatus == 0;
        }
    }
    #[cfg(target_os = "macos")]
    return crate::sys::mac::power().is_some_and(|(_, ac)| !ac);
    #[cfg(not(target_os = "macos"))]
    false
}

async fn auto_apply(core: &Arc<Core>) {
    if !core.setting_b("powerAuto") {
        return;
    }
    let fs = FULLSCREEN.load(Ordering::SeqCst);
    let bat = on_battery();
    let want = if fs && !bat { "performance" } else if bat { "silent" } else { "balanced" };
    *REASON.lock() = (if fs && !bat { "A full-screen app is running" } else if bat { "Running on battery" } else { "Plugged in" }).to_string();
    if INFO.lock().is_null() {
        refresh(core).await;
    }
    if mode_of(&INFO.lock().clone()) != json!(want) {
        apply(core, want, "auto").await;
    } else {
        core.broadcast("power", view(core));
    }
}

pub fn set_fullscreen(core: &Arc<Core>, on: bool) {
    if FULLSCREEN.swap(on, Ordering::SeqCst) == on {
        return;
    }
    let c = core.clone();
    tauri::async_runtime::spawn(async move { auto_apply(&c).await });
}

async fn sensors() -> Value {
    let smi = std::path::PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into())).join("System32\\nvidia-smi.exe");
    let cmd = if smi.exists() { smi.to_string_lossy().to_string() } else if crate::platform::which("nvidia-smi") { "nvidia-smi".into() } else { return json!({ "gpu": [] }) };
    let out = tokio::task::spawn_blocking(move || crate::platform::run(&cmd, &["--query-gpu=name,temperature.gpu,fan.speed,power.draw,utilization.gpu,clocks.gr", "--format=csv,noheader,nounits"], 5)).await.ok().flatten();
    let Some((0, text, _)) = out else { return json!({ "gpu": [] }) };
    let num = |s: &str| s.trim().parse::<f64>().ok().map(|n| json!(n)).unwrap_or(Value::Null);
    json!({ "gpu": text.lines().filter(|l| !l.trim().is_empty()).map(|l| {
        let p: Vec<&str> = l.split(',').collect();
        json!({ "name": p.first().map(|s| s.trim()).unwrap_or(""), "temp": num(p.get(1).unwrap_or(&"")), "fan": num(p.get(2).unwrap_or(&"")), "power": num(p.get(3).unwrap_or(&"")), "load": num(p.get(4).unwrap_or(&"")), "clock": num(p.get(5).unwrap_or(&"")) })
    }).collect::<Vec<_>>() })
}

pub fn start(core: &Arc<Core>) {
    let c = core.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(8)).await;
        let mut last = on_battery();
        auto_apply(&c).await;
        loop {
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
            let now = on_battery();
            if now != last {
                last = now;
                auto_apply(&c).await;
            }
        }
    });
}

pub fn stop(_core: &Core) {}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    let out = match ch {
        "power:get" => {
            if INFO.lock().is_null() {
                refresh(core).await
            } else {
                view(core)
            }
        }
        "power:refresh" => refresh(core).await,
        "power:apply" => {
            if core.setting_b("powerAuto") {
                core.update_settings(json!({ "powerAuto": false }));
            }
            apply(core, &arg_s(args, 0), "").await
        }
        "power:auto" => {
            let on = arg(args, 0).as_bool().unwrap_or(false);
            core.update_settings(json!({ "powerAuto": on }));
            if on {
                auto_apply(core).await;
            } else {
                REASON.lock().clear();
            }
            let v = view(core);
            core.broadcast("power", v.clone());
            v
        }
        "power:sensors" => sensors().await,
        _ => return None,
    };
    Some(Ok(out))
}
