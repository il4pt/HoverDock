use crate::core::Core;
use crate::store::{arg, arg_s, new_id, now_ms, Store};
use once_cell::sync::OnceCell;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

static STORE: OnceCell<Arc<Store>> = OnceCell::new();
static INSTALLED: Mutex<Option<(i64, Vec<Value>)>> = Mutex::new(None);
static FETCHING: AtomicBool = AtomicBool::new(false);
const LINK_COLORS: [&str; 7] = ["#5b8def", "#e5534b", "#e8a33d", "#8b6cf0", "#3fb68b", "#e86aa6", "#4fb3c9"];
const JUNK: [&str; 12] = ["uninstall", "deinstall", "kaldır", "remove", "readme", "help", "documentation", "license", "release notes", "website", "changelog", "uninstaller"];

fn default_links() -> Value {
    json!([
        { "id": "l-stripe", "name": "Stripe", "url": "https://dashboard.stripe.com", "color": "#5b8def" },
        { "id": "l-github", "name": "GitHub", "url": "https://github.com", "color": "#e5534b" },
        { "id": "l-n8n", "name": "n8n", "url": "https://app.n8n.cloud", "color": "#e8a33d" },
        { "id": "l-vercel", "name": "Vercel", "url": "https://vercel.com/dashboard", "color": "#8b6cf0" }
    ])
}

struct Builtin {
    id: &'static str,
    name: String,
    target: String,
    icon_from: Option<String>,
    glyph: Option<&'static str>,
}

fn builtins() -> Vec<Builtin> {
    let mut out = Vec::new();
    #[cfg(windows)]
    {
        let win = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into());
        let sys = format!("{win}\\System32");
        let list: [(&str, &str, String, Option<String>, Option<&str>); 10] = [
            ("calc", "Calculator", format!("{sys}\\calc.exe"), None, None),
            ("snip", "Snipping Tool", "ms-screenclip:".into(), Some(format!("{sys}\\SnippingTool.exe")), Some("scissors")),
            ("notepad", "Notepad", format!("{sys}\\notepad.exe"), None, None),
            ("taskmgr", "Task Manager", format!("{sys}\\Taskmgr.exe"), None, None),
            ("explorer", "File Explorer", format!("{win}\\explorer.exe"), None, None),
            ("settings", "Settings", "ms-settings:".into(), None, Some("settings")),
            ("cmd", "Command Prompt", format!("{sys}\\cmd.exe"), None, None),
            ("ps", "PowerShell", format!("{sys}\\WindowsPowerShell\\v1.0\\powershell.exe"), None, None),
            ("paint", "Paint", format!("{sys}\\mspaint.exe"), None, None),
            ("control", "Control Panel", format!("{sys}\\control.exe"), None, None),
        ];
        // Use actual executable icons and only offer shortcuts that exist.
        let roots = ["LOCALAPPDATA", "ProgramFiles", "ProgramFiles(x86)"];
        for (id, name, paths) in [
            ("brave", "Brave", &["BraveSoftware/Brave-Browser/Application/brave.exe"][..]),
            ("edge", "Microsoft Edge", &["Microsoft/Edge/Application/msedge.exe"][..]),
            ("vscode", "VS Code", &["Programs/Microsoft VS Code/Code.exe","Microsoft VS Code/Code.exe"][..]),
            ("claude", "Claude", &["AnthropicClaude/claude.exe","Programs/Claude/Claude.exe"][..]),
        ] {
            let target = roots.iter().filter_map(std::env::var_os).find_map(|root| {
                paths.iter().map(|p|PathBuf::from(&root).join(p.replace('/', "\\"))).find(|p| p.is_file())
            });
            if let Some(p)=target {
                out.push(Builtin{id,name:name.into(),target:p.to_string_lossy().into_owned(),icon_from:None,glyph:None});
            }
        }
        for (id, name, target, icon_from, glyph) in list {
            if Path::new(&target).is_absolute() && !Path::new(&target).exists() {
                continue;
            }
            out.push(Builtin { id, name: name.into(), target, icon_from, glyph });
        }
    }
    #[cfg(target_os = "macos")]
    {
        for (id, name, p) in [
            ("finder", "Finder", "/System/Library/CoreServices/Finder.app"), ("terminal", "Terminal", "/System/Applications/Utilities/Terminal.app"),
            ("calc", "Calculator", "/System/Applications/Calculator.app"), ("notes", "Notes", "/System/Applications/Notes.app"),
            ("textedit", "TextEdit", "/System/Applications/TextEdit.app"), ("activity", "Activity Monitor", "/System/Applications/Utilities/Activity Monitor.app"),
            ("screenshot", "Screenshot", "/System/Applications/Utilities/Screenshot.app"), ("settings", "System Settings", "/System/Applications/System Settings.app"),
        ] {
            if Path::new(p).exists() {
                out.push(Builtin { id, name: name.into(), target: p.into(), icon_from: None, glyph: None });
            }
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let list: [(&str, &str, &[&str]); 6] = [
            ("files", "Files", &["nautilus", "dolphin", "thunar", "nemo", "pcmanfm"]),
            ("terminal", "Terminal", &["gnome-terminal", "konsole", "xfce4-terminal", "kitty", "alacritty", "xterm"]),
            ("calc", "Calculator", &["gnome-calculator", "kcalc", "galculator", "mate-calc"]),
            ("editor", "Text Editor", &["gnome-text-editor", "gedit", "kate", "mousepad", "xed"]),
            ("monitor", "System Monitor", &["gnome-system-monitor", "plasma-systemmonitor", "ksysguard", "xfce4-taskmanager"]),
            ("settings", "Settings", &["gnome-control-center", "systemsettings", "xfce4-settings-manager"]),
        ];
        for (id, name, cmds) in list {
            if let Some(c) = cmds.iter().find(|c| crate::platform::which(c)) {
                out.push(Builtin { id, name: name.into(), target: format!("cmd:{c}"), icon_from: None, glyph: None });
            }
        }
    }
    out
}

fn is_uri(t: &str) -> bool {
    let Some(i) = t.find(':') else { return false };
    i > 1 && t[..i].chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c)) && !t[i + 1..].starts_with('\\') && !t[i + 1..].starts_with('/')
}

fn is_apps_folder(t: &str) -> bool {
    t.to_lowercase().starts_with("shell:appsfolder\\")
}

fn icon_for(target: &str) -> Option<String> {
    #[cfg(windows)]
    {
        let id=match target.to_ascii_lowercase().as_str(){
            "ms-screenclip:"| "ms-screensketch:"=>Some("Microsoft.ScreenSketch_8wekyb3d8bbwe!App"),
            "ms-settings:"=>Some("windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel"),
            "calculator:"=>Some("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
            _=>None
        };
        if let Some(id)=id{return crate::sys::app_icon(&format!(r"shell:AppsFolder\{id}"))}
    }
    if target.is_empty() || (is_uri(target) && !is_apps_folder(target) && !target.starts_with("cmd:")) {
        return None;
    }
    crate::sys::app_icon(target)
}

fn data() -> Value {
    STORE.get().map(|s| s.get()).unwrap_or(Value::Null)
}

pub fn pinned() -> Vec<Value> {
    data()["pinned"].as_array().cloned().unwrap_or_default()
}

fn hidden() -> Vec<String> {
    data()["hidden"].as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

fn links() -> Vec<Value> {
    data()["links"].as_array().cloned().unwrap_or_default()
}

fn list() -> Value {
    let hid = hidden();
    let pins=pinned();
    let mut apps: Vec<Value> = pins.iter().map(|p| {
        let t = p["target"].as_str().unwrap_or("");
        json!({ "id": p["id"], "name": p["name"], "builtin": false, "exists": is_uri(t) || t.starts_with("cmd:") || Path::new(t).exists(), "icon": icon_for(t), "glyph": if is_apps_folder(t) { json!("app") } else { Value::Null } })
    }).collect();
    for b in builtins().into_iter().filter(|b| !hid.iter().any(|h| h == b.id)) {
        if pins.iter().any(|pin| {
            let target = pin["target"].as_str().unwrap_or("");
            target.eq_ignore_ascii_case(&b.target) ||
                (pin["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(&b.name)) &&
                    (is_apps_folder(target) || target.to_ascii_lowercase().ends_with(".lnk")))
        }) { continue; }
        let src = b.icon_from.clone().filter(|f| Path::new(f).exists()).unwrap_or(b.target.clone());
        let icon=match b.id {
            "calc" if cfg!(windows)=>icon_for("calculator:").or_else(||icon_for(&src)),
            "snip" if cfg!(windows)=>icon_for("ms-screenclip:").or_else(||icon_for(&src)),
            _=>icon_for(&src)
        };
        apps.push(json!({ "id": b.id, "name": b.name, "builtin": true, "glyph": b.glyph, "icon": icon }));
    }
    json!({ "apps": apps, "hiddenCount": hid.len() })
}

fn publish(core: &Core) {
    if let Some(s) = STORE.get() {
        s.save_soon();
    }
    let app = core.app.clone();
    std::thread::spawn(move || {
        use tauri::Emitter;
        let _ = app.emit("apps", list());
    });
}

fn publish_links(core: &Core) {
    if let Some(s) = STORE.get() {
        s.save_soon();
    }
    core.broadcast("links", Value::Array(links()));
}

pub fn launch_entry(core: &Core, name: &str, target: &str) -> bool {
    let res: Result<(), String> = if is_apps_folder(target) {
        std::process::Command::new("explorer.exe").arg(target).spawn().map(|_| ()).map_err(|e| e.to_string())
    } else if let Some(c) = target.strip_prefix("cmd:") {
        std::process::Command::new(c).spawn().map(|_| ()).map_err(|e| e.to_string())
    } else if cfg!(all(unix, not(target_os = "macos"))) && target.ends_with(".desktop") {
        let id = Path::new(target).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
        if crate::platform::first(&[("gtk-launch", &[&id]), ("gio", &["launch", target])]) { Ok(()) } else { Err("Could not start it".into()) }
    } else {
        open::that_detached(target).map_err(|e| e.to_string())
    };
    if let Err(e) = &res {
        core.notify(json!({ "title": name, "text": format!("Could not open: {e}"), "kind": "error" }));
    }
    res.is_ok()
}

pub fn launch(core: &Core, id: &str) -> bool {
    if let Some(p) = pinned().into_iter().find(|p| p["id"].as_str() == Some(id)) {
        return launch_entry(core, p["name"].as_str().unwrap_or(""), p["target"].as_str().unwrap_or(""));
    }
    if let Some(b) = builtins().into_iter().find(|b| b.id == id) {
        return launch_entry(core, &b.name, &b.target);
    }
    false
}

fn strip_ext(n: &str) -> String {
    let lower = n.to_lowercase();
    for e in [".exe", ".lnk", ".url", ".bat", ".cmd", ".appref-ms", ".app", ".desktop", ".appimage"] {
        if lower.ends_with(e) {
            return n[..n.len() - e.len()].to_string();
        }
    }
    n.to_string()
}

fn pin_paths(core: &Core, paths: Vec<String>) -> usize {
    let mut n = 0;
    STORE.get().unwrap().with(|v| {
        if !v["pinned"].is_array() {
            v["pinned"] = json!([]);
        }
        let list = v["pinned"].as_array_mut().unwrap();
        for p in paths {
            let p = if p.starts_with("\\\\?\\") && p.len() < 264 { p[4..].to_string() } else { p };
            let path = Path::new(&p);
            if !path.is_absolute() || !path.exists() || list.iter().any(|x| x["target"].as_str().map(|t| t.eq_ignore_ascii_case(&p)).unwrap_or(false)) {
                continue;
            }
            let base = path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
            let name = strip_ext(&base);
            list.push(json!({ "id": new_id(), "name": if name.is_empty() { base } else { name }, "target": p }));
            n += 1;
        }
    });
    if n > 0 {
        publish(core);
        core.notify(json!({ "title": "Launcher", "text": if n == 1 { "App added".to_string() } else { format!("{n} apps added") }, "kind": "done", "quiet": true }));
    }
    n
}

fn junk(name: &str) -> bool {
    let l = name.to_lowercase();
    JUNK.iter().any(|j| l.starts_with(j) || l.contains(&format!(" {j}")))
}

fn walk(dir: &Path, out: &mut Vec<(String, String)>, depth: u32) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if depth < 4 {
                walk(&p, out, depth + 1);
            }
            continue;
        }
        let n = e.file_name().to_string_lossy().to_string();
        let l = n.to_lowercase();
        if l.ends_with(".lnk") || l.ends_with(".url") || l.ends_with(".appref-ms") {
            let name = strip_ext(&n);
            if !junk(&name) {
                out.push((name, p.to_string_lossy().to_string()));
            }
        }
    }
}

#[cfg(all(unix, not(target_os = "macos")))]
fn parse_desktop(file: &Path) -> Option<(String, String)> {
    let txt = std::fs::read_to_string(file).ok()?;
    let sec = txt.split("\n[").find(|s| s.starts_with("[Desktop Entry]") || s.starts_with("Desktop Entry]"))?;
    let get = |k: &str| sec.lines().find_map(|l| l.strip_prefix(&format!("{k}=")).map(String::from));
    if get("Type").as_deref() != Some("Application") || get("NoDisplay").map(|v| v.eq_ignore_ascii_case("true")).unwrap_or(false) || get("Hidden").map(|v| v.eq_ignore_ascii_case("true")).unwrap_or(false) {
        return None;
    }
    let lang = std::env::var("LANG").unwrap_or_default().split(|c| c == '.' || c == '_').next().unwrap_or("").to_string();
    let name = (if lang.is_empty() { None } else { get(&format!("Name[{lang}]")) }).or_else(|| get("Name"))?;
    get("Exec")?;
    Some((name, file.to_string_lossy().to_string()))
}

fn installed(force: bool) -> Vec<Value> {
    if !force {
        if let Some((at, l)) = INSTALLED.lock().as_ref() {
            if now_ms() - at < 5 * 60 * 1000 {
                return l.clone();
            }
        }
    }
    let mut found: Vec<(String, String)> = Vec::new();
    #[cfg(windows)]
    {
        let pd = std::env::var("ProgramData").unwrap_or_else(|_| "C:\\ProgramData".into());
        walk(&PathBuf::from(pd).join("Microsoft\\Windows\\Start Menu\\Programs"), &mut found, 0);
        if let Some(a) = dirs::data_dir() {
            walk(&a.join("Microsoft\\Windows\\Start Menu\\Programs"), &mut found, 0);
        }
        if let Some((_, out, _)) = crate::platform::run("powershell.exe", &["-NoProfile", "-NonInteractive", "-Command", "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Get-StartApps | Select-Object Name,AppID | ConvertTo-Json -Compress"], 15) {
            if let Ok(v) = serde_json::from_str::<Value>(out.trim()) {
                let arr = if v.is_array() { v.as_array().cloned().unwrap_or_default() } else { vec![v] };
                for a in arr {
                    let (n, id) = (a["Name"].as_str().unwrap_or(""), a["AppID"].as_str().unwrap_or(""));
                    if !n.is_empty() && id.contains('!') && !junk(n) {
                        found.push((n.to_string(), format!("shell:AppsFolder\\{id}")));
                    }
                }
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        let home = dirs::home_dir().unwrap_or_default();
        for r in [PathBuf::from("/Applications"), PathBuf::from("/System/Applications"), home.join("Applications"), PathBuf::from("/System/Applications/Utilities"), PathBuf::from("/Applications/Utilities")] {
            if let Ok(rd) = std::fs::read_dir(&r) {
                for e in rd.flatten() {
                    let n = e.file_name().to_string_lossy().to_string();
                    if n.ends_with(".app") {
                        found.push((n.trim_end_matches(".app").to_string(), e.path().to_string_lossy().to_string()));
                    }
                }
            }
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let home = dirs::home_dir().unwrap_or_default();
        for r in [PathBuf::from("/usr/share/applications"), PathBuf::from("/usr/local/share/applications"), home.join(".local/share/applications"), PathBuf::from("/var/lib/flatpak/exports/share/applications"), home.join(".local/share/flatpak/exports/share/applications"), PathBuf::from("/var/lib/snapd/desktop/applications")] {
            if let Ok(rd) = std::fs::read_dir(&r) {
                for e in rd.flatten() {
                    if e.file_name().to_string_lossy().ends_with(".desktop") {
                        if let Some(d) = parse_desktop(&e.path()) {
                            found.push(d);
                        }
                    }
                }
            }
        }
    }
    found.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    let mut seen = std::collections::HashSet::new();
    let list: Vec<Value> = found.into_iter().filter(|(n, _)| seen.insert(n.to_lowercase())).map(|(n, t)| json!({ "name": n, "target": t, "icon": icon_for(&t) })).collect();
    *INSTALLED.lock() = Some((now_ms(), list.clone()));
    list
}

fn norm(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric() || *c == ' ').collect::<String>().trim().to_string()
}

pub async fn find_app(name: &str) -> Option<(String, String)> {
    let q = norm(name);
    if q.is_empty() {
        return None;
    }
    let mut pool: Vec<(String, String)> = pinned().iter().map(|p| (p["name"].as_str().unwrap_or("").to_string(), p["target"].as_str().unwrap_or("").to_string())).collect();
    pool.extend(builtins().into_iter().map(|b| (b.name, b.target)));
    let inst = tokio::task::spawn_blocking(|| installed(false)).await.unwrap_or_default();
    pool.extend(inst.iter().map(|i| (i["name"].as_str().unwrap_or("").to_string(), i["target"].as_str().unwrap_or("").to_string())));
    let tests: [&dyn Fn(&str) -> bool; 4] = [&|n: &str| n == q, &|n: &str| n.starts_with(&q), &|n: &str| n.contains(&q), &|n: &str| q.contains(n) && n.len() > 2];
    for t in tests {
        if let Some(x) = pool.iter().find(|(n, _)| t(&norm(n))) {
            return Some(x.clone());
        }
    }
    None
}

async fn fill_icons(core: Arc<Core>) {
    if FETCHING.swap(true, Ordering::SeqCst) {
        return;
    }
    for l in links() {
        let tried = l["iconTried"].as_i64().unwrap_or(0);
        if l["icon"].is_string() || (tried > 0 && now_ms() - tried < 3 * 86_400_000) {
            continue;
        }
        let icon = super::siteicon::site_icon(l["url"].as_str().unwrap_or("")).await;
        let id = l["id"].clone();
        STORE.get().unwrap().with(|v| {
            if let Some(list) = v["links"].as_array_mut() {
                if let Some(x) = list.iter_mut().find(|x| x["id"] == id) {
                    x["iconTried"] = json!(now_ms());
                    if let Some(i) = &icon {
                        x["icon"] = json!(i);
                    }
                }
            }
        });
        publish_links(&core);
    }
    FETCHING.store(false, Ordering::SeqCst);
}

pub fn start(core: &Arc<Core>) {
    let s = Store::open(core.data.join("launcher.json"), json!({ "pinned": [], "hidden": [], "links": default_links() }));
    s.with(|v| {
        if !v["links"].is_array() {
            v["links"] = default_links();
        }
    });
    let _ = STORE.set(s);
    let c = core.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(4)).await;
        fill_icons(c).await;
    });
}

pub fn stop(_core: &Core) {
    if let Some(s) = STORE.get() {
        s.flush();
    }
}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    let a0 = arg(args, 0);
    let out = match ch {
        "apps:list" => tokio::task::spawn_blocking(list).await.unwrap_or(Value::Null),
        "apps:launch" => json!(launch(core, &arg_s(args, 0))),
        "apps:pin" => {
            let paths = a0.as_array().map(|l| l.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
            json!(pin_paths(core, paths))
        }
        "apps:browse" => {
            use tauri_plugin_dialog::DialogExt;
            let mut d = core.app.dialog().file().set_title("Add an app to HoverDock");
            d = if cfg!(windows) {
                d.add_filter("Programs and shortcuts", &["exe", "lnk", "url", "bat", "cmd", "appref-ms"]).add_filter("All files", &["*"])
            } else if cfg!(target_os = "macos") {
                d.add_filter("Applications", &["app"]).add_filter("All files", &["*"])
            } else {
                d.add_filter("Apps", &["desktop", "AppImage", "sh"]).add_filter("All files", &["*"])
            };
            let picked = d.blocking_pick_files().unwrap_or_default();
            let paths: Vec<String> = picked.into_iter().filter_map(|f| f.into_path().ok()).map(|p| p.to_string_lossy().to_string()).collect();
            json!(pin_paths(core, paths))
        }
        "apps:installed" => {
            let force = a0.as_bool().unwrap_or(false);
            Value::Array(tokio::task::spawn_blocking(move || installed(force)).await.unwrap_or_default())
        }
        "apps:pinInstalled" => {
            let mut n = 0;
            if let Some(list) = a0.as_array() {
                STORE.get().unwrap().with(|v| {
                    if !v["pinned"].is_array() {
                        v["pinned"] = json!([]);
                    }
                    let pins = v["pinned"].as_array_mut().unwrap();
                    for it in list {
                        let (Some(t), Some(name)) = (it["target"].as_str(), it["name"].as_str()) else { continue };
                        let ok = if is_apps_folder(t) { t[17..].chars().all(|c| c.is_alphanumeric() || "_.!{}-~".contains(c)) } else { Path::new(t).is_absolute() && Path::new(t).exists() };
                        if !ok || pins.iter().any(|x| x["target"].as_str().map(|x| x.eq_ignore_ascii_case(t)).unwrap_or(false)) {
                            continue;
                        }
                        pins.push(json!({ "id": new_id(), "name": name.chars().take(60).collect::<String>(), "target": t }));
                        n += 1;
                    }
                });
            }
            if n > 0 {
                publish(core);
                core.notify(json!({ "title": "Launcher", "text": if n == 1 { "App added".to_string() } else { format!("{n} apps added") }, "kind": "done", "quiet": true }));
            }
            json!(n)
        }
        "apps:openInstalled" => {
            let t = arg_s(args, 0);
            let list = tokio::task::spawn_blocking(|| installed(false)).await.unwrap_or_default();
            match list.iter().find(|x| x["target"].as_str() == Some(&t)) {
                Some(it) => json!(launch_entry(core, it["name"].as_str().unwrap_or(""), &t)),
                None => json!(false),
            }
        }
        "links:list" => Value::Array(links()),
        "links:add" => {
            let mut name: String = arg_s(args, 0).trim().chars().take(30).collect();
            let mut u = arg_s(args, 1).trim().to_string();
            if !u.starts_with("http://") && !u.starts_with("https://") {
                u = format!("https://{u}");
            }
            let Ok(parsed) = url::Url::parse(&u) else { return Some(Ok(Value::Array(links()))) };
            if name.is_empty() {
                let h = parsed.host_str().unwrap_or("").trim_start_matches("www.");
                let first = h.split('.').next().unwrap_or("");
                let mut c = first.chars();
                name = c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default();
            }
            let n = links().len();
            STORE.get().unwrap().with(|v| {
                if let Some(l) = v["links"].as_array_mut() {
                    l.push(json!({ "id": format!("l-{}", new_id()), "name": name, "url": u, "color": LINK_COLORS[n % LINK_COLORS.len()] }));
                }
            });
            publish_links(core);
            tauri::async_runtime::spawn(fill_icons(core.clone()));
            Value::Array(links())
        }
        "links:remove" => {
            let id = arg_s(args, 0);
            STORE.get().unwrap().with(|v| {
                if let Some(l) = v["links"].as_array_mut() {
                    l.retain(|x| x["id"].as_str() != Some(&id));
                }
            });
            publish_links(core);
            Value::Array(links())
        }
        "links:open" => {
            let id = arg_s(args, 0);
            if let Some(l) = links().into_iter().find(|x| x["id"].as_str() == Some(&id)) {
                let _ = open::that_detached(l["url"].as_str().unwrap_or(""));
            }
            Value::Null
        }
        "apps:remove" => {
            let id = arg_s(args, 0);
            let is_builtin = builtins().iter().any(|b| b.id == id);
            STORE.get().unwrap().with(|v| {
                if is_builtin {
                    if !v["hidden"].is_array() {
                        v["hidden"] = json!([]);
                    }
                    let h = v["hidden"].as_array_mut().unwrap();
                    if !h.iter().any(|x| x.as_str() == Some(&id)) {
                        h.push(json!(id));
                    }
                } else if let Some(p) = v["pinned"].as_array_mut() {
                    p.retain(|x| x["id"].as_str() != Some(&id));
                }
            });
            publish(core);
            Value::Null
        }
        "apps:restore" => {
            STORE.get().unwrap().with(|v| v["hidden"] = json!([]));
            publish(core);
            Value::Null
        }
        _ => return None,
    };
    Some(Ok(out))
}

#[cfg(all(test,windows))]
#[test]
#[ignore="uses Windows Shell and the installed desktop apps"]
fn capture_shell_icons(){
 let data=list();
 let apps=data["apps"].as_array().unwrap();
 for app in apps {
  println!("{}: {} bytes",app["name"],app["icon"].as_str().unwrap_or("").len());
 }
 if let Ok(path)=std::env::var("HD_ICON_FIXTURE"){
    std::fs::write(path,serde_json::to_vec(apps).unwrap()).unwrap();
 }
 assert!(apps.iter().any(|a|a["icon"].is_string()));
}
