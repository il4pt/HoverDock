use crate::core::Core;
use crate::store::{arg, now_ms, Store};
use once_cell::sync::OnceCell;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::sync::Arc;

static TASKS: OnceCell<Arc<Store>> = OnceCell::new();
static FOCUS: OnceCell<Arc<Store>> = OnceCell::new();
static F: Mutex<Option<Value>> = Mutex::new(None);

pub fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

fn is_date(s: &str) -> bool {
    s.len() == 10 && s.chars().enumerate().all(|(i, c)| if i == 4 || i == 7 { c == '-' } else { c.is_ascii_digit() })
}

fn clean_task(t: &Value, prev: &Value) -> Value {
    let mut out = prev.clone();
    if let Some(s) = t["title"].as_str() {
        out["title"] = json!(s.trim().chars().take(300).collect::<String>());
    }
    if let Some(s) = t["notes"].as_str() {
        out["notes"] = json!(s.chars().take(5000).collect::<String>());
    }
    if let Some(p) = t["priority"].as_i64() {
        if (0..=3).contains(&p) {
            out["priority"] = json!(p);
        }
    }
    if t.get("due").map(|d| d.is_null()).unwrap_or(false) || t["due"].as_str().map(is_date).unwrap_or(false) {
        out["due"] = t["due"].clone();
    }
    if let Some(st) = t["status"].as_str() {
        if ["todo", "doing", "done"].contains(&st) {
            if st == "done" && out["status"].as_str() != Some("done") {
                out["doneAt"] = json!(now_ms());
            }
            if st != "done" {
                out["doneAt"] = Value::Null;
            }
            out["status"] = json!(st);
        }
    }
    out
}

fn tasks_store() -> &'static Arc<Store> {
    TASKS.get().expect("tasks")
}

pub fn tasks() -> Vec<Value> {
    TASKS.get().map(|s| s.get()["tasks"].as_array().cloned().unwrap_or_default()).unwrap_or_default()
}

fn save_tasks(core: &Core) {
    let s = tasks_store();
    s.save_soon();
    let v = s.get();
    core.broadcast("tasks", json!({ "tasks": v["tasks"], "notes": v["notes"] }));
}

pub fn save_task(core: &Arc<Core>, t: &Value) -> Value {
    if !t.is_object() {
        return Value::Null;
    }
    let id = t["id"].as_str().unwrap_or("").to_string();
    let ok = tasks_store().with(|v| {
        if !v["tasks"].is_array() {
            v["tasks"] = json!([]);
        }
        let list = v["tasks"].as_array_mut().unwrap();
        if let Some(i) = list.iter().position(|x| !id.is_empty() && x["id"].as_str() == Some(&id)) {
            list[i] = clean_task(t, &list[i]);
            true
        } else {
            let mut seed = json!({ "status": "todo", "priority": 0, "due": null, "notes": "" });
            crate::store::merge(&mut seed, t);
            let created = clean_task(&seed, &json!({ "id": crate::store::new_id(), "created": now_ms(), "status": "todo", "priority": 0, "due": null, "notes": "" }));
            if created["title"].as_str().unwrap_or("").is_empty() {
                return false;
            }
            list.insert(0, created);
            true
        }
    });
    if !ok {
        return Value::Null;
    }
    save_tasks(core);
    json!(true)
}

fn cfg(core: &Core) -> Value {
    let mut c = json!({ "work": 25, "short": 5, "long": 15, "every": 4, "autoStart": true });
    crate::store::merge(&mut c, &core.setting("focus"));
    c
}

fn snapshot(core: &Core) -> Value {
    let f = F.lock().clone().unwrap_or(Value::Null);
    let now = now_ms() as f64;
    let running = f["running"].as_bool().unwrap_or(false);
    let mode = f["mode"].as_str().unwrap_or("idle").to_string();
    let remaining = if running && mode != "stopwatch" { (f["endsAt"].as_f64().unwrap_or(0.0) - now).max(0.0) } else { f["remaining"].as_f64().unwrap_or(0.0) };
    let elapsed = if mode == "stopwatch" { f["elapsed"].as_f64().unwrap_or(0.0) + if running { now - f["startedAt"].as_f64().unwrap_or(now) } else { 0.0 } } else { 0.0 };
    let day = FOCUS.get().map(|s| s.get()["history"][today()].clone()).filter(|d| d.is_object()).unwrap_or(json!({ "minutes": 0, "sessions": 0 }));
    let mut out = f.clone();
    out["remaining"] = json!(remaining);
    out["elapsed"] = json!(elapsed);
    out["today"] = day;
    out["cfg"] = cfg(core);
    out
}

fn emit(core: &Core) {
    let f = snapshot(core);
    crate::wheel::progress(core, &f);
    core.broadcast("focus", f);
}

pub fn refresh_progress(core: &Core) {
    crate::wheel::progress(core, &snapshot(core));
}

fn log_work(minutes: f64) {
    if let Some(s) = FOCUS.get() {
        let d = today();
        s.with(|v| {
            if !v["history"].is_object() {
                v["history"] = json!({});
            }
            let h = &mut v["history"][&d];
            if !h.is_object() {
                *h = json!({ "minutes": 0, "sessions": 0 });
            }
            h["minutes"] = json!(h["minutes"].as_f64().unwrap_or(0.0) + minutes);
            h["sessions"] = json!(h["sessions"].as_f64().unwrap_or(0.0) + 1.0);
        });
        s.save_soon();
    }
}

fn start_phase(core: &Core, f: &mut Value, phase: &str) {
    let c = cfg(core);
    let min = c[match phase {
        "work" => "work",
        "long" => "long",
        _ => "short",
    }]
    .as_f64()
    .unwrap_or(25.0);
    let total = min * 60000.0;
    f["phase"] = json!(phase);
    f["total"] = json!(total);
    f["remaining"] = json!(total);
    f["endsAt"] = json!(now_ms() as f64 + total);
    f["running"] = json!(true);
}

fn phase_done(core: &Arc<Core>) {
    let c = cfg(core);
    let mut g = F.lock();
    let Some(f) = g.as_mut() else { return };
    if f["mode"].as_str() == Some("countdown") {
        f["running"] = json!(false);
        f["mode"] = json!("idle");
        f["remaining"] = json!(0);
        drop(g);
        core.notify(json!({ "title": "Timer", "text": "Time is up!", "kind": "done", "sound": "chime" }));
        return emit(core);
    }
    let auto = c["autoStart"].as_bool().unwrap_or(true);
    if f["phase"].as_str() == Some("work") {
        log_work((f["total"].as_f64().unwrap_or(0.0) / 60000.0).round());
        let cycle = f["cycle"].as_i64().unwrap_or(0) + 1;
        f["cycle"] = json!(cycle);
        let every = c["every"].as_i64().unwrap_or(4).max(1);
        let next = if cycle % every == 0 { "long" } else { "break" };
        if auto {
            start_phase(core, f, next);
        } else {
            let mins = if next == "long" { c["long"].as_f64().unwrap_or(15.0) } else { c["short"].as_f64().unwrap_or(5.0) };
            f["phase"] = json!(next);
            f["running"] = json!(false);
            f["remaining"] = json!(mins * 60000.0);
            f["total"] = json!(mins * 60000.0);
        }
        drop(g);
        core.notify(json!({ "title": "Focus", "text": if next == "long" { "Great work! Time for a long break." } else { "Session done. Take a short break." }, "kind": "done", "sound": "chime" }));
    } else {
        if auto {
            start_phase(core, f, "work");
        } else {
            let mins = c["work"].as_f64().unwrap_or(25.0);
            f["phase"] = json!("work");
            f["running"] = json!(false);
            f["remaining"] = json!(mins * 60000.0);
            f["total"] = json!(mins * 60000.0);
        }
        drop(g);
        core.notify(json!({ "title": "Focus", "text": "Break is over. Back to it!", "kind": "done", "sound": "chime" }));
    }
    emit(core);
}

pub fn start_focus(core: &Arc<Core>, opts: &Value) -> Value {
    let mode = opts["mode"].as_str().filter(|m| ["pomodoro", "countdown", "stopwatch"].contains(m)).unwrap_or("pomodoro").to_string();
    let task_id = opts["taskId"].as_str().unwrap_or("").to_string();
    let task = tasks().into_iter().find(|t| !task_id.is_empty() && t["id"].as_str() == Some(&task_id));
    {
        let mut g = F.lock();
        let f = g.get_or_insert_with(idle);
        f["mode"] = json!(mode);
        f["cycle"] = json!(0);
        f["taskId"] = task.as_ref().map(|t| t["id"].clone()).unwrap_or(Value::Null);
        f["taskTitle"] = task.as_ref().map(|t| t["title"].clone()).unwrap_or(json!(""));
        f["elapsed"] = json!(0);
        match mode.as_str() {
            "pomodoro" => start_phase(core, f, "work"),
            "countdown" => {
                let min = opts["minutes"].as_f64().unwrap_or(10.0).max(0.1).min(600.0);
                f["phase"] = json!("work");
                f["total"] = json!(min * 60000.0);
                f["remaining"] = json!(min * 60000.0);
                f["endsAt"] = json!(now_ms() as f64 + min * 60000.0);
                f["running"] = json!(true);
            }
            _ => {
                f["startedAt"] = json!(now_ms());
                f["running"] = json!(true);
            }
        }
    }
    if let Some(t) = task {
        if t["status"].as_str() == Some("todo") {
            save_task(core, &json!({ "id": t["id"], "status": "doing" }));
        }
    }
    emit(core);
    snapshot(core)
}

fn idle() -> Value {
    json!({ "mode": "idle", "phase": "work", "running": false, "endsAt": 0, "remaining": 0, "total": 0, "startedAt": 0, "elapsed": 0, "cycle": 0, "taskId": null, "taskTitle": "" })
}

pub fn start(core: &Arc<Core>) {
    let _ = TASKS.set(Store::open(core.data.join("tasks.json"), json!({ "tasks": [], "notes": "" })));
    let _ = FOCUS.set(Store::open(core.data.join("focus.json"), json!({ "history": {} })));
    *F.lock() = Some(idle());
    let c = core.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
        let (running, mode, ends) = {
            let g = F.lock();
            let f = g.as_ref().cloned().unwrap_or_else(idle);
            (f["running"].as_bool().unwrap_or(false), f["mode"].as_str().unwrap_or("").to_string(), f["endsAt"].as_f64().unwrap_or(0.0))
        };
        if !running {
            continue;
        }
        if mode != "stopwatch" && now_ms() as f64 >= ends {
            phase_done(&c);
        } else {
            emit(&c);
        }
    });
}

pub fn stop(_core: &Core) {
    if let Some(s) = TASKS.get() {
        s.flush();
    }
    if let Some(s) = FOCUS.get() {
        s.flush();
    }
}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    let a0 = arg(args, 0);
    let out = match ch {
        "tasks:get" => {
            let v = tasks_store().get();
            json!({ "tasks": v["tasks"], "notes": v["notes"] })
        }
        "tasks:save" => save_task(core, &a0),
        "tasks:delete" => {
            let id = a0.as_str().unwrap_or("").to_string();
            tasks_store().with(|v| {
                if let Some(l) = v["tasks"].as_array_mut() {
                    l.retain(|x| x["id"].as_str() != Some(&id));
                }
            });
            save_tasks(core);
            Value::Null
        }
        "tasks:clearDone" => {
            tasks_store().with(|v| {
                if let Some(l) = v["tasks"].as_array_mut() {
                    l.retain(|x| x["status"].as_str() != Some("done"));
                }
            });
            save_tasks(core);
            Value::Null
        }
        "tasks:reorder" => {
            let ids: Vec<String> = a0.as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            tasks_store().with(|v| {
                let list = v["tasks"].as_array().cloned().unwrap_or_default();
                let mut out: Vec<Value> = ids.iter().filter_map(|id| list.iter().find(|t| t["id"].as_str() == Some(id)).cloned()).collect();
                out.extend(list.into_iter().filter(|t| !ids.iter().any(|id| t["id"].as_str() == Some(id))));
                v["tasks"] = Value::Array(out);
            });
            save_tasks(core);
            Value::Null
        }
        "notes:append" => {
            let line = a0.as_str().unwrap_or("").trim();
            if line.is_empty() { return Some(Err("Write a note first".into())); }
            let mut saved = false;
            tasks_store().with(|v| {
                let old = v["notes"].as_str().unwrap_or("");
                let next = if old.is_empty() { line.to_owned() } else { format!("{old}\n{line}") };
                if next.chars().count() <= 50000 {
                    v["notes"] = json!(next);
                    saved = true;
                }
            });
            if !saved { return Some(Err("Notes are full. Make space in Tasks.".into())); }
            save_tasks(core);
            Value::Null
        }
        "notes:save" => {
            let text: String = a0.as_str().unwrap_or("").chars().take(50000).collect();
            tasks_store().with(|v| v["notes"] = json!(text));
            save_tasks(core);
            Value::Null
        }
        "focus:get" => snapshot(core),
        "focus:start" => start_focus(core, &a0),
        "focus:pause" => {
            {
                let mut g = F.lock();
                if let Some(f) = g.as_mut() {
                    if f["running"].as_bool() == Some(true) {
                        let now = now_ms() as f64;
                        if f["mode"].as_str() == Some("stopwatch") {
                            f["elapsed"] = json!(f["elapsed"].as_f64().unwrap_or(0.0) + now - f["startedAt"].as_f64().unwrap_or(now));
                        } else {
                            f["remaining"] = json!((f["endsAt"].as_f64().unwrap_or(0.0) - now).max(0.0));
                        }
                        f["running"] = json!(false);
                    }
                }
            }
            emit(core);
            snapshot(core)
        }
        "focus:resume" => {
            {
                let mut g = F.lock();
                if let Some(f) = g.as_mut() {
                    if f["running"].as_bool() != Some(true) && f["mode"].as_str() != Some("idle") {
                        let now = now_ms() as f64;
                        if f["mode"].as_str() == Some("stopwatch") {
                            f["startedAt"] = json!(now);
                        } else {
                            f["endsAt"] = json!(now + f["remaining"].as_f64().unwrap_or(0.0));
                        }
                        f["running"] = json!(true);
                    }
                }
            }
            emit(core);
            snapshot(core)
        }
        "focus:stop" => {
            {
                let mut g = F.lock();
                if let Some(f) = g.as_mut() {
                    let total = f["total"].as_f64().unwrap_or(0.0);
                    if f["mode"].as_str() == Some("pomodoro") && f["phase"].as_str() == Some("work") && total > 0.0 {
                        let left = if f["running"].as_bool() == Some(true) { f["endsAt"].as_f64().unwrap_or(0.0) - now_ms() as f64 } else { f["remaining"].as_f64().unwrap_or(0.0) };
                        let done = ((total - left) / 60000.0).floor();
                        if done >= 1.0 {
                            log_work(done);
                        }
                    }
                    for (k, v) in [("mode", json!("idle")), ("running", json!(false)), ("remaining", json!(0)), ("elapsed", json!(0)), ("taskId", Value::Null), ("taskTitle", json!(""))] {
                        f[k] = v;
                    }
                }
            }
            emit(core);
            snapshot(core)
        }
        "focus:skip" => {
            let pomo = F.lock().as_ref().map(|f| f["mode"].as_str() == Some("pomodoro")).unwrap_or(false);
            if pomo {
                if let Some(f) = F.lock().as_mut() {
                    f["endsAt"] = json!(now_ms());
                    f["running"] = json!(true);
                }
                phase_done(core);
            }
            snapshot(core)
        }
        _ => return None,
    };
    Some(Ok(out))
}
