//! Settings export and import.
//!
//! A backup holds settings, commands, tasks, pinned apps, focus history and the prompter text.
//! API keys, calendar links, clipboard history, shelf files and clips are never part of it.
use crate::core::Core;
use crate::store::{now_ms, read_json, write_json};
use serde_json::{json, Map, Value};
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tauri_plugin_dialog::DialogExt;

const FILES: [&str; 5] = ["config.json", "tasks.json", "launcher.json", "focus.json", "prompter.json"];
const PENDING: &str = "restore.json";
const KIND: &str = "hoverdock-backup";

fn collect(dir: &Path, version: &str) -> Value {
    let mut files = Map::new();
    for name in FILES {
        if let Some(mut v) = read_json(&dir.join(name)) {
            if name == "config.json" {
                // The pictures themselves are not in the backup.
                for k in ["theme", "island"] {
                    if v["settings"][k].is_object() {
                        v["settings"][k]["image"] = json!(false);
                    }
                }
            }
            files.insert(name.into(), v);
        }
    }
    json!({ "kind": KIND, "version": version, "at": now_ms(), "files": files })
}

fn check(v: &Value) -> Result<(), String> {
    let files = v["files"].as_object().filter(|_| v["kind"] == KIND).ok_or("This is not a HoverDock backup")?;
    if !v["files"]["config.json"]["settings"].is_object() || files.iter().any(|(k, v)| !FILES.contains(&k.as_str()) || !v.is_object()) {
        return Err("This backup is damaged".into());
    }
    Ok(())
}

/// Puts an imported backup in place. Runs before any store is opened.
pub fn apply_pending(dir: &Path) {
    let p = dir.join(PENDING);
    let Some(v) = read_json(&p) else { return };
    let _ = std::fs::remove_file(&p);
    if check(&v).is_err() {
        return;
    }
    let old = dir.join("before-restore");
    let _ = std::fs::create_dir_all(&old);
    for name in FILES {
        let _ = std::fs::copy(dir.join(name), old.join(name));
        if let Some(f) = v["files"].get(name) {
            let _ = write_json(&dir.join(name), f);
        }
    }
}

pub fn start(_core: &Arc<Core>) {}

pub fn stop(_core: &Core) {}

fn export(core: &Arc<Core>) -> Result<Value, String> {
    let day = chrono::Local::now().format("%Y-%m-%d");
    let Some(f) = core.app.dialog().file().set_title("Export settings").set_file_name(format!("HoverDock-{day}.hdbackup")).add_filter("HoverDock backup", &["hdbackup"]).blocking_save_file() else { return Ok(Value::Null) };
    let path = f.into_path().map_err(|e| e.to_string())?;
    core.save_config();
    write_json(&path, &collect(&core.data, &super::whatsnew::version(core))).map_err(|e| e.to_string())?;
    Ok(json!(path.file_name().unwrap_or_default().to_string_lossy()))
}

fn import(core: &Arc<Core>) -> Result<Value, String> {
    let Some(f) = core.app.dialog().file().set_title("Import settings").add_filter("HoverDock backup", &["hdbackup"]).blocking_pick_file() else { return Ok(Value::Null) };
    let path = f.into_path().map_err(|e| e.to_string())?;
    if std::fs::metadata(&path).map(|m| m.len()).unwrap_or(u64::MAX) > 20 * 1024 * 1024 {
        return Err("This backup is damaged".into());
    }
    let v = read_json(&path).ok_or("This is not a HoverDock backup")?;
    check(&v)?;
    write_json(&core.data.join(PENDING), &v).map_err(|e| e.to_string())?;
    Ok(json!(true))
}

pub async fn handle(core: &Arc<Core>, ch: &str, _args: &[Value], label: &str) -> Option<Result<Value, String>> {
    if label != "menu" {
        return None;
    }
    let c = core.clone();
    match ch {
        "backup:export" => Some(tokio::task::spawn_blocking(move || export(&c)).await.unwrap_or_else(|e| Err(e.to_string()))),
        "backup:import" => Some(tokio::task::spawn_blocking(move || import(&c)).await.unwrap_or_else(|e| Err(e.to_string()))),
        "backup:restart" => {
            core.quitting.store(true, Ordering::SeqCst);
            super::stop_all(core);
            core.app.restart()
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_keeps_secrets_out() {
        let dir = std::env::temp_dir().join(format!("hd-backup-{}", crate::store::new_id()));
        let put = |n: &str, v: Value| write_json(&dir.join(n), &v).unwrap();
        put("config.json", json!({ "settings": { "volume": 0.2, "theme": { "image": true } }, "commands": [] }));
        put("tasks.json", json!({ "tasks": [{ "title": "Ship" }], "notes": "" }));
        put("voice.json", json!({ "keys": { "openai": "secret" } }));
        put("clipboard.json", json!({ "items": ["secret"] }));
        let b = collect(&dir, "4.1.0");
        assert!(check(&b).is_ok());
        assert!(!b.to_string().contains("secret"));
        assert_eq!(b["files"]["config.json"]["settings"]["theme"]["image"], false);

        put("config.json", json!({ "settings": { "volume": 0.9 } }));
        put(PENDING, b);
        apply_pending(&dir);
        assert_eq!(read_json(&dir.join("config.json")).unwrap()["settings"]["volume"], 0.2);
        assert_eq!(read_json(&dir.join("before-restore/config.json")).unwrap()["settings"]["volume"], 0.9);
        assert!(!dir.join(PENDING).exists());
        assert_eq!(read_json(&dir.join("voice.json")).unwrap()["keys"]["openai"], "secret");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn rejects_other_files() {
        assert!(check(&json!({ "files": { "config.json": { "settings": {} } } })).is_err());
        assert!(check(&json!({ "kind": KIND, "files": { "config.json": { "settings": {} }, "../x": {} } })).is_err());
        assert!(check(&json!({ "kind": KIND, "files": {} })).is_err());
    }
}
