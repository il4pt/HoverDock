use crate::core::Core;
use crate::store::now_ms;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const QUIET: i64 = 2 * 60 * 1000;
const MAX_STEPS: usize = 6;

#[derive(Default)]
struct Tail {
    file: Option<PathBuf>,
    offset: u64,
    rest: String,
    state: Option<Value>,
    pending: HashMap<String, usize>,
    last_line: i64,
    sent: String,
}

static T: Mutex<Option<Tail>> = Mutex::new(None);

fn short(s: &str, n: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() > n {
        format!("{}…", s.chars().take(n - 1).collect::<String>())
    } else {
        s
    }
}

fn base(p: &str) -> String {
    Path::new(p).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default()
}

fn label_for(name: &str, i: &Value) -> String {
    let s = |k: &str| i[k].as_str().unwrap_or("").to_string();
    match name {
        "Read" => Some(base(&s("file_path"))).filter(|x| !x.is_empty()).unwrap_or("a file".into()),
        "Edit" | "MultiEdit" | "Write" | "NotebookEdit" => Some(base(&if s("file_path").is_empty() { s("notebook_path") } else { s("file_path") })).filter(|x| !x.is_empty()).unwrap_or("a file".into()),
        "Bash" | "PowerShell" => short(&if s("description").is_empty() { s("command") } else { s("description") }, 48),
        "Grep" | "Glob" => short(&s("pattern"), 40),
        "WebFetch" => url::Url::parse(&s("url")).ok().and_then(|u| u.host_str().map(String::from)).unwrap_or("a page".into()),
        "WebSearch" => short(&s("query"), 40),
        "Task" | "Agent" => short(&s("description"), 40),
        _ => short(i.as_object().and_then(|o| o.values().find_map(|v| v.as_str())).unwrap_or(""), 40),
    }
}

fn diff_of(name: &str, i: &Value) -> Value {
    let mut lines: Vec<Value> = Vec::new();
    let mut add = |sign: &str, text: &str| {
        for l in text.split('\n').take(6) {
            lines.push(json!({ "t": sign, "s": l.chars().take(120).collect::<String>() }));
        }
    };
    match name {
        "Edit" => {
            add("-", i["old_string"].as_str().unwrap_or(""));
            add("+", i["new_string"].as_str().unwrap_or(""));
        }
        "MultiEdit" if i["edits"][0].is_object() => {
            add("-", i["edits"][0]["old_string"].as_str().unwrap_or(""));
            add("+", i["edits"][0]["new_string"].as_str().unwrap_or(""));
        }
        "Write" => add("+", i["content"].as_str().unwrap_or("")),
        _ => return Value::Null,
    }
    lines.truncate(10);
    let p = i["file_path"].as_str().unwrap_or("");
    json!({ "file": base(p), "path": p, "lines": lines })
}

fn text_of(c: &Value) -> String {
    match c {
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().filter(|x| x["type"].as_str() == Some("text")).filter_map(|x| x["text"].as_str()).collect::<Vec<_>>().join("\n"),
        _ => String::new(),
    }
}

fn fresh(cwd: &str) -> Value {
    let p = base(cwd);
    json!({ "project": if p.is_empty() { "Claude Code".into() } else { p }, "cwd": cwd, "steps": [], "diff": null, "bash": null, "status": "working", "prompt": "", "result": "", "started": now_ms(), "updated": now_ms() })
}

fn handle_line(t: &mut Tail, j: &Value) {
    if j["isSidechain"].as_bool() == Some(true) {
        return;
    }
    let m = &j["message"];
    if m.is_null() {
        return;
    }
    let cwd = j["cwd"].as_str().unwrap_or("");
    if j["type"].as_str() == Some("user") {
        let c = &m["content"];
        if c.as_array().map(|a| a.iter().any(|x| x["type"].as_str() == Some("tool_result"))).unwrap_or(false) {
            for r in c.as_array().unwrap() {
                if r["type"].as_str() != Some("tool_result") {
                    continue;
                }
                let Some(idx) = t.pending.remove(r["tool_use_id"].as_str().unwrap_or("")) else { continue };
                let Some(st) = t.state.as_mut() else { continue };
                let err = r["is_error"].as_bool() == Some(true);
                let step = &mut st["steps"][idx];
                if step.is_null() {
                    continue;
                }
                step["status"] = json!(if err { "failed" } else { "done" });
                let tool = step["tool"].as_str().unwrap_or("").to_string();
                if tool == "Bash" || tool == "PowerShell" {
                    let out: Vec<String> = text_of(&r["content"]).trim().split('\n').filter(|l| !l.is_empty()).map(|l| l.chars().take(110).collect()).collect();
                    let tail: Vec<String> = out[out.len().saturating_sub(4)..].to_vec();
                    let cmd = if step["cmd"].as_str().unwrap_or("").is_empty() { step["label"].clone() } else { step["cmd"].clone() };
                    st["bash"] = json!({ "cmd": cmd, "out": tail, "ok": !err });
                }
            }
            return;
        }
        let text = text_of(c).trim().to_string();
        if text.is_empty() || text.starts_with('<') {
            return;
        }
        let mut s = fresh(cwd);
        s["prompt"] = json!(short(&text, 80));
        t.state = Some(s);
        t.pending.clear();
        return;
    }
    if j["type"].as_str() != Some("assistant") {
        return;
    }
    if t.state.is_none() {
        t.state = Some(fresh(cwd));
    }
    let st = t.state.as_mut().unwrap();
    if !cwd.is_empty() {
        st["cwd"] = json!(cwd);
        st["project"] = json!(base(cwd));
    }
    for part in m["content"].as_array().cloned().unwrap_or_default() {
        if part["type"].as_str() != Some("tool_use") {
            continue;
        }
        let name = part["name"].as_str().unwrap_or("");
        let input = &part["input"];
        let step = json!({ "tool": name, "label": label_for(name, input), "status": "running", "cmd": input["command"].as_str().map(|c| short(c, 70)).unwrap_or_default() });
        let steps = st["steps"].as_array_mut().unwrap();
        steps.push(step);
        if steps.len() > MAX_STEPS {
            steps.remove(0);
            for v in t.pending.values_mut() {
                *v = v.saturating_sub(1);
            }
        }
        let idx = steps.len() - 1;
        t.pending.insert(part["id"].as_str().unwrap_or("").to_string(), idx);
        let d = diff_of(name, input);
        if !d.is_null() {
            st["diff"] = d;
        }
        st["status"] = json!("working");
    }
    if m["stop_reason"].as_str() == Some("end_turn") {
        st["status"] = json!("done");
        st["result"] = json!(short(&text_of(&m["content"]), 140));
        for s in st["steps"].as_array_mut().unwrap() {
            if s["status"].as_str() == Some("running") {
                s["status"] = json!("done");
            }
        }
    }
    st["updated"] = json!(now_ms());
}

fn read_tail(t: &mut Tail) {
    let Some(f) = t.file.clone() else { return };
    let Ok(m) = std::fs::metadata(&f) else {
        t.file = None;
        return;
    };
    let size = m.len();
    if size < t.offset {
        t.offset = 0;
        t.rest.clear();
    }
    if size == t.offset {
        return;
    }
    if t.offset == 0 && size > 262_144 {
        t.offset = size - 262_144;
        t.rest.clear();
    }
    let Ok(mut file) = std::fs::File::open(&f) else { return };
    let len = (size - t.offset).min(4 * 1024 * 1024);
    let mut buf = vec![0u8; len as usize];
    if file.seek(SeekFrom::Start(t.offset)).is_err() || file.read_exact(&mut buf).is_err() {
        return;
    }
    t.offset += len;
    let text = format!("{}{}", t.rest, String::from_utf8_lossy(&buf));
    let mut lines: Vec<String> = text.split('\n').map(String::from).collect();
    t.rest = lines.pop().unwrap_or_default();
    for l in lines {
        if !l.contains("\"message\"") {
            continue;
        }
        if let Ok(j) = serde_json::from_str::<Value>(&l) {
            handle_line(t, &j);
        }
    }
    t.last_line = now_ms();
}

fn enabled(core: &Core) -> bool {
    core.setting("agentActivity").as_bool() != Some(false) && super::claude::home().join("projects").exists()
}

fn view_of(core: &Core, t: &Tail) -> Value {
    let Some(st) = t.state.as_ref().filter(|_| enabled(core)) else { return json!({ "active": false }) };
    let idle = now_ms() - t.last_line > QUIET;
    let active = if st["status"].as_str() == Some("working") { !idle } else { now_ms() - st["updated"].as_i64().unwrap_or(0) < 5 * 60 * 1000 };
    let mut v = st.clone();
    v["active"] = json!(active);
    v["stale"] = json!(idle && st["status"].as_str() == Some("working"));
    if let Some(steps) = v["steps"].as_array_mut() {
        for s in steps {
            if let Some(o) = s.as_object_mut() {
                o.remove("cmd");
            }
        }
    }
    v
}

fn newest() -> Option<(PathBuf, i64)> {
    let mut best: Option<(PathBuf, i64)> = None;
    for d in std::fs::read_dir(super::claude::home().join("projects")).ok()?.flatten() {
        if !d.path().is_dir() {
            continue;
        }
        let Ok(rd) = std::fs::read_dir(d.path()) else { continue };
        for f in rd.flatten() {
            let p = f.path();
            if p.extension().map(|e| e != "jsonl").unwrap_or(true) {
                continue;
            }
            let t = f.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as i64).unwrap_or(0);
            if best.as_ref().map(|b| t > b.1).unwrap_or(true) {
                best = Some((p, t));
            }
        }
    }
    best
}

pub fn view(core: &Core) -> Value {
    T.lock().as_ref().map(|t| view_of(core, t)).unwrap_or(json!({ "active": false }))
}

pub fn start(core: &Arc<Core>) {
    *T.lock() = Some(Tail::default());
    let c = core.clone();
    std::thread::spawn(move || loop {
        if enabled(&c) {
            if let Some((f, t)) = newest() {
                let mut g = T.lock();
                let tail = g.as_mut().unwrap();
                if tail.file.as_ref() != Some(&f) && now_ms() - t < QUIET {
                    *tail = Tail { file: Some(f), sent: tail.sent.clone(), ..Default::default() };
                }
                read_tail(tail);
                let v = view_of(&c, tail);
                let key = v.to_string();
                if key != tail.sent {
                    tail.sent = key;
                    drop(g);
                    c.broadcast("activity", v);
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
    });
}

pub fn stop(_core: &Core) {}

pub async fn handle(core: &Arc<Core>, ch: &str, _args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    match ch {
        "activity:get" => Some(Ok(view(core))),
        _ => None,
    }
}
