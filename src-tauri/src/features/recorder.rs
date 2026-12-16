use crate::core::Core;
use crate::store::{arg, arg_s, new_id, now_ms, Store};
use once_cell::sync::OnceCell;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tauri::Manager;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

const SEG: f64 = 2.0;

struct Encoder {
    id: &'static str,
    name: &'static str,
    vf: Option<&'static str>,
}

const ENCODERS: [Encoder; 5] = [
    Encoder { id: "nvenc", name: "NVIDIA NVENC", vf: None },
    Encoder { id: "amf", name: "AMD AMF", vf: None },
    Encoder { id: "qsv", name: "Intel Quick Sync", vf: Some("hwmap=derive_device=qsv,format=qsv") },
    Encoder { id: "mf", name: "Windows (Media Foundation)", vf: Some("hwdownload,format=bgra,format=nv12") },
    Encoder { id: "x264", name: "Processor (x264)", vf: Some("hwdownload,format=bgra,format=yuv420p") },
];

fn enc_args(id: &str, q: usize) -> Vec<String> {
    let pick = |a: [i32; 3]| a[q.min(2)].to_string();
    let v: Vec<String> = match id {
        "nvenc" => vec!["-c:v", "h264_nvenc", "-preset", "p4", "-tune", "hq", "-rc", "vbr", "-cq", &pick([19, 23, 28]), "-b:v", "0", "-maxrate", "60M", "-bufsize", "120M", "-bf", "0"].into_iter().map(String::from).collect(),
        "amf" => vec!["-c:v", "h264_amf", "-quality", "balanced", "-rc", "cqp", "-qp_i", &pick([20, 24, 28]), "-qp_p", &pick([22, 26, 30]), "-bf", "0"].into_iter().map(String::from).collect(),
        "qsv" => vec!["-c:v", "h264_qsv", "-preset", "faster", "-global_quality", &pick([20, 24, 28]), "-look_ahead", "0"].into_iter().map(String::from).collect(),
        "mf" => vec!["-c:v", "h264_mf", "-hw_encoding", "1", "-rate_control", "quality", "-quality", &pick([85, 65, 45])].into_iter().map(String::from).collect(),
        _ => vec!["-c:v", "libx264", "-preset", "veryfast", "-crf", &pick([20, 23, 27]), "-tune", "zerolatency"].into_iter().map(String::from).collect(),
    };
    v
}

struct Engine {
    ff: Child,
    audio: Option<Child>,
    dir: PathBuf,
    t0: i64,
    encoder: &'static str,
    audio_label: String,
    stopping: bool,
}

static STORE: OnceCell<Arc<Store>> = OnceCell::new();
static ENGINE: Mutex<Option<Engine>> = Mutex::new(None);
static RECORDING: Mutex<Option<(f64, i64)>> = Mutex::new(None);
static LAST_ERROR: Mutex<String> = Mutex::new(String::new());
static BUSY: AtomicBool = AtomicBool::new(false);
static REGISTERED: Mutex<Vec<(String, &'static str)>> = Mutex::new(Vec::new());

pub fn ffmpeg(core: &Core) -> PathBuf {
    let name = if cfg!(windows) { "ffmpeg.exe" } else { "ffmpeg" };
    let mut tries = Vec::new();
    if let Ok(r) = core.app.path().resource_dir() {
        tries.push(r.join("bin").join(name));
    }
    tries.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../bin").join(name));
    tries.into_iter().find(|p| p.exists()).unwrap_or_else(|| PathBuf::from(name))
}

fn cfg(core: &Core) -> Value {
    let mut c = json!({ "replay": false, "replaySeconds": 30, "fps": 60, "quality": "balanced", "systemAudio": true, "mic": "", "hotkeyClip": "Alt+F10", "hotkeyRecord": "Alt+F9", "folder": "", "cursor": true, "encoder": null });
    crate::store::merge(&mut c, &core.setting("recorder"));
    c
}

fn set_cfg(core: &Core, patch: Value) {
    let mut c = cfg(core);
    crate::store::merge(&mut c, &patch);
    core.update_settings(json!({ "recorder": c }));
}

fn folder(core: &Core) -> PathBuf {
    let f = cfg(core)["folder"].as_str().unwrap_or("").to_string();
    let dir = if !f.is_empty() && Path::new(&f).is_absolute() { PathBuf::from(f) } else { dirs::video_dir().unwrap_or_else(|| dirs::home_dir().unwrap_or_default()).join("HoverDock") };
    let _ = std::fs::create_dir_all(&dir);
    let _ = core.app.asset_protocol_scope().allow_directory(&dir, true);
    dir
}

fn run_ff(core: &Core, args: &[String], timeout: u64) -> (bool, String) {
    let exe = ffmpeg(core);
    let mut a = vec!["-hide_banner".to_string()];
    a.extend(args.iter().cloned());
    let refs: Vec<&str> = a.iter().map(|s| s.as_str()).collect();
    match crate::platform::run(&exe.to_string_lossy(), &refs, timeout) {
        Some((code, out, err)) => (code == 0, if err.is_empty() { out } else { err }),
        None => (false, String::new()),
    }
}

fn quality(core: &Core) -> usize {
    match cfg(core)["quality"].as_str() {
        Some("high") => 0,
        Some("small") => 2,
        _ => 1,
    }
}

fn view(core: &Core) -> Value {
    let c = cfg(core);
    let g = ENGINE.lock();
    let enc_name = g.as_ref().map(|e| e.encoder).or_else(|| ENCODERS.iter().find(|e| Some(e.id) == c["encoder"].as_str()).map(|e| e.name));
    json!({
        "available": cfg!(windows) && ffmpeg(core).exists(), "supported": cfg!(windows), "running": g.is_some(),
        "replay": c["replay"], "replaySeconds": c["replaySeconds"],
        "recording": RECORDING.lock().map(|r| json!({ "at": r.1 })),
        "encoder": enc_name, "audio": g.as_ref().map(|e| json!(e.audio_label)).unwrap_or(Value::Null),
        "error": LAST_ERROR.lock().clone(), "busy": BUSY.load(Ordering::SeqCst), "folder": folder(core).to_string_lossy(), "settings": c
    })
}

fn publish(core: &Core) {
    core.broadcast("rec", view(core));
}

fn pick_encoder(core: &Core) -> &'static Encoder {
    let c = cfg(core);
    if let Some(e) = ENCODERS.iter().find(|e| Some(e.id) == c["encoder"].as_str()) {
        return e;
    }
    for e in ENCODERS.iter() {
        let mut args: Vec<String> = ["-loglevel", "error", "-f", "lavfi", "-i", "ddagrab=output_idx=0:framerate=10", "-frames:v", "5"].iter().map(|s| s.to_string()).collect();
        if let Some(vf) = e.vf {
            args.push("-vf".into());
            args.push(vf.into());
        }
        args.extend(enc_args(e.id, 1));
        args.extend(["-f", "null", "-"].iter().map(|s| s.to_string()));
        if run_ff(core, &args, 20).0 {
            set_cfg(core, json!({ "encoder": e.id }));
            return e;
        }
    }
    &ENCODERS[4]
}

fn start_audio(core: &Core) -> Option<(Child, u32, u32, u32, bool)> {
    let script = super::power::helper(core, "audio.ps1")?;
    let cs_src = super::power::helper(core, "audio.cs")?;
    let src = core.data.join("hd-audio.cs");
    let code = std::fs::read_to_string(&cs_src).ok()?;
    if std::fs::read_to_string(&src).ok().as_deref() != Some(code.as_str()) {
        std::fs::write(&src, code).ok()?;
    }
    let dll = core.data.join("hd-audio.dll");
    let mut p = crate::platform::hidden("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&script)
        .arg("-Source").arg(&src).arg("-Dll").arg(&dll).arg("-ParentPid").arg(std::process::id().to_string())
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().ok()?;
    let mut err = p.stderr.take()?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut acc = String::new();
        let mut buf = [0u8; 512];
        while let Ok(n) = err.read(&mut buf) {
            if n == 0 {
                break;
            }
            acc.push_str(&String::from_utf8_lossy(&buf[..n]));
            if let Some(i) = acc.find("FORMAT ") {
                let f: Vec<&str> = acc[i + 7..].split_whitespace().take(4).collect();
                if f.len() == 4 {
                    let _ = tx.send(Some((f[0].parse().unwrap_or(48000), f[1].parse().unwrap_or(2), f[2].parse().unwrap_or(32), f[3] == "float")));
                    break;
                }
            }
            if acc.contains("ERROR") {
                let _ = tx.send(None);
                break;
            }
        }
        let mut sink = [0u8; 512];
        while let Ok(n) = err.read(&mut sink) {
            if n == 0 {
                break;
            }
        }
    });
    match rx.recv_timeout(Duration::from_secs(15)) {
        Ok(Some((rate, ch, bits, float))) => Some((p, rate, ch, bits, float)),
        _ => {
            let _ = p.kill();
            None
        }
    }
}

fn tmp_root() -> PathBuf {
    std::env::temp_dir().join("hoverdock-rec")
}

fn start_engine(core: &Arc<Core>) -> Result<(), String> {
    if ENGINE.lock().is_some() {
        return Ok(());
    }
    let exe = ffmpeg(core);
    if !exe.exists() {
        return Err("The recorder component is missing. Reinstall HoverDock.".into());
    }
    let c = cfg(core);
    let enc = pick_encoder(core);
    let dir = tmp_root().join(now_ms().to_string());
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut audio = if c["systemAudio"].as_bool() == Some(true) { start_audio(core) } else { None };
    let fps = if c["fps"].as_i64() == Some(30) { 30 } else { 60 };
    let mut args: Vec<String> = vec!["-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i"].into_iter().map(String::from).collect();
    args.push(format!("ddagrab=output_idx=0:framerate={fps}:draw_mouse={}", if c["cursor"].as_bool() == Some(true) { 1 } else { 0 }));
    let mut inputs: Vec<usize> = Vec::new();
    if let Some((_, rate, ch, bits, float)) = audio.as_ref() {
        let fmt = if *float { if *bits == 64 { "f64le".to_string() } else { "f32le".to_string() } } else { format!("s{bits}le") };
        args.extend(["-thread_queue_size", "4096", "-f", &fmt, "-ar", &rate.to_string(), "-ac", &ch.to_string(), "-i", "pipe:0"].iter().map(|s| s.to_string()));
        inputs.push(inputs.len() + 1);
    }
    let mic = c["mic"].as_str().unwrap_or("").to_string();
    if !mic.is_empty() {
        args.extend(["-thread_queue_size", "4096", "-f", "dshow", "-audio_buffer_size", "50", "-i"].iter().map(|s| s.to_string()));
        args.push(format!("audio={mic}"));
        inputs.push(inputs.len() + 1);
    }
    let mut filters = Vec::new();
    if let Some(vf) = enc.vf {
        filters.push(format!("[0:v]{vf}[v]"));
    }
    if inputs.len() == 2 {
        filters.push(format!("[{}:a][{}:a]amix=inputs=2:duration=first:dropout_transition=0:normalize=0,aresample=48000[a]", inputs[0], inputs[1]));
    } else if inputs.len() == 1 {
        filters.push(format!("[{}:a]aresample=48000:async=1[a]", inputs[0]));
    }
    if !filters.is_empty() {
        args.push("-filter_complex".into());
        args.push(filters.join(";"));
    }
    args.push("-map".into());
    args.push(if enc.vf.is_some() { "[v]".into() } else { "0:v".into() });
    if !inputs.is_empty() {
        args.extend(["-map", "[a]", "-c:a", "aac", "-b:a", "160k", "-ac", "2"].iter().map(|s| s.to_string()));
    }
    args.extend(enc_args(enc.id, quality(core)));
    args.extend(["-g".to_string(), (fps as f64 * SEG).to_string(), "-force_key_frames".into(), format!("expr:gte(t,n_forced*{SEG})")]);
    args.extend(["-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-color_range", "tv", "-f", "segment", "-segment_time"].iter().map(|s| s.to_string()));
    args.push(SEG.to_string());
    args.extend(["-segment_format", "mpegts", "-segment_list"].iter().map(|s| s.to_string()));
    args.push(dir.join("list.csv").to_string_lossy().to_string());
    args.extend(["-segment_list_type", "csv", "-segment_list_flags", "+live"].iter().map(|s| s.to_string()));
    args.push(dir.join("seg%06d.ts").to_string_lossy().to_string());
    let mut cmd = crate::platform::hidden(&exe.to_string_lossy());
    cmd.args(&args).stdout(Stdio::null()).stderr(Stdio::piped());
    match audio.as_mut().and_then(|a| a.0.stdout.take()) {
        Some(out) => cmd.stdin(Stdio::from(out)),
        None => cmd.stdin(Stdio::null()),
    };
    let mut ff = cmd.spawn().map_err(|e| e.to_string())?;
    let label = match (audio.is_some(), !mic.is_empty()) {
        (true, true) => "system + mic",
        (true, false) => "system",
        (false, true) => "mic",
        _ => "none",
    }.to_string();
    let err = ff.stderr.take();
    *ENGINE.lock() = Some(Engine { ff, audio: audio.map(|a| a.0), dir: dir.clone(), t0: now_ms() + 250, encoder: enc.name, audio_label: label, stopping: false });
    LAST_ERROR.lock().clear();
    let c2 = core.clone();
    std::thread::spawn(move || {
        let mut tail = String::new();
        if let Some(e) = err {
            for l in BufReader::new(e).lines().map_while(Result::ok) {
                tail = l;
            }
        }
        let (stopping, dir) = {
            let mut g = ENGINE.lock();
            let mine = g.as_ref().map(|e| e.dir == dir).unwrap_or(false);
            if !mine {
                return;
            }
            let mut e = g.take().unwrap();
            if let Some(mut a) = e.audio.take() {
                let _ = a.kill();
            }
            let _ = e.ff.wait();
            (e.stopping, e.dir)
        };
        let was = RECORDING.lock().take().is_some();
        if !stopping {
            let msg: String = if tail.trim().is_empty() { "FFmpeg stopped".into() } else { tail.trim().chars().take(240).collect() };
            *LAST_ERROR.lock() = msg.clone();
            let l = msg.to_lowercase();
            if ["encoder", "codec", "nvenc", "amf", "qsv", "mf"].iter().any(|k| l.contains(k)) {
                set_cfg(&c2, json!({ "encoder": null }));
            }
            c2.notify(json!({ "title": "Recorder", "text": if was { "Recording stopped unexpectedly".to_string() } else { format!("Instant Replay stopped: {msg}") }, "kind": "error" }));
        }
        std::thread::sleep(Duration::from_millis(1500));
        let _ = std::fs::remove_dir_all(dir);
        publish(&c2);
    });
    let c3 = core.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(10));
        let alive = ENGINE.lock().as_ref().map(|e| e.dir == dir_of_current()).unwrap_or(false);
        if !alive {
            break;
        }
        sweep(&c3);
    });
    publish(core);
    Ok(())
}

fn dir_of_current() -> PathBuf {
    ENGINE.lock().as_ref().map(|e| e.dir.clone()).unwrap_or_default()
}

fn stop_engine() {
    let mut g = ENGINE.lock();
    if let Some(e) = g.as_mut() {
        e.stopping = true;
        let _ = e.ff.kill();
        if let Some(a) = e.audio.as_mut() {
            let _ = a.kill();
        }
    }
}

struct Seg {
    file: String,
    end: f64,
    open: bool,
}

fn segments(dir: &Path) -> Vec<Seg> {
    let mut listed: Vec<Seg> = std::fs::read_to_string(dir.join("list.csv")).unwrap_or_default().lines().filter(|l| !l.trim().is_empty()).filter_map(|l| {
        let p: Vec<&str> = l.split(',').collect();
        Some(Seg { file: p.first()?.to_string(), end: p.get(2)?.parse().ok()?, open: false })
    }).collect();
    let mut files: Vec<String> = std::fs::read_dir(dir).map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|f| f.starts_with("seg") && f.ends_with(".ts")).collect()).unwrap_or_default();
    files.sort();
    let open = files.into_iter().filter(|f| !listed.iter().any(|s| &s.file == f)).last();
    let last = listed.last().map(|s| s.end).unwrap_or(0.0);
    if let Some(f) = open {
        listed.push(Seg { file: f, end: f64::INFINITY.max(last), open: true });
    }
    listed
}

fn stream_now() -> f64 {
    ENGINE.lock().as_ref().map(|e| (now_ms() - e.t0) as f64 / 1000.0).unwrap_or(0.0)
}

fn sweep(core: &Core) {
    let dir = dir_of_current();
    let c = cfg(core);
    let keep = if c["replay"].as_bool() == Some(true) { c["replaySeconds"].as_f64().unwrap_or(30.0) + 6.0 } else { 6.0 };
    let keep_from = RECORDING.lock().map(|r| r.0).unwrap_or(f64::INFINITY).min(stream_now() - keep);
    for s in segments(&dir) {
        if !s.open && s.end < keep_from {
            let _ = std::fs::remove_file(dir.join(&s.file));
        }
    }
}

fn stamp() -> String {
    chrono::Local::now().format("%Y-%m-%d %H-%M-%S").to_string()
}

fn save(core: &Core, dir: &Path, from: f64, kind: &str) -> Result<Value, String> {
    let segs: Vec<Seg> = segments(dir).into_iter().filter(|s| s.end > from && std::fs::metadata(dir.join(&s.file)).map(|m| m.len() > 4096).unwrap_or(false)).collect();
    if segs.is_empty() {
        return Err("Nothing recorded yet".into());
    }
    let list = dir.join(format!("join-{}.txt", now_ms()));
    std::fs::write(&list, segs.iter().map(|s| format!("file '{}'", s.file)).collect::<Vec<_>>().join("\n")).map_err(|e| e.to_string())?;
    let name = format!("HoverDock {} {}.mp4", if kind == "clip" { "Clip" } else { "Recording" }, stamp());
    let out = folder(core).join(&name);
    let (ok, text) = run_ff(core, &["-loglevel", "error", "-y", "-f", "concat", "-safe", "0", "-i", &list.to_string_lossy(), "-map", "0", "-c", "copy", "-movflags", "+faststart", &out.to_string_lossy()].iter().map(|s| s.to_string()).collect::<Vec<_>>(), 600);
    let _ = std::fs::remove_file(&list);
    if !ok || !out.exists() {
        return Err(format!("Could not save the video: {}", text.trim().lines().last().unwrap_or("")));
    }
    Ok(add_clip(core, &out, kind))
}

fn add_clip(core: &Core, file: &Path, kind: &str) -> Value {
    let id = new_id();
    let thumbs = core.data.join("clip-thumbs");
    let _ = std::fs::create_dir_all(&thumbs);
    let _ = core.app.asset_protocol_scope().allow_directory(&thumbs, true);
    let thumb = thumbs.join(format!("{id}.jpg"));
    let (_, info) = run_ff(core, &["-i".to_string(), file.to_string_lossy().to_string()], 15);
    let duration = info.split("Duration: ").nth(1).and_then(|r| r.split(',').next()).map(|t| t.split(':').filter_map(|x| x.trim().parse::<f64>().ok()).fold(0.0, |a, x| a * 60.0 + x)).unwrap_or(0.0);
    let res: Option<(u32, u32)> = info.split(", ").find_map(|p| {
        let p = p.split_whitespace().next()?;
        let (w, h) = p.split_once('x')?;
        Some((w.parse().ok()?, h.parse().ok()?)).filter(|(w, h): &(u32, u32)| *w >= 100 && *h >= 100)
    });
    let _ = run_ff(core, &["-loglevel", "error", "-y", "-ss", &(duration / 2.0).min(1.0).to_string(), "-i", &file.to_string_lossy(), "-frames:v", "1", "-vf", "scale=480:-2", "-q:v", "4", &thumb.to_string_lossy()].iter().map(|s| s.to_string()).collect::<Vec<_>>(), 15);
    let clip = json!({
        "id": id, "kind": kind, "file": file.to_string_lossy(), "name": file.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default(), "created": now_ms(), "duration": duration,
        "size": std::fs::metadata(file).map(|m| m.len()).unwrap_or(0), "width": res.map(|r| r.0), "height": res.map(|r| r.1), "thumb": if thumb.exists() { json!(thumb.to_string_lossy()) } else { Value::Null }
    });
    STORE.get().unwrap().with(|v| {
        if !v["clips"].is_array() {
            v["clips"] = json!([]);
        }
        v["clips"].as_array_mut().unwrap().insert(0, clip.clone());
    });
    persist(core);
    clip
}

fn asset_url(p: &str) -> String {
    let enc: String = url::form_urlencoded::byte_serialize(p.as_bytes()).collect::<String>().replace('+', "%20");
    if cfg!(windows) {
        format!("http://asset.localhost/{enc}")
    } else {
        format!("asset://localhost/{enc}")
    }
}

fn list_clips() -> Value {
    let clips = STORE.get().map(|s| s.get()["clips"].as_array().cloned().unwrap_or_default()).unwrap_or_default();
    Value::Array(clips.into_iter().filter(|c| Path::new(c["file"].as_str().unwrap_or("")).exists()).map(|mut c| {
        let f = c["file"].as_str().unwrap_or("").to_string();
        c["url"] = json!(asset_url(&f));
        c["thumbUrl"] = c["thumb"].as_str().filter(|t| Path::new(t).exists()).map(|t| json!(asset_url(t))).unwrap_or(Value::Null);
        c
    }).collect())
}

fn persist(core: &Core) {
    if let Some(s) = STORE.get() {
        s.save_soon();
    }
    core.broadcast("rec:list", list_clips());
}

fn clip_saved(core: &Core, clip: &Value) {
    let d = clip["duration"].as_f64().unwrap_or(0.0);
    let (m, s) = ((d / 60.0).floor(), (d % 60.0).round());
    let size = clip["size"].as_f64().unwrap_or(0.0) / 1_048_576.0;
    core.notify(json!({
        "title": if clip["kind"].as_str() == Some("clip") { "Clip saved" } else { "Recording saved" },
        "text": format!("{}{}s · {:.1} MB", if m > 0.0 { format!("{m}m ") } else { String::new() }, s, size), "kind": "done", "sound": "chime",
        "actions": [{ "type": "clip", "action": "copy", "id": clip["id"], "label": "Copy" }, { "type": "open-page", "page": "clips", "label": "Open Clips" }]
    }));
}

pub async fn save_clip(core: &Arc<Core>) -> Value {
    if BUSY.load(Ordering::SeqCst) {
        return Value::Null;
    }
    if ENGINE.lock().is_none() || cfg(core)["replay"].as_bool() != Some(true) {
        core.notify(json!({ "title": "Instant Replay is off", "text": "Turn on Instant Replay in Clips to save the last moments with a shortcut.", "kind": "attention", "actions": [{ "type": "open-page", "page": "clips", "label": "Open Clips" }] }));
        return Value::Null;
    }
    BUSY.store(true, Ordering::SeqCst);
    publish(core);
    tokio::time::sleep(Duration::from_millis(600)).await;
    let secs = cfg(core)["replaySeconds"].as_f64().unwrap_or(30.0);
    let from = stream_now() - secs - 0.6;
    let dir = dir_of_current();
    let c = core.clone();
    let r = tokio::task::spawn_blocking(move || save(&c, &dir, from, "clip")).await.unwrap_or(Err("failed".into()));
    BUSY.store(false, Ordering::SeqCst);
    publish(core);
    match r {
        Ok(clip) => {
            clip_saved(core, &clip);
            clip
        }
        Err(e) => {
            core.notify(json!({ "title": "Clip not saved", "text": e, "kind": "error" }));
            Value::Null
        }
    }
}

pub async fn toggle_record(core: &Arc<Core>) -> Value {
    if BUSY.load(Ordering::SeqCst) {
        return view(core);
    }
    let cur = *RECORDING.lock();
    if cur.is_none() {
        let c = core.clone();
        match tokio::task::spawn_blocking(move || start_engine(&c)).await.unwrap_or(Err("failed".into())) {
            Ok(()) => {
                *RECORDING.lock() = Some((stream_now().max(0.0), now_ms()));
                let hk = cfg(core)["hotkeyRecord"].as_str().unwrap_or("").replace('+', " + ");
                core.notify(json!({ "title": "Recording", "text": format!("Started · press {hk} again to stop"), "kind": "ok", "quiet": true }));
            }
            Err(e) => {
                *LAST_ERROR.lock() = e.clone();
                core.notify(json!({ "title": "Recorder", "text": e, "kind": "error" }));
            }
        }
        publish(core);
        return view(core);
    }
    let from = cur.map(|r| r.0).unwrap_or(0.0);
    *RECORDING.lock() = None;
    BUSY.store(true, Ordering::SeqCst);
    publish(core);
    tokio::time::sleep(Duration::from_millis(500)).await;
    let dir = dir_of_current();
    let c = core.clone();
    let r = tokio::task::spawn_blocking(move || save(&c, &dir, from - 0.2, "recording")).await.unwrap_or(Err("failed".into()));
    match r {
        Ok(clip) => clip_saved(core, &clip),
        Err(e) => core.notify(json!({ "title": "Recording not saved", "text": e, "kind": "error" })),
    }
    BUSY.store(false, Ordering::SeqCst);
    if cfg(core)["replay"].as_bool() != Some(true) {
        stop_engine();
    }
    publish(core);
    view(core)
}

async fn set_replay(core: &Arc<Core>, on: bool) -> Value {
    set_cfg(core, json!({ "replay": on }));
    if on {
        let c = core.clone();
        if let Err(e) = tokio::task::spawn_blocking(move || start_engine(&c)).await.unwrap_or(Err("failed".into())) {
            *LAST_ERROR.lock() = e.clone();
            set_cfg(core, json!({ "replay": false }));
            core.notify(json!({ "title": "Recorder", "text": e, "kind": "error" }));
        }
    } else if RECORDING.lock().is_none() {
        stop_engine();
    }
    publish(core);
    view(core)
}

pub async fn clip_action(core: &Arc<Core>, id: &str, action: &str) -> Value {
    clip_action_arg(core, id, action, &Value::Null).await
}

async fn clip_action_arg(core: &Arc<Core>, id: &str, action: &str, a: &Value) -> Value {
    let clips = STORE.get().unwrap().get()["clips"].as_array().cloned().unwrap_or_default();
    let Some(c) = clips.iter().find(|x| x["id"].as_str() == Some(id)).cloned() else { return json!({ "ok": false }) };
    let file = c["file"].as_str().unwrap_or("").to_string();
    match action {
        "open" => json!({ "ok": open::that_detached(&file).is_ok() }),
        "reveal" => {
            crate::platform::reveal(Path::new(&file));
            json!({ "ok": true })
        }
        "copy" => {
            let f = file.clone();
            let ok = tokio::task::spawn_blocking(move || crate::platform::ok("powershell.exe", &["-NoProfile", "-NonInteractive", "-Command", "Set-Clipboard -LiteralPath $args[0]", &f])).await.unwrap_or(false);
            core.notify(json!({ "title": c["name"], "text": if ok { "Copied. Paste it into any chat or folder" } else { "Could not copy the file" }, "kind": if ok { "done" } else { "error" }, "quiet": true }));
            json!({ "ok": ok })
        }
        "qr" => super::shelf::share_qr(core, Path::new(&file), &Path::new(&file).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default()),
        "rename" => {
            let name: String = a.as_str().unwrap_or("").chars().filter(|ch| !"<>:\"/\\|?*".contains(*ch) && !ch.is_control()).collect::<String>().trim().chars().take(120).collect();
            if name.is_empty() {
                return json!({ "ok": false });
            }
            let to = Path::new(&file).with_file_name(format!("{name}.mp4"));
            if to.to_string_lossy() != file && to.exists() {
                return json!({ "ok": false, "error": "A video with that name already exists" });
            }
            if let Err(e) = std::fs::rename(&file, &to) {
                return json!({ "ok": false, "error": e.to_string() });
            }
            STORE.get().unwrap().with(|v| {
                if let Some(x) = v["clips"].as_array_mut().and_then(|l| l.iter_mut().find(|x| x["id"].as_str() == Some(id))) {
                    x["file"] = json!(to.to_string_lossy());
                    x["name"] = json!(name);
                }
            });
            persist(core);
            json!({ "ok": true })
        }
        "delete" => {
            let _ = trash(&file);
            if let Some(t) = c["thumb"].as_str() {
                let _ = std::fs::remove_file(t);
            }
            STORE.get().unwrap().with(|v| {
                if let Some(l) = v["clips"].as_array_mut() {
                    l.retain(|x| x["id"].as_str() != Some(id));
                }
            });
            persist(core);
            json!({ "ok": true })
        }
        _ => json!({ "ok": false }),
    }
}

fn trash(file: &str) -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::UI::Shell::{SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE, SHFILEOPSTRUCTW};
        let mut from: Vec<u16> = file.encode_utf16().collect();
        from.push(0);
        from.push(0);
        let mut op = SHFILEOPSTRUCTW { wFunc: FO_DELETE, pFrom: windows::core::PCWSTR(from.as_ptr()), fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI).0 as u16, ..Default::default() };
        return unsafe { SHFileOperationW(&mut op) } == 0;
    }
    #[cfg(not(windows))]
    {
        std::fs::remove_file(file).is_ok()
    }
}

fn mic_list(core: &Core) -> Value {
    let (_, out) = run_ff(core, &["-list_devices", "true", "-f", "dshow", "-i", "dummy"].iter().map(|s| s.to_string()).collect::<Vec<_>>(), 15);
    let lines: Vec<&str> = out.lines().collect();
    let mut res = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if !l.contains("(audio)") {
            continue;
        }
        let Some(name) = l.split('"').nth(1) else { continue };
        let alt = lines.get(i + 1).filter(|n| n.contains("Alternative name")).and_then(|n| n.split('"').nth(1)).unwrap_or(name);
        res.push(json!({ "name": name, "id": alt }));
    }
    Value::Array(res)
}

fn to_shortcut(s: &str) -> String {
    s.split('+').map(|p| match p.trim().to_lowercase().as_str() {
        "ctrl" | "control" => "Control".to_string(),
        "alt" => "Alt".to_string(),
        "shift" => "Shift".to_string(),
        "cmd" | "command" | "super" => "Super".to_string(),
        _ => p.trim().to_string(),
    }).collect::<Vec<_>>().join("+")
}

fn register_hotkeys(core: &Arc<Core>) -> Vec<String> {
    if !cfg!(windows) {
        return vec![];
    }
    let gs = core.app.global_shortcut();
    for (k, _) in REGISTERED.lock().drain(..) {
        let _ = gs.unregister(k.as_str());
    }
    let c = cfg(core);
    let mut failed = Vec::new();
    for (key, what) in [(c["hotkeyClip"].as_str().unwrap_or(""), "clip"), (c["hotkeyRecord"].as_str().unwrap_or(""), "record")] {
        if key.is_empty() {
            continue;
        }
        let sc = to_shortcut(key);
        match gs.register(sc.as_str()) {
            Ok(_) => REGISTERED.lock().push((sc, what)),
            Err(_) => failed.push(key.to_string()),
        }
    }
    failed
}

pub fn on_shortcut(core: &Arc<Core>, sc: &Shortcut) -> bool {
    let reg = REGISTERED.lock().clone();
    for (k, what) in reg {
        if k.parse::<Shortcut>().map(|s| s.id() == sc.id()).unwrap_or(false) {
            let c = core.clone();
            tauri::async_runtime::spawn(async move {
                if what == "clip" {
                    save_clip(&c).await;
                } else {
                    toggle_record(&c).await;
                }
            });
            return true;
        }
    }
    false
}

pub fn start(core: &Arc<Core>) {
    let s = Store::open(core.data.join("clips.json"), json!({ "clips": [] }));
    s.with(|v| {
        if let Some(l) = v["clips"].as_array_mut() {
            l.retain(|c| Path::new(c["file"].as_str().unwrap_or("")).exists());
        }
    });
    let _ = STORE.set(s);
    let _ = core.app.asset_protocol_scope().allow_directory(core.data.join("clip-thumbs"), true);
    folder(core);
    let _ = std::fs::remove_dir_all(tmp_root());
    let taken = register_hotkeys(core);
    if !taken.is_empty() {
        *LAST_ERROR.lock() = format!("{} {} already used by another app (for example the NVIDIA overlay). Pick another shortcut below.", taken.join(" and "), if taken.len() > 1 { "are" } else { "is" });
        let c = core.clone();
        let t = taken.join(", ");
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(6));
            c.notify(json!({ "title": "Clips shortcut taken", "text": format!("{t} is used by another app. Choose a different one in Clips."), "kind": "attention", "actions": [{ "type": "open-page", "page": "clips", "label": "Open Clips" }] }));
        });
    }
    if cfg(core)["replay"].as_bool() == Some(true) && cfg!(windows) {
        let c = core.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(4));
            if let Err(e) = start_engine(&c) {
                *LAST_ERROR.lock() = e;
                publish(&c);
            }
        });
    }
}

pub fn stop(core: &Core) {
    let gs = core.app.global_shortcut();
    for (k, _) in REGISTERED.lock().drain(..) {
        let _ = gs.unregister(k.as_str());
    }
    stop_engine();
    if let Some(s) = STORE.get() {
        s.flush();
    }
}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], label: &str) -> Option<Result<Value, String>> {
    let out = match ch {
        "rec:get" => view(core),
        "rec:replay" => set_replay(core, arg(args, 0).as_bool().unwrap_or(false)).await,
        "rec:record" => toggle_record(core).await,
        "rec:clip" => save_clip(core).await,
        "rec:clips" => list_clips(),
        "rec:action" => clip_action_arg(core, &arg_s(args, 0), &arg_s(args, 1), &arg(args, 2)).await,
        "rec:mics" => {
            let c = core.clone();
            tokio::task::spawn_blocking(move || mic_list(&c)).await.unwrap_or(json!([]))
        }
        "rec:openFolder" => {
            let _ = open::that_detached(folder(core));
            Value::Null
        }
        "rec:pickFolder" => {
            use tauri_plugin_dialog::DialogExt;
            if let Some(p) = core.app.dialog().file().set_title("Where should clips be saved?").blocking_pick_folder().and_then(|f| f.into_path().ok()) {
                set_cfg(core, json!({ "folder": p.to_string_lossy() }));
            }
            publish(core);
            view(core)
        }
        "rec:settings" => {
            let p = arg(args, 0);
            if !p.is_object() {
                return Some(Ok(view(core)));
            }
            let c = cfg(core);
            let mut next = json!({});
            if let Some(v) = p["replaySeconds"].as_i64().filter(|v| [15, 30, 60, 120, 300].contains(v)) {
                next["replaySeconds"] = json!(v);
            }
            if let Some(v) = p["fps"].as_i64().filter(|v| [30, 60].contains(v)) {
                next["fps"] = json!(v);
            }
            if let Some(v) = p["quality"].as_str().filter(|v| ["high", "balanced", "small"].contains(v)) {
                next["quality"] = json!(v);
            }
            for k in ["systemAudio", "cursor"] {
                if let Some(b) = p[k].as_bool() {
                    next[k] = json!(b);
                }
            }
            if let Some(m) = p["mic"].as_str() {
                next["mic"] = json!(m.chars().take(400).collect::<String>());
            }
            for k in ["hotkeyClip", "hotkeyRecord"] {
                if let Some(v) = p[k].as_str() {
                    next[k] = json!(v.chars().take(60).collect::<String>());
                }
            }
            set_cfg(core, next.clone());
            let keys = next.get("hotkeyClip").is_some() || next.get("hotkeyRecord").is_some();
            let failed = if keys { register_hotkeys(core) } else { vec![] };
            if keys && failed.is_empty() {
                LAST_ERROR.lock().clear();
            }
            let capture = ["fps", "quality", "systemAudio", "mic", "cursor"].iter().any(|k| next.get(*k).map(|v| *v != c[*k]).unwrap_or(false));
            if capture && ENGINE.lock().is_some() && RECORDING.lock().is_none() {
                stop_engine();
                if cfg(core)["replay"].as_bool() == Some(true) {
                    let c2 = core.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(800));
                        let _ = start_engine(&c2);
                        publish(&c2);
                    });
                }
            }
            publish(core);
            let mut v = view(core);
            v["failedHotkeys"] = json!(failed);
            v
        }
        "rec:drag" => {
            let id = arg_s(args, 0);
            let clips = STORE.get().unwrap().get()["clips"].as_array().cloned().unwrap_or_default();
            if let Some(c) = clips.iter().find(|x| x["id"].as_str() == Some(&id)) {
                let f = PathBuf::from(c["file"].as_str().unwrap_or(""));
                if f.exists() {
                    super::shelf::start_drag(core, label, vec![f]);
                }
            }
            Value::Null
        }
        _ => return None,
    };
    Some(Ok(out))
}
