use crate::config;
use crate::store::{arg, arg_s, merge, now_ms};
use crate::wins;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Manager};

#[derive(Clone, Default)]
pub struct WinState {
    pub island_open: bool,
    pub panel_open: bool,
    pub polling: bool,
    pub hot_rect: Option<Value>,
    pub hot_drop: bool,
    pub fullscreen: bool,
}

pub struct Runtime {
    pub low_end: bool,
    pub software: bool,
    pub gpu_safe: bool,
}

pub struct Core {
    pub app: AppHandle,
    pub data: PathBuf,
    pub config_path: PathBuf,
    pub config: Mutex<Value>,
    pub win: Mutex<WinState>,
    pub runtime: Runtime,
    pub had_config: bool,
    pub quitting: AtomicBool,
    awake: Mutex<Option<keepawake::KeepAwake>>,
}

pub fn platform() -> &'static str {
    if cfg!(windows) {
        "win32"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    }
}

impl Core {
    pub fn new(app: AppHandle) -> Arc<Core> {
        let data = config::data_dir();
        let _ = std::fs::create_dir_all(&data);
        crate::features::backup::apply_pending(&data);
        let config_path = data.join("config.json");
        let had_config = config_path.exists();
        let cfg = config::load(&config_path);
        let software = cfg["settings"]["hardwareAccel"].as_bool() == Some(false);
        if cfg!(windows) && cfg["settings"]["hardwareAccel"].as_bool() == Some(false) {
            let cur = std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").unwrap_or_default();
            std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", format!("{cur} --disable-gpu").trim());
        }
        let total = sysinfo::System::new().ok().map(|mut s| {
            s.refresh_memory();
            s.total_memory()
        }).unwrap_or(u64::MAX);
        let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
        let low_end = cores <= 4 || (total as f64) < 7.5 * 1024.0 * 1024.0 * 1024.0;
        let gpu_safe = data.join("gpu-safe.json").exists();
        Arc::new(Core {
            app,
            data,
            config_path,
            config: Mutex::new(cfg),
            win: Mutex::new(WinState::default()),
            runtime: Runtime { low_end, software, gpu_safe },
            had_config,
            quitting: AtomicBool::new(false),
            awake: Mutex::new(None),
        })
    }

    pub fn setting(&self, k: &str) -> Value {
        self.config.lock()["settings"].get(k).cloned().unwrap_or(Value::Null)
    }

    pub fn setting_b(&self, k: &str) -> bool {
        self.setting(k).as_bool().unwrap_or(false)
    }

    pub fn setting_f(&self, k: &str, d: f64) -> f64 {
        self.setting(k).as_f64().unwrap_or(d)
    }

    pub fn state_view(&self) -> Value {
        let mut v = self.config.lock().clone();
        let perf = v["settings"]["performance"].as_str().unwrap_or("auto").to_string();
        let lite = perf == "light" || (perf == "auto" && (self.runtime.low_end || self.runtime.software));
        v["runtime"] = json!({ "lite": lite, "lowEnd": self.runtime.low_end, "softwareRendering": self.runtime.software, "gpuSafe": self.runtime.gpu_safe, "platform": platform(), "language": crate::platform::language(&v["settings"]), "packaged": crate::platform::package_alias().is_some() });
        v
    }

    pub fn save_config(&self) {
        let snapshot = self.config.lock().clone();
        config::save(&self.config_path, &snapshot);
        self.broadcast("state", self.state_view());
    }

    pub fn update_settings(&self, patch: Value) {
        {
            let mut c = self.config.lock();
            merge(&mut c["settings"], &patch);
        }
        self.save_config();
    }

    pub fn broadcast(&self, ch: &str, payload: Value) {
        let _ = self.app.emit(ch, payload);
    }

    pub fn notify(&self, mut n: Value) {
        n["at"] = json!(now_ms());
        crate::plus::remember(&n);
        if !self.setting_b("streamQuiet") {self.broadcast("notify", n);}
    }

    pub fn notch_hidden(&self) -> bool {
        self.win.lock().fullscreen
    }

    pub fn apply_keep_awake(&self) {
        let on = self.setting_b("keepAwake");
        let mut a = self.awake.lock();
        if on && a.is_none() {
            *a = keepawake::Builder::default().display(true).idle(true).reason("Keep awake is on").app_name("HoverDock").app_reverse_domain("com.hoverdock.app").create().ok();
        } else if !on {
            *a = None;
        }
        drop(a);
        crate::tray::update(self);
    }

    pub fn show_menu(&self, page: Option<String>) {
        let Some(w) = wins::menu_window(&self.app) else { return };
        wins::memory_target(&w, false);
        let _ = w.unminimize();
        crate::features::productivity::refresh_progress(self);
        if cfg!(debug_assertions) && std::env::var("HD_OFFSCREEN").is_ok() {
            let _ = w.set_position(tauri::LogicalPosition::new(-4000.0, 0.0));
            wins::show_inactive(&w);
        } else {
            let _ = w.show();
            let _ = w.set_focus();
        }
        if let Some(p) = page {
            let app = self.app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(400));
                let _ = app.emit_to("menu", "menu:go", p);
            });
        }
    }

    pub fn toggle_island(&self, arg: Value) {
        if crate::plus::LEAN.load(Ordering::Relaxed){let page=arg["tab"].as_str().unwrap_or("home").to_owned();let app=self.app.clone();std::thread::spawn(move||app.state::<Arc<Core>>().show_menu(Some(page)));return;}
        if let Some(w) = self.app.get_webview_window("island") {
            if !w.is_visible().unwrap_or(false) {
                wins::show_inactive(&w);
            }
            let _ = self.app.emit_to("island", "island:toggle", arg);
        }
    }

    pub fn set_fullscreen(self: &Arc<Self>, on: bool) {
        crate::features::power::set_fullscreen(self, on);
        let hide = on && self.setting("hideInFullscreen").as_bool() != Some(false);
        self.win.lock().fullscreen = hide;
        if hide {
            let _ = self.app.emit_to("island", "island:collapse", Value::Null);
        }
        wins::refresh_island(self);
        let _ = self.app.emit_to("island", "island:fullscreen", hide);
    }

    pub fn start_listening(&self, mode: &str) {
        if let Some(w) = self.app.get_webview_window("island") {
            if !w.is_visible().unwrap_or(false) {
                wins::show_inactive(&w);
            }
            let _ = self.app.emit_to("island", "voice:listen", mode);
        }
    }

    pub fn work_dir(&self) -> PathBuf {
        let d = PathBuf::from(self.setting("workDir").as_str().unwrap_or(""));
        if d.is_dir() {
            d
        } else {
            dirs::home_dir().unwrap_or_default()
        }
    }

    pub fn exe_invocation(&self) -> String {
        let exe = std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
        let appimage = std::env::var("APPIMAGE").unwrap_or_default();
        format!("\"{}\"", if appimage.is_empty() { exe } else { appimage })
    }

    pub fn run_command(self: &Arc<Self>, c: &Value) {
        let cmd = c["cmd"].as_str().unwrap_or("").to_string();
        if cmd.is_empty() {
            return;
        }
        let name = c["name"].as_str().unwrap_or("Command").to_string();
        if c["mode"].as_str() == Some("silent") {
            self.run_silent(name, cmd);
        } else {
            self.run_in_terminal(name, cmd);
        }
    }

    pub fn run_silent(self: &Arc<Self>, name: String, cmd: String) {
        self.notify(json!({ "title": name, "text": "Running…", "kind": "busy", "quiet": true }));
        let me = self.clone();
        let dir = self.work_dir();
        std::thread::spawn(move || {
            let out = crate::platform::shell_output(&cmd, &dir, 120);
            let (ok, text) = match out {
                Ok((code, stdout, stderr)) => {
                    let all = if stdout.trim().is_empty() { stderr } else { stdout };
                    let last = all.lines().filter(|l| !l.trim().is_empty()).last().unwrap_or("").trim().to_string();
                    (code == 0, if last.is_empty() { "Done".to_string() } else { last })
                }
                Err(e) => (false, format!("Error: {e}")),
            };
            me.notify(json!({ "title": name, "text": text, "kind": if ok { "done" } else { "error" } }));
        });
    }

    pub fn run_in_terminal(self: &Arc<Self>, name: String, cmd: String) {
        let done = if self.setting_b("notifyCommandDone") { Some(self.exe_invocation()) } else { None };
        match crate::platform::open_terminal(&name, &cmd, &self.work_dir(), done.as_deref()) {
            Ok(_) => self.notify(json!({ "title": name, "text": "Opened in a new terminal", "kind": "ok", "quiet": true })),
            Err(e) => self.notify(json!({ "title": name, "text": format!("Could not open a terminal: {e}"), "kind": "error" })),
        }
    }

    pub fn handle_event(&self, ev: &Value) {
        let cwd = ev["cwd"].as_str().unwrap_or("");
        let folder = std::path::Path::new(cwd).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
        let name = ev["name"].as_str().unwrap_or("").to_string();
        let message = ev["message"].as_str().unwrap_or("").to_string();
        match ev["hdEvent"].as_str().unwrap_or("") {
            "cmd-done" => {
                let code = ev["code"].as_str().unwrap_or("").to_string();
                let ok = code == "0" || code.is_empty();
                self.notify(json!({
                    "title": if name.is_empty() { "Command".into() } else { name.clone() },
                    "text": if ok { "Finished".to_string() } else { format!("Exited with code {code}") },
                    "kind": if ok { "done" } else { "error" }, "sound": "chime",
                    "actions": [{ "type": "activate", "label": "Open terminal", "needles": [format!("{name} - HoverDock")] }]
                }));
            }
            e @ ("agent-done" | "agent-attention") => {
                let n = if name.is_empty() { "AI agent".to_string() } else { name.clone() };
                let attention = e == "agent-attention";
                let text = if !message.is_empty() { message } else if attention { "Needs your attention".into() } else if !folder.is_empty() { format!("Finished in {folder}") } else { "Finished its task".into() };
                self.notify(json!({ "title": n, "text": text, "kind": if attention { "attention" } else { "done" }, "sound": "chime", "sticky": attention,
                    "actions": [{ "type": "activate", "label": "Open terminal", "needles": [n, folder, format!("{n} - HoverDock")] }] }));
            }
            "claude-stop" => self.notify(json!({ "title": "Claude Code", "text": if folder.is_empty() { "Finished its task".to_string() } else { format!("Finished in {folder}") }, "kind": "done", "sound": "chime",
                "actions": [{ "type": "activate", "label": "Open terminal", "needles": ["✳", folder, "claude"] }] })),
            // The island is already asking the same question.
            "claude-notify" if crate::features::approval::waiting() => {}
            "claude-notify" => self.notify(json!({ "title": "Claude Code", "text": if message.is_empty() { "Needs your attention".to_string() } else { message }, "kind": "attention", "sound": "chime", "sticky": true,
                "actions": [{ "type": "activate", "label": "Open terminal", "needles": ["✳", folder, "claude"] }] })),
            _ => {}
        }
    }

    pub fn quit(&self) {
        self.quitting.store(true, Ordering::SeqCst);
        crate::features::stop_all(self);
        self.app.exit(0);
    }

    pub fn args_event(argv: &[String]) -> Option<Value> {
        let get = |f: &str| argv.iter().position(|a| a == f).and_then(|i| argv.get(i + 1)).cloned();
        let ev = get("--hd-event")?;
        let mut data = json!({});
        if let Some(j) = argv.iter().rev().find(|a| a.trim_start().starts_with('{')) {
            if let Ok(v) = serde_json::from_str::<Value>(j) {
                data = v;
            }
        }
        let msg = get("--hd-message").or_else(|| data["message"].as_str().map(String::from)).or_else(|| data["last-assistant-message"].as_str().map(String::from)).or_else(|| data["last_assistant_message"].as_str().map(String::from)).unwrap_or_default();
        let msg: String = msg.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(300).collect();
        Some(json!({
            "hdEvent": ev, "name": get("--hd-name").unwrap_or_default(), "code": get("--hd-code").unwrap_or_default(),
            "cwd": data["cwd"].as_str().unwrap_or(""), "message": msg
        }))
    }
}

pub async fn dispatch(core: &Arc<Core>, ch: &str, args: &[Value], label: &str) -> Result<Value, String> {
    let a0 = arg(args, 0);
    if ch.starts_with("ai:"){return crate::ai::handle(core,ch,a0,label).await;}
    if ch.starts_with("plus:"){return crate::plus::handle(core,ch,a0,label).await;}
    match ch {
        "wheel:release" if matches!(label,"menu"|"island"|"wheel")=>{crate::plus::RELEASE.store(true,Ordering::Relaxed);let _=core.app.emit_to("wheel","wheel:release",());return Ok(Value::Null);}
        "wheel:toggle" if matches!(label, "menu" | "island") => { crate::wheel::toggle(core); return Ok(Value::Null); }
        "wheel:action" if label == "wheel" => return crate::wheel::action(core, &a0),
        "state:get" => return Ok(core.state_view()),
        "app:relaunch" => {
            core.quitting.store(true, Ordering::SeqCst);
            crate::features::stop_all(core);
            core.app.restart();
        }
        "gpu:reset" => {
            let _ = std::fs::remove_file(core.data.join("gpu-safe.json"));
            return Ok(json!(true));
        }
        "commands:save" => {
            if let Some(list) = a0.as_array() {
                let clean: Vec<Value> = list.iter().filter(|c| c["cmd"].is_string() && c["name"].is_string()).map(|c| {
                    let color = c["color"].as_str().filter(|s| s.len() == 7 && s.starts_with('#')).unwrap_or("#9d7bff");
                    json!({ "id": c["id"].as_str().map(String::from).unwrap_or_else(|| c["id"].to_string()), "name": c["name"].as_str().unwrap_or("").chars().take(60).collect::<String>(),
                        "icon": c["icon"].as_str().unwrap_or("terminal"), "color": color, "cmd": c["cmd"], "mode": if c["mode"].as_str() == Some("silent") { "silent" } else { "terminal" } })
                }).collect();
                core.config.lock()["commands"] = Value::Array(clean);
                core.save_config();
            }
            return Ok(core.config.lock().clone());
        }
        "commands:reset" => {
            core.config.lock()["commands"] = config::default_commands();
            core.save_config();
            return Ok(core.config.lock().clone());
        }
        "settings:save" => {
            if !a0.is_object() {
                return Ok(core.config.lock().clone());
            }
            let mut rest = a0.clone();
            rest.as_object_mut().unwrap().remove("theme");
            {
                let mut c = core.config.lock();
                let defaults = config::default_settings();
                let cur_island = c["settings"]["island"].clone();
                merge(&mut c["settings"], &rest);
                for k in ["focus", "weather"] {
                    if let Some(v) = rest.get(k) {
                        let mut m = defaults[k].clone();
                        merge(&mut m, v);
                        c["settings"][k] = m;
                    }
                }
                if let Some(i) = rest.get("island") {
                    c["settings"]["island"] = config::clean_island(&cur_island, i);
                }
            }
            core.save_config();
            crate::platform::apply_autostart(core.setting_b("autoStart"));
            core.apply_keep_awake();
            if rest.get("language").is_some() { crate::tray::update(core); }
            if rest.get("focusProgress").is_some() { crate::features::productivity::refresh_progress(core); }
            if rest.get("weather").is_some() {
                crate::features::weather::refresh(core);
            }
            return Ok(core.config.lock().clone());
        }
        "command:run" => {
            let id = arg_s(args, 0);
            let c = core.config.lock()["commands"].as_array().and_then(|l| l.iter().find(|c| c["id"].as_str() == Some(&id)).cloned());
            if let Some(c) = c {
                core.run_command(&c);
            }
            return Ok(Value::Null);
        }
        "command:raw" => {
            let t = arg_s(args, 0).trim().to_string();
            if !t.is_empty() {
                let name = t.split(' ').next().unwrap_or("Command").to_string();
                core.run_in_terminal(name, t);
            }
            return Ok(Value::Null);
        }
        "island:interactive" => {
            if let Some(w) = core.app.get_webview_window("island") {
                let on = a0.as_bool().unwrap_or(false);
                let _ = w.set_ignore_cursor_events(!on);
            }
            return Ok(Value::Null);
        }
        "island:focus" => {
            if let Some(w) = core.app.get_webview_window("island") {
                let _ = w.set_focus();
            }
            return Ok(Value::Null);
        }
        "island:offset" => {
            core.config.lock()["settings"]["notchOffset"] = json!(a0.as_f64().unwrap_or(0.0).round());
            wins::place_island(core);
            wins::place_hotzone(core);
            return Ok(Value::Null);
        }
        "island:open" => {
            core.toggle_island(if a0.is_null() { json!(true) } else { a0 });
            return Ok(Value::Null);
        }
        "island:state" => {
            let open = a0["open"].as_bool().unwrap_or(false);
            let hover = a0["hover"].as_bool().unwrap_or(false);
            let start = {
                let mut w = core.win.lock();
                w.island_open = open || hover;
                w.panel_open = open;
                let start = open && !w.polling;
                if start {
                    w.polling = true;
                }
                start
            };
            wins::refresh_island(core);
            if start {
                wins::start_cursor_poll(core);
            }
            return Ok(Value::Null);
        }
        "island:pill" => {
            core.win.lock().hot_rect = Some(a0);
            wins::place_hotzone(core);
            return Ok(Value::Null);
        }
        "hz" => {
            let t = a0["type"].as_str().unwrap_or("").to_string();
            if t == "drag-enter" {
                core.win.lock().hot_drop = true;
                wins::place_hotzone(core);
            }
            if t == "drag-leave" || t == "drop" {
                core.win.lock().hot_drop = false;
                wins::place_hotzone(core);
            }
            if t == "pass" {
                if let Some(h) = core.app.get_webview_window("hotzone") {
                    let _ = h.set_ignore_cursor_events(true);
                    let app = core.app.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(900));
                        if let Some(h) = app.get_webview_window("hotzone") {
                            let _ = h.set_ignore_cursor_events(false);
                        }
                    });
                }
            }
            if t == "move-end" {
                core.config.lock()["settings"]["notchOffset"] = json!(a0["offset"].as_f64().unwrap_or(0.0).round());
                core.save_config();
                wins::place_island(core);
            }
            if t == "drop" {
                if let Some(p) = a0["paths"].as_array() {
                    let paths: Vec<String> = p.iter().filter_map(|x| x.as_str().map(String::from)).collect();
                    crate::features::shelf::add(core, paths);
                }
            }
            let _ = core.app.emit_to("island", "hz", a0);
            return Ok(Value::Null);
        }
        "menu:open" => {
            core.show_menu(a0.as_str().map(String::from));
            return Ok(Value::Null);
        }
        "pc:power" => {
            crate::platform::power(&arg_s(args, 0));
            return Ok(Value::Null);
        }
        "voice:listen" => {
            let m = arg_s(args, 0);
            core.start_listening(if m == "dictate" || m == "chat" { &m } else { "command" });
            return Ok(Value::Null);
        }
        "win:minimize" => {
            if let Some(w) = core.app.get_webview_window(label) {
                let _ = w.minimize();
            }
            return Ok(Value::Null);
        }
        "win:hide" => {
            if let Some(w) = core.app.get_webview_window(label) {
                let _ = w.hide();
                wins::memory_target(&w, true);
                if label=="menu" && crate::plus::LEAN.load(Ordering::Relaxed){
                    std::thread::spawn(move||{std::thread::sleep(std::time::Duration::from_secs(3));if matches!(w.is_visible(),Ok(false)){let _=w.destroy();}});
                }
            }
            return Ok(Value::Null);
        }
        "app:quit" => {
            core.quit();
            return Ok(Value::Null);
        }
        "open:folder" => {
            let _ = open::that_detached(&core.data);
            return Ok(Value::Null);
        }
        "open:url" => {
            let u = arg_s(args, 0);
            if u.to_lowercase().starts_with("https://") {
                let _ = open::that_detached(u);
            }
            return Ok(Value::Null);
        }
        "open:app" => {
            match arg_s(args, 0).as_str() {
                "spotify" => {
                    if open::that_detached("spotify:").is_err() {
                        let _ = open::that_detached("https://open.spotify.com");
                    }
                }
                "taskmgr" => crate::platform::task_manager(),
                _ => {}
            }
            return Ok(Value::Null);
        }
        "agents:notifyCommand" => {
            let exe = std::env::current_exe().map(|p| p.to_string_lossy().replace('\\', "/")).unwrap_or_default();
            let ev = if a0.is_null() { "agent-done".to_string() } else { arg_s(args, 1) };
            let ev = if ev.is_empty() { "agent-done".to_string() } else { ev };
            let name: String = a0.as_str().unwrap_or("AI agent").chars().take(40).collect();
            let parts = vec![exe, "--hd-event".into(), ev, "--hd-name".into(), name];
            let line = parts.iter().map(|p| if p.contains(' ') || p.contains('"') { format!("\"{p}\"") } else { p.clone() }).collect::<Vec<_>>().join(" ");
            return Ok(json!({ "parts": parts, "line": line }));
        }
        "agents:test" => {
            core.handle_event(&json!({ "hdEvent": "agent-done", "name": a0.as_str().unwrap_or("AI agent"), "message": "This is a test notification from HoverDock", "cwd": "" }));
            return Ok(Value::Null);
        }
        "notify:action" => return Ok(notify_action(core, &a0).await),
        _ => {}
    }
    crate::features::dispatch(core, ch, args, label).await
}

async fn notify_action(core: &Arc<Core>, a: &Value) -> Value {
    match a["type"].as_str().unwrap_or("") {
        "update-install" => crate::features::updater::install(core).await,
        "open-page" => {
            core.show_menu(Some(a["page"].as_str().unwrap_or("").to_string()));
            json!(true)
        }
        "open-app" | "mute-app" => json!(crate::features::toasts::action(core, a)),
        "ocr-translate" => json!(crate::features::ocr::translate(core).await),
        "join" => {
            let u = a["url"].as_str().unwrap_or("");
            json!(crate::features::calendar::joinable(u) && open::that_detached(u).is_ok())
        }
        "tidy-undo" => json!(crate::features::tidy::undo(core) > 0),
        "tidy-open" => {
            crate::features::tidy::open_desktop();
            json!(true)
        }
        "clip" => json!(crate::features::recorder::clip_action(core, a["id"].as_str().unwrap_or(""), a["action"].as_str().unwrap_or("")).await["ok"].as_bool().unwrap_or(false)),
        "activate" => {
            let needles: Vec<String> = a["needles"].as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            let title = crate::sys::activate(&needles);
            if title.is_empty() {
                core.notify(json!({ "title": "HoverDock", "text": "Could not find that terminal window", "kind": "error", "quiet": true }));
            }
            json!(!title.is_empty())
        }
        _ => json!(false),
    }
}
