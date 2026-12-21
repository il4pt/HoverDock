use super::{approval, quota};
use crate::core::Core;
use crate::store::{arg, now_ms};
use chrono::TimeZone;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;

/// Every command HoverDock adds to Claude Code carries a flag with this prefix.
const MARK: &str = "--hd-";
const DAY: i64 = 86_400_000;

struct Entry {
    t: i64,
    model: String,
    input: u64,
    output: u64,
    cache_write: u64,
    cache_read: u64,
    session: String,
}

#[derive(Default)]
struct Usage {
    cursors: HashMap<PathBuf, (u64, String)>,
    entries: HashMap<String, Entry>,
    sessions: HashMap<PathBuf, (String, i64)>,
}

static USAGE: Mutex<Option<Usage>> = Mutex::new(None);
static WATCHERS: AtomicI32 = AtomicI32::new(0);

pub fn home() -> PathBuf {
    dirs::home_dir().unwrap_or_default().join(".claude")
}

fn settings_path() -> PathBuf {
    home().join("settings.json")
}

fn parse_time(s: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(s).ok().map(|d| d.timestamp_millis())
}

fn day_key(t: i64) -> String {
    chrono::Local.timestamp_millis_opt(t).single().map(|d| d.format("%Y-%m-%d").to_string()).unwrap_or_default()
}

fn read_new(u: &mut Usage, file: &Path, size: u64, mtime: i64) {
    let cur = u.cursors.get(file).cloned().filter(|c| c.0 <= size).unwrap_or((0, String::new()));
    if cur.0 == size {
        return;
    }
    let Ok(mut f) = std::fs::File::open(file) else { return };
    let len = (size - cur.0).min(8 * 1024 * 1024);
    let mut buf = vec![0u8; len as usize];
    if f.seek(SeekFrom::Start(cur.0)).is_err() || f.read_exact(&mut buf).is_err() {
        return;
    }
    let text = format!("{}{}", cur.1, String::from_utf8_lossy(&buf));
    let mut lines: Vec<&str> = text.split('\n').collect();
    let rest = lines.pop().unwrap_or("").to_string();
    for line in lines {
        if !line.contains("\"usage\"") {
            if line.contains("\"cwd\"") {
                if let Ok(j) = serde_json::from_str::<Value>(line) {
                    if let Some(c) = j["cwd"].as_str() {
                        u.sessions.insert(file.to_path_buf(), (c.to_string(), j["timestamp"].as_str().and_then(parse_time).unwrap_or(mtime)));
                    }
                }
            }
            continue;
        }
        let Ok(j) = serde_json::from_str::<Value>(line) else { continue };
        let m = &j["message"];
        if j["type"].as_str() != Some("assistant") || !m["usage"].is_object() {
            continue;
        }
        let Some(t) = j["timestamp"].as_str().and_then(parse_time) else { continue };
        let us = &m["usage"];
        let key = format!("{}:{}", m["id"].as_str().unwrap_or(""), j["requestId"].as_str().unwrap_or(""));
        u.entries.insert(key, Entry {
            t,
            model: m["model"].as_str().unwrap_or("unknown").to_string(),
            input: us["input_tokens"].as_u64().unwrap_or(0),
            output: us["output_tokens"].as_u64().unwrap_or(0),
            cache_write: us["cache_creation_input_tokens"].as_u64().unwrap_or(0),
            cache_read: us["cache_read_input_tokens"].as_u64().unwrap_or(0),
            session: j["sessionId"].as_str().map(String::from).unwrap_or_else(|| file.to_string_lossy().to_string()),
        });
        if let Some(c) = j["cwd"].as_str() {
            u.sessions.insert(file.to_path_buf(), (c.to_string(), t));
        }
    }
    u.cursors.insert(file.to_path_buf(), (cur.0 + len, rest));
}

fn scan() -> Value {
    let since = now_ms() - 8 * DAY;
    let Ok(dirs) = std::fs::read_dir(home().join("projects")) else { return json!({ "available": false }) };
    let mut g = USAGE.lock();
    let u = g.get_or_insert_with(Usage::default);
    for d in dirs.flatten().filter(|d| d.path().is_dir()) {
        let Ok(files) = std::fs::read_dir(d.path()) else { continue };
        for f in files.flatten() {
            let p = f.path();
            if p.extension().map(|e| e != "jsonl").unwrap_or(true) {
                continue;
            }
            let Ok(m) = f.metadata() else { continue };
            let mt = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as i64).unwrap_or(0);
            if mt < since {
                continue;
            }
            read_new(u, &p, m.len(), mt);
        }
    }
    u.entries.retain(|_, e| e.t >= since);
    let now = now_ms();
    let today_key = day_key(now);
    let blank = || json!({ "input": 0, "output": 0, "cacheWrite": 0, "cacheRead": 0, "messages": 0, "total": 0 });
    let (mut today, mut window) = (blank(), blank());
    let mut days: BTreeMap<String, u64> = BTreeMap::new();
    for i in 0..7 {
        days.insert(day_key(now - i * DAY), 0);
    }
    let mut models: HashMap<String, u64> = HashMap::new();
    let mut sess: HashSet<String> = HashSet::new();
    let add = |acc: &mut Value, e: &Entry| {
        for (k, v) in [("input", e.input), ("output", e.output), ("cacheWrite", e.cache_write), ("cacheRead", e.cache_read)] {
            acc[k] = json!(acc[k].as_u64().unwrap_or(0) + v);
        }
        acc["messages"] = json!(acc["messages"].as_u64().unwrap_or(0) + 1);
        acc["total"] = json!(acc["total"].as_u64().unwrap_or(0) + e.input + e.output + e.cache_write + e.cache_read);
    };
    for e in u.entries.values() {
        let k = day_key(e.t);
        let tot = e.input + e.output + e.cache_write + e.cache_read;
        if let Some(d) = days.get_mut(&k) {
            *d += tot;
        }
        if k == today_key {
            add(&mut today, e);
            sess.insert(e.session.clone());
            *models.entry(e.model.clone()).or_default() += tot;
        }
        if now - e.t <= 5 * 3600 * 1000 {
            add(&mut window, e);
        }
    }
    today["sessions"] = json!(sess.len());
    let mut active: Vec<String> = u.sessions.values().filter(|s| now - s.1 < 3 * 60 * 1000).map(|s| Path::new(&s.0).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default()).collect();
    active.sort();
    active.dedup();
    let mut ms: Vec<(String, u64)> = models.into_iter().collect();
    ms.sort_by(|a, b| b.1.cmp(&a.1));
    json!({
        "available": true, "today": today, "window": window,
        "week": days.iter().map(|(d, t)| json!({ "date": d, "total": t })).collect::<Vec<_>>(),
        "models": ms.iter().map(|(m, t)| json!({ "model": m, "total": t })).collect::<Vec<_>>(),
        "active": active, "at": now
    })
}

/// Where the user's own status line waits while HoverDock's is in place.
pub fn statusline_file() -> PathBuf {
    home().join("hoverdock-statusline.json")
}

fn exe_command(event: &str) -> String {
    flag_command(&format!("--hd-event {event}"))
}

fn flag_command(flags: &str) -> String {
    // A packaged app is reachable from outside only through its alias.
    let exe = crate::platform::package_alias().unwrap_or_else(|| std::env::var("APPIMAGE").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default())).replace('\\', "/");
    format!("\"{exe}\" {flags}")
}

fn read_settings() -> Result<Value, String> {
    let p = settings_path();
    if !p.exists() {
        return Ok(json!({}));
    }
    crate::store::read_json(&p).ok_or_else(|| "Could not read ~/.claude/settings.json".to_string())
}

fn approving(s: &Value) -> bool {
    s["hooks"]["PermissionRequest"].to_string().contains(approval::FLAG)
}

fn counting(s: &Value) -> bool {
    s["statusLine"]["command"].as_str().unwrap_or("").contains(quota::FLAG)
}

/// Applies a change to ~/.claude/settings.json, and writes it only when something changed.
fn edit_settings(change: impl FnOnce(&mut Value)) -> Result<(), String> {
    let before = read_settings()?;
    let mut s = before.clone();
    change(&mut s);
    if s == before { Ok(()) } else { write_settings(&s) }
}

fn set_approval(s: &mut Value, on: bool) {
    let mut l = strip_ours(&s["hooks"]["PermissionRequest"]);
    if on {
        l.push(json!({ "hooks": [{ "type": "command", "command": flag_command(approval::FLAG), "timeout": approval::HOOK_TIMEOUT }] }));
    }
    if !s["hooks"].is_object() {
        s["hooks"] = json!({});
    }
    let hooks = s["hooks"].as_object_mut().unwrap();
    if l.is_empty() {
        hooks.remove("PermissionRequest");
    } else {
        hooks.insert("PermissionRequest".into(), Value::Array(l));
    }
    if hooks.is_empty() {
        s.as_object_mut().unwrap().remove("hooks");
    }
}

/// Puts HoverDock in front of the status line. `own` is the user's own line, if there is one.
fn wrap_statusline(s: &mut Value) -> Option<Value> {
    let own = s["statusLine"].is_object().then(|| s["statusLine"].clone()).filter(|_| !counting(s));
    let mut line = if s["statusLine"].is_object() { s["statusLine"].clone() } else { json!({ "type": "command" }) };
    line["command"] = json!(flag_command(quota::FLAG));
    s["statusLine"] = line;
    own
}

fn unwrap_statusline(s: &mut Value, own: Option<Value>) {
    if !counting(s) {
        return;
    }
    match own.filter(|v| v["command"].is_string()) {
        Some(v) => s["statusLine"] = v,
        None => {
            s.as_object_mut().unwrap().remove("statusLine");
        }
    }
}

fn set_statusline(on: bool) -> Result<(), String> {
    if on {
        let mut s = read_settings()?;
        if !s["statusLine"].is_null() && s["statusLine"]["type"] != "command" {
            return Err("This status line type is not supported".into());
        }
        if counting(&s) {
            return Ok(());
        }
        // The user's line is saved first, because the wrapper needs it once the settings change.
        match wrap_statusline(&mut s) {
            Some(own) => crate::store::write_json(&statusline_file(), &own).map_err(|e| e.to_string())?,
            None => {
                let _ = std::fs::remove_file(statusline_file());
            }
        }
        write_settings(&s)
    } else {
        edit_settings(|v| unwrap_statusline(v, crate::store::read_json(&statusline_file())))?;
        let _ = std::fs::remove_file(statusline_file());
        Ok(())
    }
}

fn hooks_view(error: Option<String>) -> Value {
    let s = read_settings().unwrap_or_default();
    json!({ "installed": installed(), "approval": approving(&s), "limits": counting(&s), "path": settings_path().to_string_lossy(), "error": error })
}

fn installed() -> bool {
    read_settings().map(|s| ["Stop", "Notification"].iter().all(|ev| s["hooks"][ev].to_string().contains(MARK))).unwrap_or(false)
}

fn strip_ours(list: &Value) -> Vec<Value> {
    list.as_array().cloned().unwrap_or_default().into_iter().filter_map(|mut m| {
        let hooks: Vec<Value> = m["hooks"].as_array().cloned().unwrap_or_default().into_iter().filter(|h| !h["command"].as_str().unwrap_or("").contains(MARK)).collect();
        if hooks.is_empty() {
            return None;
        }
        m["hooks"] = Value::Array(hooks);
        Some(m)
    }).collect()
}

fn write_settings(s: &Value) -> Result<(), String> {
    let p = settings_path();
    let _ = std::fs::create_dir_all(home());
    if p.exists() {
        let _ = std::fs::copy(&p, home().join("settings.json.hoverdock-backup"));
    }
    std::fs::write(&p, serde_json::to_string_pretty(s).unwrap_or_default()).map_err(|e| e.to_string())
}

fn install_hooks() -> Result<(), String> {
    let mut s = read_settings()?;
    if !s["hooks"].is_object() {
        s["hooks"] = json!({});
    }
    for (ev, name) in [("Stop", "claude-stop"), ("Notification", "claude-notify")] {
        let mut l = strip_ours(&s["hooks"][ev]);
        l.push(json!({ "hooks": [{ "type": "command", "command": exe_command(name) }] }));
        s["hooks"][ev] = Value::Array(l);
    }
    write_settings(&s)
}

fn remove_hooks() -> Result<bool, String> {
    let mut s = read_settings()?;
    let mut changed = false;
    if let Some(h) = s["hooks"].as_object_mut() {
        for ev in ["Stop", "Notification"] {
            if let Some(cur) = h.get(ev).cloned() {
                let left = strip_ours(&cur);
                if Value::Array(left.clone()) != cur {
                    changed = true;
                }
                if left.is_empty() {
                    h.remove(ev);
                } else {
                    h.insert(ev.into(), Value::Array(left));
                }
            }
        }
        if h.is_empty() {
            s.as_object_mut().unwrap().remove("hooks");
        }
    }
    if changed {
        write_settings(&s)?;
    }
    Ok(changed)
}

pub fn uninstall_hooks() {
    let _ = remove_hooks();
    let _ = edit_settings(|s| set_approval(s, false));
    let _ = set_statusline(false);
}

/// Keeps every command pointing at this copy of HoverDock after a move or an update.
pub fn repoint_hooks() {
    let Ok(s) = read_settings() else { return };
    if installed() && !s["hooks"].to_string().contains(&exe_command("claude-stop").replace('"', "\\\"")) {
        let _ = install_hooks();
    }
    let _ = edit_settings(|s| {
        if approving(s) {
            set_approval(s, true);
        }
        if counting(s) {
            wrap_statusline(s);
        }
    });
}

pub fn start(_core: &Arc<Core>) {
    if !cfg!(debug_assertions) || std::env::var_os("HD_USER_DATA").is_none() {
        std::thread::spawn(repoint_hooks);
    }
}

pub fn stop(_core: &Core) {
    WATCHERS.store(0, Ordering::SeqCst);
}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    let out = match ch {
        "claude:hooks" => hooks_view(None),
        "claude:installHooks" => hooks_view(install_hooks().err()),
        "claude:removeHooks" => hooks_view(remove_hooks().err()),
        "claude:approval" => {
            let on = arg(args, 0) == true;
            hooks_view(edit_settings(|s| set_approval(s, on)).err())
        }
        "claude:limits" => hooks_view(set_statusline(arg(args, 0) == true).err()),
        "claude:usage" => tokio::task::spawn_blocking(scan).await.unwrap_or(json!({ "available": false })),
        "claude:watch" => {
            let on = arg(args, 0).as_bool().unwrap_or(false);
            let before = WATCHERS.load(Ordering::SeqCst);
            let n = (before + if on { 1 } else { -1 }).max(0);
            WATCHERS.store(n, Ordering::SeqCst);
            if before == 0 && n > 0 {
                let c = core.clone();
                std::thread::spawn(move || {
                    while WATCHERS.load(Ordering::SeqCst) > 0 {
                        c.broadcast("claude", scan());
                        std::thread::sleep(std::time::Duration::from_secs(15));
                    }
                });
            }
            Value::Null
        }
        _ => return None,
    };
    Some(Ok(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approval_hook_leaves_other_hooks_alone() {
        let own = json!({ "hooks": { "PermissionRequest": [{ "matcher": "Bash", "hooks": [{ "type": "command", "command": "mine.sh" }] }] } });
        let mut s = own.clone();
        set_approval(&mut s, true);
        set_approval(&mut s, true);
        assert!(approving(&s));
        assert_eq!(s["hooks"]["PermissionRequest"].as_array().unwrap().len(), 2);
        set_approval(&mut s, false);
        assert_eq!(s, own);
        let mut empty = json!({ "model": "x" });
        set_approval(&mut empty, true);
        set_approval(&mut empty, false);
        assert_eq!(empty, json!({ "model": "x" }));
    }

    #[test]
    fn status_line_comes_back() {
        let own = json!({ "statusLine": { "type": "command", "command": "bash line.sh", "padding": 2 } });
        let mut s = own.clone();
        let kept = wrap_statusline(&mut s);
        assert!(counting(&s));
        assert_eq!(s["statusLine"]["padding"], 2);
        assert!(wrap_statusline(&mut s).is_none(), "wrapping twice must not lose the original");
        unwrap_statusline(&mut s, kept);
        assert_eq!(s, own);
        let mut none = json!({});
        assert!(wrap_statusline(&mut none).is_none());
        unwrap_statusline(&mut none, None);
        assert_eq!(none, json!({}));
    }
}
