use crate::core::Core;
use crate::store::now_ms;
use base64::Engine;
use parking_lot::Mutex;
use serde_json::{json, Value};
use sha2::{Digest, Sha512};
use std::path::PathBuf;
use std::sync::Arc;

const FEED: &str = "https://hoverdock.wtf/download/";
const ENABLED: bool = cfg!(all(windows, feature = "upstream-updates", not(debug_assertions)));
const EVERY: u64 = 4 * 3600;
/// Checks release signatures. The private half never leaves the maintainer's computer.
/// See scripts/sign-update.mjs.
const PUBLIC_KEY: &str = "yv3IB7GG4EQYkczysV1MEEc8fAGVLJfq6tp0TMOhu14=";

static STATE: Mutex<Value> = Mutex::new(Value::Null);
static FILE: Mutex<Option<PathBuf>> = Mutex::new(None);

fn set(core: &Core, patch: Value) -> Value {
    let mut s = STATE.lock();
    crate::store::merge(&mut s, &patch);
    let v = s.clone();
    drop(s);
    core.broadcast("update", v.clone());
    v
}

fn newer(a: &str, b: &str) -> bool {
    let p = |s: &str| s.split('.').map(|x| x.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>();
    let (x, y) = (p(a), p(b));
    for i in 0..3 {
        let (l, r) = (x.get(i).copied().unwrap_or(0), y.get(i).copied().unwrap_or(0));
        if l != r {
            return l > r;
        }
    }
    false
}

fn yaml_field(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|l| {
        let t = l.trim().trim_start_matches("- ");
        t.strip_prefix(&format!("{key}:")).map(|v| v.trim().trim_matches('\'').trim_matches('"').to_string())
    })
}

/// The signed text ties the installer to its version, so an old one cannot be offered as new.
fn signed(version: &str, path: &str, sha512: &str, signature: &str) -> bool {
    signed_by(PUBLIC_KEY, version, path, sha512, signature)
}

fn signed_by(key: &str, version: &str, path: &str, sha512: &str, signature: &str) -> bool {
    let b64 = |s: &str| base64::engine::general_purpose::STANDARD.decode(s).unwrap_or_default();
    let text = format!("hoverdock-update\n{version}\n{path}\n{sha512}\n");
    ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, b64(key)).verify(text.as_bytes(), &b64(signature)).is_ok()
}

pub async fn check(core: &Arc<Core>) -> Value {
    let st = STATE.lock()["status"].as_str().unwrap_or("").to_string();
    if st == "downloading" || st == "ready" || st == "checking" {
        return STATE.lock().clone();
    }
    if crate::platform::package_alias().is_some() {
        return set(core, json!({ "status": "none", "checkedAt": now_ms(), "error": "Microsoft Store keeps this version up to date" }));
    }
    if !ENABLED {
        return set(core, json!({ "status": "none", "checkedAt": now_ms(), "error": "Updates disabled for this build" }));
    }
    set(core, json!({ "status": "checking", "error": "" }));
    let client = reqwest::Client::builder().user_agent("HoverDock").timeout(std::time::Duration::from_secs(30)).build().unwrap_or_default();
    let yml = match client.get(format!("{FEED}latest.yml?t={}", now_ms())).send().await {
        Ok(r) if r.status().is_success() => r.text().await.unwrap_or_default(),
        Ok(r) => return set(core, json!({ "status": "error", "error": format!("Update server answered {}", r.status().as_u16()), "checkedAt": now_ms() })),
        Err(e) => return set(core, json!({ "status": "error", "error": e.to_string().chars().take(200).collect::<String>(), "checkedAt": now_ms() })),
    };
    let ver = yaml_field(&yml, "version").unwrap_or_default();
    let cur = super::whatsnew::version(core);
    if ver.is_empty() || !newer(&ver, &cur) {
        return set(core, json!({ "status": "none", "checkedAt": now_ms() }));
    }
    let file = yaml_field(&yml, "path").or_else(|| yaml_field(&yml, "url")).unwrap_or_default();
    let sha = yaml_field(&yml, "sha512").unwrap_or_default();
    let date = yaml_field(&yml, "releaseDate").unwrap_or_default();
    if !signed(&ver, &file, &sha, &yaml_field(&yml, "signature").unwrap_or_default()) {
        return set(core, json!({ "status": "error", "error": "The update is not signed by HoverDock, so it was not downloaded", "checkedAt": now_ms() }));
    }
    set(core, json!({ "status": "downloading", "available": { "version": ver, "notes": "", "date": date }, "progress": 0, "checkedAt": now_ms() }));
    let dest = std::env::temp_dir().join(format!("HoverDock-Setup-{ver}.exe"));
    let res = async {
        let mut r = client.get(format!("{FEED}{file}")).timeout(std::time::Duration::from_secs(1800)).send().await.map_err(|e| e.to_string())?;
        if !r.status().is_success() {
            return Err(format!("Download failed ({})", r.status().as_u16()));
        }
        let total = r.content_length().unwrap_or(0);
        let mut got = 0u64;
        let mut hasher = Sha512::new();
        let mut out = Vec::with_capacity(total as usize);
        let mut last = 0;
        while let Some(chunk) = r.chunk().await.map_err(|e| e.to_string())? {
            got += chunk.len() as u64;
            hasher.update(&chunk);
            out.extend_from_slice(&chunk);
            let pct = if total > 0 { got * 100 / total } else { 0 };
            if pct != last {
                last = pct;
                set(core, json!({ "progress": pct }));
            }
        }
        let digest = base64::engine::general_purpose::STANDARD.encode(hasher.finalize());
        if digest != sha {
            return Err("The download was damaged. It will be tried again later.".into());
        }
        std::fs::write(&dest, out).map_err(|e| e.to_string())?;
        Ok(())
    }.await;
    match res {
        Ok(()) => {
            *FILE.lock() = Some(dest);
            core.notify(json!({ "title": "HoverDock update", "text": format!("Version {ver} is ready. It installs the next time HoverDock restarts."), "kind": "done", "sound": "chime", "actions": [{ "type": "update-install", "label": "Restart now" }] }));
            set(core, json!({ "status": "ready", "progress": 100 }))
        }
        Err(e) => set(core, json!({ "status": "error", "error": e, "checkedAt": now_ms() })),
    }
}

fn launch_installer(file: &PathBuf) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let exe = std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
        let line = format!("/c start \"\" /wait \"{}\" /S & start \"\" \"{}\"", file.display(), exe);
        return std::process::Command::new("cmd.exe").raw_arg(line).creation_flags(crate::platform::NO_WINDOW).spawn().is_ok();
    }
    #[cfg(not(windows))]
    {
        let _ = file;
        false
    }
}

pub async fn install(core: &Arc<Core>) -> Value {
    if STATE.lock()["status"].as_str() != Some("ready") {
        return json!(false);
    }
    let Some(f) = FILE.lock().take() else { return json!(false) };
    if launch_installer(&f) {
        core.quit();
        return json!(true);
    }
    json!(false)
}

pub fn start(core: &Arc<Core>) {
    *STATE.lock() = json!({ "status": "idle", "version": super::whatsnew::version(core), "available": null, "progress": 0, "error": "", "checkedAt": 0, "configured": ENABLED });
    if !ENABLED || crate::platform::package_alias().is_some() { return; }
    let c = core.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(20)).await;
        loop {
            if c.setting("autoUpdate").as_bool() != Some(false) {
                check(&c).await;
            }
            tokio::time::sleep(std::time::Duration::from_secs(EVERY)).await;
        }
    });
}

pub fn stop(_core: &Core) {
    let ready = STATE.lock()["status"].as_str() == Some("ready");
    if ready {
        if let Some(f) = FILE.lock().take() {
            launch_installer(&f);
        }
    }
}

pub async fn handle(core: &Arc<Core>, ch: &str, _args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    let out = match ch {
        "update:get" => STATE.lock().clone(),
        "update:check" => check(core).await,
        "update:install" => install(core).await,
        _ => return None,
    };
    Some(Ok(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Made with the same Node calls as scripts/sign-update.mjs, using a throwaway key.
    const KEY: &str = "cr0OJyausAT5QH6D0J4T16h2n2vVgVvXhvlZhdLOhVk=";
    const SIGNATURE: &str = "xK9vUDT1AT/zOOtJUKNrQskAy8TQBaG6nuO+qIJgLYq/HWT7HryP5DJZp0y2vdTLrWa5CYOGoFkf5bBmYj55DQ==";

    #[test]
    fn accepts_only_the_signed_release() {
        let ok = |v: &str, p: &str, h: &str, s: &str| signed_by(KEY, v, p, h, s);
        assert!(ok("4.1.0", "HoverDock-4.1-Setup.exe", "abc=", SIGNATURE));
        assert!(!ok("4.2.0", "HoverDock-4.1-Setup.exe", "abc=", SIGNATURE));
        assert!(!ok("4.1.0", "evil.exe", "abc=", SIGNATURE));
        assert!(!ok("4.1.0", "HoverDock-4.1-Setup.exe", "abd=", SIGNATURE));
        assert!(!ok("4.1.0", "HoverDock-4.1-Setup.exe", "abc=", ""));
        assert!(!signed("4.1.0", "HoverDock-4.1-Setup.exe", "abc=", SIGNATURE));
    }

    #[test]
    fn reads_the_feed() {
        let y = "version: 4.1.0\nfiles:\n  - url: a.exe\n    sha512: x==\npath: a.exe\nsignature: s==\nreleaseDate: '2026'\n";
        assert_eq!(yaml_field(y, "url").unwrap(), "a.exe");
        assert_eq!(yaml_field(y, "sha512").unwrap(), "x==");
        assert_eq!(yaml_field(y, "signature").unwrap(), "s==");
        assert_eq!(yaml_field(y, "releaseDate").unwrap(), "2026");
        assert!(newer("4.10.0", "4.9.9"));
    }
}
