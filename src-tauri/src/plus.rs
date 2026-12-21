use crate::core::Core;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
pub static LEAN: AtomicBool = AtomicBool::new(false);
pub static RING: AtomicBool = AtomicBool::new(false);
pub static RELEASE: AtomicBool = AtomicBool::new(false);
pub static GAME: AtomicBool = AtomicBool::new(false);
pub static HISTORY: Mutex<Vec<Value>> = Mutex::new(Vec::new());
static STATUS: Mutex<Value> = Mutex::new(Value::Null);
pub fn remember(n: &Value) {
    let mut h = HISTORY.lock();
    h.insert(0,json!({"title":n["title"],"text":n["text"].as_str().unwrap_or("").chars().take(240).collect::<String>(),"at":n["at"],"kind":n["kind"],"raw":n["raw"]}));
    h.truncate(60)
}

use crate::{
    features::{launcher, recorder, shelf},
    platform,
    store::now_ms,
};
use std::{
    collections::BTreeMap,
    io::{Read, Seek, SeekFrom},
    path::Path,
    time::Duration,
};
fn downloads() -> BTreeMap<String, u64> {
    let mut out = BTreeMap::new();
    if let Some(dir) = dirs::download_dir().and_then(|p| p.read_dir().ok()) {
        for e in dir.flatten() {
            let p = e.path();
            if matches!(
                p.extension().and_then(|s| s.to_str()),
                Some("part" | "crdownload" | "download")
            ) {
                if let Ok(m) = e.metadata() {
                    if m.modified()
                        .ok()
                        .and_then(|t| t.elapsed().ok())
                        .is_some_and(|t| t.as_secs() < 3600)
                    {
                        out.insert(
                            p.file_stem()
                                .unwrap_or_default()
                                .to_string_lossy()
                                .to_string(),
                            m.len(),
                        );
                    }
                }
            }
            if out.len() >= 12 {
                break;
            }
        }
    }
    out
}
fn codex() -> Option<Value> {
    let dir = dirs::home_dir()?
        .join(".codex/sessions")
        .join(chrono::Local::now().format("%Y/%m/%d").to_string());
    let f = dir
        .read_dir()
        .ok()?
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|s| s == "jsonl"))
        .max_by_key(|e| e.metadata().ok().and_then(|m| m.modified().ok()))?;
    let mut file = std::fs::File::open(f.path()).ok()?;
    let size = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(size.saturating_sub(98304)))
        .ok()?;
    let mut b = vec![];
    file.take(98304).read_to_end(&mut b).ok()?;
    for l in b.split(|&x| x == 10).rev() {
        if let Ok(v) = serde_json::from_slice::<Value>(l) {
            let k = v["payload"]["type"].as_str().unwrap_or_default();
            if matches!(
                k,
                "task_started" | "task_complete" | "turn_aborted" | "token_count" | "agent_message"
            ) {
                return Some(
                    json!({"state":match k{"task_complete"=>"Finished","turn_aborted"=>"Stopped",_=>"Working"},"at":v["timestamp"]}),
                );
            }
        }
    }
    None
}
fn git(c: &Core) -> String {
    let dir = c.work_dir();
    let path = dir.to_string_lossy();
    platform::run(
        "git",
        &[
            "--no-optional-locks",
            "-C",
            &path,
            "-c",
            "core.fsmonitor=false",
            "status",
            "--short",
            "--branch",
            "-uno",
        ],
        4,
    )
    .filter(|r| r.0 == 0)
    .map(|r| {
        let mut lines = r.1.lines();
        let branch = lines.next().unwrap_or("").trim_start_matches("# ");
        format!("{branch} · {} changed", lines.count())
    })
    .unwrap_or_else(|| "No Git repository in work folder".into())
}
fn notice(c: &Core, title: &str, text: &str) {
    c.notify(json!({"title":title,"text":text,"kind":"done","quiet":true}))
}
pub fn start(c: &Arc<Core>) {
    #[cfg(windows)]
    {
        let c = c.clone();
        std::thread::spawn(move || crate::desktop::track(&c));
    }
    let c = c.clone();
    std::thread::spawn(move || {
        let mut old = json!({});
        let mut last = BTreeMap::<String, u64>::new();
        let mut tick = 0u64;
        let mut warned = std::collections::HashSet::new();
        let mut check = std::time::Instant::now();
        while crate::sys::running() {
            let mut v = json!({});
            let slow = c.setting_b("gameEco") && GAME.load(Ordering::Relaxed);
            #[cfg(any(windows, target_os = "macos"))]
            {
                #[cfg(windows)]
                use crate::desktop::*;
                #[cfg(target_os = "macos")]
                use crate::sys::mac::power;
                if c.setting_b("powerAlerts") {
                    if let Some((pct, ac)) = power() {
                        v["power"] = json!({"pct":pct,"ac":ac});
                        if (!old["power"].is_null() && old["power"]["ac"] != ac)
                            || (!ac
                                && pct <= 20
                                && old["power"]["pct"].as_u64().unwrap_or(101) > 20)
                        {
                            notice(
                                &c,
                                if ac {
                                    "Plugged in"
                                } else if pct <= 20 {
                                    "Low battery"
                                } else {
                                    "On battery"
                                },
                                &format!("{pct}%"),
                            )
                        }
                    }
                }
                #[cfg(windows)]
                if c.setting_b("micWatch") {
                    let rows = audio(true, &Value::Null).unwrap_or(json!([]));
                    let mic = rows
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter_map(|r| r["name"].as_str())
                        .collect::<Vec<_>>()
                        .join(", ");
                    if !mic.is_empty() && old["mic"] != mic {
                        notice(&c, "Microphone", &mic)
                    }
                    v["mic"] = json!(mic);
                }
                if c.setting_b("btWatch") {
                    v["bt"] = old["bt"].clone();
                    if tick % 5 == 0 || v["bt"].is_null() {
                        #[cfg(target_os = "macos")]
                        let found = crate::sys::mac::bluetooth();
                        #[cfg(windows)]
                        let found = bluetooth().ok();
                        if let Some(list) = found {
                            if let Some(prev) = old["bt"].as_array() {
                                for dev in &list {
                                    if !prev.iter().any(|s| {
                                        s.as_str().unwrap_or("").split(" · ").next()
                                            == dev.split(" · ").next()
                                    }) {
                                        notice(&c, "Bluetooth connected", dev)
                                    }
                                }
                            }
                            v["bt"] = json!(list)
                        } else {
                            v["bt"] = json!(["Bluetooth unavailable"])
                        }
                    }
                }
            }
            if c.setting_b("downloadWatch") {
                let next = downloads();
                let elapsed = check.elapsed().as_secs_f64().max(1.);
                check = std::time::Instant::now();
                let mut rows = vec![];
                for (name, size) in &next {
                    let speed = (size.saturating_sub(*last.get(name).unwrap_or(size)) as f64
                        / elapsed) as u64;
                    rows.push(json!({"name":name,"bytes":size,"speed":speed}));
                    if !last.contains_key(name) {
                        notice(&c, "Downloading", name)
                    }
                }
                for k in last.keys() {
                    if !next.contains_key(k)
                        && dirs::download_dir().is_some_and(|p| p.join(k).is_file())
                    {
                        notice(&c, "Download complete", k)
                    }
                }
                last = next;
                v["downloads"] = json!(rows)
            } else {
                last.clear()
            }
            if c.setting_b("devWatch") {
                v["git"] = if tick % 8 == 0 || old["git"].is_null() {
                    json!(git(&c))
                } else {
                    old["git"].clone()
                };
                v["codex"] = json!(codex());
                let claude = crate::features::activity::view(&c);
                if claude["active"] == true {
                    v["claude"] = claude["status"].clone()
                }
                if old["codex"]["state"] == "Working" && v["codex"]["state"] == "Finished" {
                    notice(&c, "Codex", "Task finished")
                }
            }
            if let Some(events) = c.setting("agenda").as_array() {
                v["meeting"] = events
                    .iter()
                    .filter(|e| e["at"].as_i64().unwrap_or(0) > now_ms())
                    .min_by_key(|e| e["at"].as_i64())
                    .cloned()
                    .unwrap_or(Value::Null);
                if let Some(next) = crate::features::calendar::next() {
                    if v["meeting"].is_null() || next["at"].as_i64() < v["meeting"]["at"].as_i64() {
                        v["meeting"] = next;
                    }
                }
                for e in events.iter().take(100) {
                    if let Some(at) = e["at"].as_i64() {
                        if (0..=300000).contains(&(at - now_ms()))
                            && warned.insert((at, e["name"].as_str().unwrap_or("").to_owned()))
                        {
                            notice(&c, "Upcoming", e["name"].as_str().unwrap_or("Meeting"))
                        }
                    }
                }
                warned.retain(|(at, _)| *at >= now_ms());
            }
            if old != v {
                *STATUS.lock() = v.clone();
                c.broadcast("plus:status", v.clone());
                old = v
            }
            tick += 1;
            std::thread::sleep(Duration::from_secs(if slow { 10 } else { 2 }));
        }
    });
}
fn conversion(mode: &str) -> Option<(&'static str, Vec<&'static str>)> {
    Some(match mode {
        "webp" => ("webp", vec!["-frames:v", "1", "-quality", "85"]),
        "resize" => (
            "png",
            vec![
                "-frames:v",
                "1",
                "-vf",
                "scale=1280:1280:force_original_aspect_ratio=decrease",
            ],
        ),
        "mp3" => ("mp3", vec!["-vn", "-b:a", "192k"]),
        "compress" => (
            "mp4",
            vec![
                "-c:v",
                "libx264",
                "-crf",
                "28",
                "-preset",
                "fast",
                "-c:a",
                "aac",
                "-movflags",
                "+faststart",
            ],
        ),
        "zip" => ("zip", vec![]),
        _ => return None,
    })
}
fn convert(c: &Arc<Core>, a: &Value) -> Result<Value, String> {
    let item = shelf::find(a["id"].as_str().unwrap_or("")).ok_or("Select a shelf file")?;
    if !Path::new(item["path"].as_str().ok_or("Missing file")?).exists() {
        return Err("Missing file".into());
    }
    let (ext, args) = conversion(a["mode"].as_str().unwrap_or("")).ok_or("Unknown conversion")?;
    let path = Path::new(item["path"].as_str().unwrap_or_default());
    if !path.is_absolute() {
        return Err("Invalid shelf path".into());
    }
    let parent = path.parent().ok_or("No parent")?;
    let dest = parent.join(format!(
        "{}-hover-{}.{ext}",
        path.file_stem().unwrap_or_default().to_string_lossy(),
        rand::random::<u32>()
    ));
    let mut cmd = if ext == "zip" {
        let mut cmd = platform::hidden(if cfg!(windows) { "tar.exe" } else { "tar" });
        cmd.arg("-a")
            .arg("-cf")
            .arg(&dest)
            .arg("-C")
            .arg(parent)
            .arg("--")
            .arg(path.file_name().unwrap());
        cmd
    } else {
        if !path.is_file() {
            return Err("Select a media file".into());
        }
        let mut cmd = platform::hidden(&recorder::ffmpeg(c).to_string_lossy());
        cmd.args([
            "-nostdin",
            "-v",
            "error",
            "-n",
            "-protocol_whitelist",
            "file",
            "-threads",
            "2",
            "-i",
        ])
        .arg(&path)
        .args(args)
        .args(["-threads", "2"])
        .arg(&dest);
        cmd
    };
    if dest.exists() {
        return Err("Output already exists".into());
    }
    let ok = cmd
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map_err(|e| e.to_string())?
        .success();
    if !ok {
        let _ = std::fs::remove_file(&dest);
        return Err("Conversion failed. Check input format and codec.".into());
    }
    shelf::add(c, vec![dest.to_string_lossy().to_string()]);
    Ok(json!(dest.file_name().unwrap().to_string_lossy()))
}
static CONVERT: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
pub async fn workspace(c: &Arc<Core>, name: &str) -> Result<Value, String> {
    let defaults = match name {
        "Gaming" => "Discord, Steam",
        "Development" if cfg!(target_os = "macos") => "Visual Studio Code, Terminal",
        "Development" => "Visual Studio Code, Windows Terminal, Git Bash",
        "Study" => "Spotify",
        "Streaming" => "OBS Studio",
        _ => return Err("Unknown workspace".into()),
    };
    let apps = c.setting("workspaceApps");
    let mut missing = vec![];
    for q in apps[name]
        .as_str()
        .unwrap_or(defaults)
        .split(',')
        .map(str::trim)
        .filter(|q| !q.is_empty())
        .take(8)
    {
        let mut ok = false;
        if q.len() >= 2 {
            if let Some((n, t)) = launcher::find_app(q).await {
                if n.to_lowercase().starts_with(&q.to_lowercase()) {
                    ok = launcher::launch_entry(c, &n, &t)
                }
            }
        }
        if !ok {
            missing.push(q)
        }
    }
    match name {
        "Study" => {
            crate::features::productivity::start_focus(c, &json!({"mode":"pomodoro"}));
            c.show_menu(Some("tasks".into()))
        }
        "Development" => c.show_menu(Some("dev".into())),
        "Gaming" => c.update_settings(json!({"gameEco":true})),
        "Streaming" => c.update_settings(json!({"streamQuiet":true})),
        _ => {}
    }
    let message = if missing.is_empty() {
        format!("{name} started")
    } else {
        format!("Could not launch {}", missing.join(", "))
    };
    notice(c, name, &message);
    Ok(json!(message))
}
pub async fn handle(c: &Arc<Core>, ch: &str, a: Value, label: &str) -> Result<Value, String> {
    if !matches!(label, "menu" | "island" | "wheel" | "strip") {
        return Err("Unavailable".into());
    }
    match ch {
        "plus:status" => Ok(STATUS.lock().clone()),
        "plus:history" => Ok(json!(*HISTORY.lock())),
        "plus:clear" => {
            HISTORY.lock().clear();
            Ok(Value::Null)
        }
        #[cfg(any(windows, target_os = "macos"))]
        "plus:foreground" => Ok(json!(crate::wheel::FOREGROUND.lock().clone())),
        #[cfg(windows)]
        "plus:windows" => tokio::task::spawn_blocking(|| crate::desktop::window_list(true)).await.map_err(|e| e.to_string()),
        #[cfg(windows)]
        "plus:window" => crate::desktop::window(&a),
        #[cfg(windows)]
        "plus:desktop" => {
            crate::desktop::desktop(a == true);
            Ok(Value::Null)
        }
        #[cfg(windows)]
        "plus:mic" if label == "menu" && a["mute"].is_boolean() => {
            crate::desktop::audio(true, &a).map_err(|e| e.to_string())
        }
        #[cfg(windows)]
        "plus:audio" => crate::desktop::audio(false, &a).map_err(|e| e.to_string()),
        #[cfg(target_os = "macos")]
        "plus:windows" => tokio::task::spawn_blocking(crate::sys::mac::window_list).await.map_err(|e| e.to_string())?,
        #[cfg(target_os = "macos")]
        "plus:window" => tokio::task::spawn_blocking(move || crate::sys::mac::window(&a)).await.map_err(|e| e.to_string())?,
        #[cfg(target_os = "macos")]
        "plus:desktop" => {
            let _ = tokio::task::spawn_blocking(move || crate::sys::mac::desktop(a == true)).await;
            Ok(Value::Null)
        }
        #[cfg(target_os = "macos")]
        "plus:mic" if label == "menu" && a["mute"].is_boolean() => {
            tokio::task::spawn_blocking(move || crate::sys::mac::mute_mic(a["mute"] == true)).await.map_err(|e| e.to_string())?
        }
        "plus:convert" if label == "menu" => {
            let _guard = CONVERT
                .try_lock()
                .map_err(|_| "Conversion already running")?;
            let core = c.clone();
            let r = tokio::task::spawn_blocking(move || convert(&core, &a))
                .await
                .map_err(|e| e.to_string())?;
            notice(
                c,
                "File tools",
                match &r {
                    Ok(_) => "Conversion finished",
                    Err(e) => e,
                },
            );
            r
        }
        "plus:lyrics" if c.setting_b("liveLyrics") => {
            let m = crate::sys::MEDIA.lock().clone();
            let t = m["title"]
                .as_str()
                .filter(|x| !x.is_empty())
                .ok_or("No track")?;
            let artist = m["artist"].as_str().unwrap_or("");
            let mut response = reqwest::Client::builder()
                .timeout(Duration::from_secs(7))
                .user_agent("HoverDock/4.0")
                .build()
                .map_err(|e| e.to_string())?
                .get("https://lrclib.net/api/get")
                .query(&[("track_name", t), ("artist_name", artist)])
                .send()
                .await
                .map_err(|e| e.to_string())?
                .error_for_status()
                .map_err(|e| e.to_string())?;
            let mut bytes = vec![];
            while let Some(b) = response.chunk().await.map_err(|e| e.to_string())? {
                if bytes.len() + b.len() > 262144 {
                    return Err("Response too large".into());
                }
                bytes.extend_from_slice(&b)
            }
            let v: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            Ok(json!({"key":m["key"],"lrc":v["syncedLyrics"],"plain":v["plainLyrics"],"instrumental":v["instrumental"]}))
        }
        "plus:workspace" if label == "menu" || label == "wheel" => {
            workspace(c, a.as_str().unwrap_or("")).await
        }
        "plus:command" if label == "menu" || label == "wheel" => {
            let cfg = c.state_view();
            let cmd = cfg["commands"]
                .as_array()
                .and_then(|l| l.iter().find(|v| v["id"] == a && !a.is_null()))
                .ok_or("Unknown command")?;
            c.run_command(cmd);
            Ok(Value::Null)
        }
        _ => Err("Unknown module".into()),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conversion_modes() {
        assert!(conversion("../../").is_none());
        assert_eq!(conversion("mp3").unwrap().0, "mp3");
        assert!(conversion("compress").unwrap().1.contains(&"libx264"))
    }
    #[test]
    fn history_bound() {
        for i in 0..75 {
            remember(&json!({"title":i,"text":"a".repeat(600)}))
        }
        let h = HISTORY.lock();
        assert_eq!(h.len(), 60);
        assert_eq!(h[0]["title"], 74);
        assert_eq!(h[0]["text"].as_str().unwrap().len(), 240);
    }
}
