//! Remaining Claude and Codex limits.
//!
//! Claude Code passes its limits to the status line command, so HoverDock can sit in front of the
//! user's own status line and keep a copy. Codex writes them to its local session files.
use crate::core::Core;
use crate::store::{now_ms, read_json, write_json};
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

pub const FLAG: &str = "--hd-statusline";
static LAST: Mutex<Value> = Mutex::new(Value::Null);

fn file() -> PathBuf {
    crate::config::data_dir().join("quota.json")
}

fn window(w: &Value, used: &str, now: i64) -> Value {
    let Some(pct) = w[used].as_f64() else { return Value::Null };
    let reset = w["resets_at"].as_i64().map(|s| s * 1000).unwrap_or(0);
    // The window has rolled over since the last reading.
    if reset > 0 && reset <= now {
        return json!({ "used": 0, "reset": 0 });
    }
    json!({ "used": pct.clamp(0.0, 100.0).round(), "reset": reset })
}

fn claude(raw: &Value, now: i64) -> Value {
    let l = &raw["limits"];
    let (five, week) = (window(&l["five_hour"], "used_percentage", now), window(&l["seven_day"], "used_percentage", now));
    if five.is_null() && week.is_null() {
        return Value::Null;
    }
    json!({ "short": five, "long": week, "at": raw["at"] })
}

fn codex_line(v: &Value, now: i64) -> Option<Value> {
    let l = &v["payload"]["rate_limits"];
    if !l["primary"].is_object() && !l["secondary"].is_object() {
        return None;
    }
    let at = v["timestamp"].as_str().and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()).map(|d| d.timestamp_millis()).unwrap_or(now);
    let read = |w: &Value| {
        let mut w = w.clone();
        // Older versions wrote the time that is left instead of a date.
        if let (true, Some(s)) = (w["resets_at"].is_null(), w["resets_in_seconds"].as_i64()) {
            w["resets_at"] = json!(at / 1000 + s);
        }
        (window(&w, "used_percent", now), w["window_minutes"].as_i64().unwrap_or(0))
    };
    let mut out = json!({ "short": null, "long": null, "at": at });
    for (view, minutes) in [read(&l["primary"]), read(&l["secondary"])] {
        if !view.is_null() {
            out[if minutes > 1440 { "long" } else { "short" }] = view;
        }
    }
    Some(out)
}

fn codex(now: i64) -> Value {
    let Some(root) = dirs::home_dir().map(|h| h.join(".codex/sessions")) else { return Value::Null };
    let mut files = vec![];
    for back in 0..7 {
        let day = (chrono::Local::now() - chrono::Duration::days(back)).format("%Y/%m/%d").to_string();
        let Ok(dir) = root.join(day).read_dir() else { continue };
        files.extend(dir.flatten().filter(|e| e.path().extension().is_some_and(|x| x == "jsonl")).filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))));
    }
    files.sort_by_key(|f| std::cmp::Reverse(f.0));
    for (_, path) in files.into_iter().take(4) {
        let Ok(mut f) = std::fs::File::open(path) else { continue };
        let size = f.metadata().map(|m| m.len()).unwrap_or(0);
        let mut buf = vec![];
        if f.seek(SeekFrom::Start(size.saturating_sub(262_144))).is_err() || f.take(262_144).read_to_end(&mut buf).is_err() {
            continue;
        }
        let found = buf.split(|b| *b == b'\n').rev().filter(|l| l.windows(13).any(|w| w == b"\"rate_limits\"")).find_map(|l| codex_line(&serde_json::from_slice(l).ok()?, now));
        if let Some(v) = found {
            return v;
        }
    }
    Value::Null
}

fn scan() -> Value {
    let now = now_ms();
    json!({ "claude": claude(&read_json(&file()).unwrap_or(Value::Null), now), "codex": codex(now) })
}

pub fn start(core: &Arc<Core>) {
    let core = core.clone();
    std::thread::spawn(move || {
        while crate::sys::running() {
            let v = scan();
            let changed = std::mem::replace(&mut *LAST.lock(), v.clone()) != v;
            if changed {
                core.broadcast("quota", v);
            }
            for _ in 0..20 {
                if !crate::sys::running() {
                    return;
                }
                std::thread::sleep(Duration::from_secs(1));
            }
        }
    });
}

pub fn stop(_core: &Core) {}

pub async fn handle(_core: &Arc<Core>, ch: &str, _args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    (ch == "quota:get").then(|| Ok(LAST.lock().clone()))
}

fn summary(limits: &Value) -> String {
    let part = |k: &str, name: &str| limits[k]["used_percentage"].as_f64().map(|p| format!("{name} {p:.0}%"));
    [part("five_hour", "5h"), part("seven_day", "7d")].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// The shell Claude Code itself would use for a status line command.
fn shell(command: &str) -> std::process::Command {
    if cfg!(windows) {
        let git = |v: &str, rest: &str| std::env::var(v).ok().map(|p| PathBuf::from(p).join(rest));
        let bash = [std::env::var("CLAUDE_CODE_GIT_BASH_PATH").ok().map(PathBuf::from), git("ProgramFiles", "Git/bin/bash.exe"), git("LOCALAPPDATA", "Programs/Git/bin/bash.exe")];
        if let Some(b) = bash.into_iter().flatten().find(|p| p.is_file()) {
            let mut c = crate::platform::hidden(&b.to_string_lossy());
            c.args(["-c", command]);
            return c;
        }
        let mut c = crate::platform::hidden("powershell.exe");
        c.args(["-NoProfile", "-Command", command]);
        return c;
    }
    let mut c = crate::platform::hidden("sh");
    c.args(["-c", command]);
    c
}

/// Entry point of the status line process: keep the limits, then run the user's own status line.
pub fn client() {
    let mut raw = vec![];
    let _ = std::io::stdin().take(4 * 1024 * 1024).read_to_end(&mut raw);
    let limits = serde_json::from_slice::<Value>(&raw).map(|v| v["rate_limits"].clone()).unwrap_or(Value::Null);
    if limits.is_object() && read_json(&file()).map(|o| o["limits"] != limits).unwrap_or(true) {
        let _ = write_json(&file(), &json!({ "limits": limits, "at": now_ms() }));
    }
    let own = read_json(&super::claude::statusline_file()).and_then(|v| v["command"].as_str().map(String::from)).filter(|c| !c.trim().is_empty() && !c.contains(FLAG));
    let Some(command) = own else {
        println!("{}", summary(&limits));
        return;
    };
    let Ok(mut child) = shell(&command).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() else { return };
    if let Some(mut i) = child.stdin.take() {
        std::thread::spawn(move || i.write_all(&raw));
    }
    if let Ok(out) = child.wait_with_output() {
        let _ = std::io::stdout().write_all(&out.stdout);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_claude_limits() {
        let raw = json!({ "limits": { "five_hour": { "used_percentage": 41.6, "resets_at": 2000 }, "seven_day": { "used_percentage": 9, "resets_at": 10 } }, "at": 5 });
        let v = claude(&raw, 1_000_000);
        assert_eq!(v["short"], json!({ "used": 42.0, "reset": 2_000_000 }));
        assert_eq!(v["long"], json!({ "used": 0, "reset": 0 }));
        assert!(claude(&Value::Null, 0).is_null());
        assert_eq!(summary(&raw["limits"]), "5h 42% · 7d 9%");
    }

    #[test]
    fn reads_codex_limits() {
        let line = json!({ "timestamp": "2026-01-01T00:00:00Z", "payload": { "type": "token_count", "rate_limits": {
            "primary": { "used_percent": 12.0, "window_minutes": 300, "resets_in_seconds": 60 },
            "secondary": { "used_percent": 80.0, "window_minutes": 10080, "resets_at": 1_767_300_000 } } } });
        let v = codex_line(&line, 1_767_225_600_000).unwrap();
        assert_eq!(v["short"], json!({ "used": 12.0, "reset": 1_767_225_660_000i64 }));
        assert_eq!(v["long"]["used"], json!(80.0));
        assert!(codex_line(&json!({ "payload": { "rate_limits": null } }), 0).is_none());
    }
}
