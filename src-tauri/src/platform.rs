use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

#[cfg(windows)]
pub const NO_WINDOW: u32 = 0x0800_0000;

pub fn hidden(cmd: &str) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(cmd);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(NO_WINDOW);
    }
    c
}

pub fn run(cmd: &str, args: &[&str], timeout_s: u64) -> Option<(i32, String, String)> {
    let mut child = hidden(cmd).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().ok()?;
    let start = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() > Duration::from_secs(timeout_s) => {
                let _ = child.kill();
                break;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(30)),
            Err(_) => break,
        }
    }
    let out = child.wait_with_output().ok()?;
    Some((out.status.code().unwrap_or(-1), String::from_utf8_lossy(&out.stdout).to_string(), String::from_utf8_lossy(&out.stderr).to_string()))
}

pub fn ok(cmd: &str, args: &[&str]) -> bool {
    run(cmd, args, 10).map(|r| r.0 == 0).unwrap_or(false)
}

pub fn first(cmds: &[(&str, &[&str])]) -> bool {
    cmds.iter().any(|(c, a)| ok(c, a))
}

pub fn which(cmd: &str) -> bool {
    let path = std::env::var("PATH").unwrap_or_default();
    let sep = if cfg!(windows) { ';' } else { ':' };
    path.split(sep).any(|d| {
        let p = Path::new(d).join(cmd);
        p.is_file() || (cfg!(windows) && p.with_extension("exe").is_file())
    })
}

/// Apps opened from Finder get a short PATH without Homebrew, npm or user installs.
pub fn extend_path() {
    if !cfg!(target_os = "macos") {
        return;
    }
    let home = dirs::home_dir().unwrap_or_default();
    let mut all: Vec<std::path::PathBuf> = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect();
    for d in ["/opt/homebrew/bin", "/usr/local/bin"] {
        all.push(d.into());
    }
    for d in [".local/bin", ".local/node/bin", ".cargo/bin", ".bun/bin", ".volta/bin", ".npm-global/bin", ".claude/local"] {
        all.push(home.join(d));
    }
    all.push("/Applications/Ollama.app/Contents/Resources".into());
    let mut seen = std::collections::HashSet::new();
    all.retain(|p| p.is_dir() && seen.insert(p.clone()));
    if let Ok(v) = std::env::join_paths(all) {
        std::env::set_var("PATH", v);
    }
}

#[cfg_attr(windows, allow(dead_code))]
pub fn osa(script: &str) -> Option<String> {
    run("osascript", &["-e", script], 5).filter(|r| r.0 == 0).map(|r| r.1)
}

#[cfg_attr(windows, allow(dead_code))]
pub fn shq(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

#[cfg_attr(windows, allow(dead_code))]
pub fn asq(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

pub fn shell_output(cmd: &str, dir: &Path, timeout_s: u64) -> Result<(i32, String, String), String> {
    #[cfg(windows)]
    let mut c = {
        use std::os::windows::process::CommandExt;
        let mut c = hidden("cmd.exe");
        c.raw_arg(format!("/d /s /c \"{cmd}\""));
        c
    };
    #[cfg(not(windows))]
    let mut c = {
        let mut c = Command::new("sh");
        c.arg("-c").arg(cmd);
        c
    };
    let mut child = c.current_dir(dir).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
    let start = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() > Duration::from_secs(timeout_s) => {
                let _ = child.kill();
                return Err("took too long".into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
            Err(e) => return Err(e.to_string()),
        }
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    Ok((out.status.code().unwrap_or(-1), decode(&out.stdout), decode(&out.stderr)))
}

pub fn decode(b: &[u8]) -> String {
    match std::str::from_utf8(b) {
        Ok(s) => s.to_string(),
        Err(_) => b.iter().map(|&c| if c < 128 { c as char } else { cp_char(c) }).collect(),
    }
}

fn cp_char(c: u8) -> char {
    const TR: [(u8, char); 12] = [(0x80, 'Ç'), (0x81, 'ü'), (0x87, 'ç'), (0x8D, 'ı'), (0x94, 'ö'), (0x98, 'İ'), (0x99, 'Ö'), (0x9A, 'Ü'), (0x9E, 'Ş'), (0x9F, 'ş'), (0xA6, 'Ğ'), (0xA7, 'ğ')];
    TR.iter().find(|(k, _)| *k == c).map(|(_, v)| *v).unwrap_or('?')
}

pub fn open_terminal(name: &str, command: &str, cwd: &Path, done_exe: Option<&str>) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let safe: String = name.chars().filter(|c| !"&|<>^\"%!".contains(*c)).take(60).collect();
        let safe = if safe.is_empty() { "Command".to_string() } else { safe };
        let mut line = format!("title {safe} - HoverDock & {command}");
        if let Some(exe) = done_exe {
            line.push_str(&format!(" & {exe} --hd-event cmd-done --hd-name \"{safe}\" --hd-code !errorlevel!"));
        }
        let mut c = Command::new("cmd.exe");
        c.raw_arg("/v:on /k ").raw_arg(&line).current_dir(cwd).creation_flags(0x0000_0010);
        return c.spawn().map(|_| ()).map_err(|e| e.to_string());
    }
    #[cfg(not(windows))]
    {
        let safe: String = name.chars().filter(|c| !"\"'`$\\".contains(*c)).take(60).collect();
        let done = done_exe.map(|e| format!("; {e} --hd-event cmd-done --hd-name \"{safe}\" --hd-code $?")).unwrap_or_default();
        let line = format!("cd {}; {}{}", shq(&cwd.to_string_lossy()), command, done);
        if cfg!(target_os = "macos") {
            return osa(&format!("tell application \"Terminal\"\nactivate\ndo script {}\nend tell", asq(&line))).map(|_| ()).ok_or_else(|| "Terminal did not open".into());
        }
        let keep = format!("{line}; exec \"${{SHELL:-bash}}\"");
        let terms: [(&str, Vec<&str>); 7] = [
            ("x-terminal-emulator", vec!["-e", "bash", "-lc"]), ("gnome-terminal", vec!["--", "bash", "-lc"]), ("konsole", vec!["-e", "bash", "-lc"]),
            ("xfce4-terminal", vec!["-x", "bash", "-lc"]), ("kitty", vec!["bash", "-lc"]), ("alacritty", vec!["-e", "bash", "-lc"]), ("xterm", vec!["-e", "bash", "-lc"]),
        ];
        for (t, args) in terms.iter() {
            if !which(t) {
                continue;
            }
            return Command::new(t).args(args).arg(&keep).current_dir(cwd).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map(|_| ()).map_err(|e| e.to_string());
        }
        Err("No terminal app found".into())
    }
}

pub fn power(act: &str) {
    let act = act.to_string();
    std::thread::spawn(move || {
        #[cfg(windows)]
        {
            match act.as_str() {
                "lock" => {
                    let _ = hidden("rundll32.exe").arg("user32.dll,LockWorkStation").spawn();
                }
                "sleep" => unsafe {
                    let _ = windows::Win32::System::Power::SetSuspendState(false, false, false);
                },
                "restart" => {
                    let _ = hidden("shutdown.exe").args(["/r", "/t", "0"]).spawn();
                }
                "shutdown" => {
                    let _ = hidden("shutdown.exe").args(["/s", "/t", "0"]).spawn();
                }
                _ => {}
            }
        }
        #[cfg(target_os = "macos")]
        {
            match act.as_str() {
                "lock" => {
                    ok("pmset", &["displaysleepnow"]);
                }
                "sleep" => {
                    ok("pmset", &["sleepnow"]);
                }
                "restart" => {
                    osa("tell application \"System Events\" to restart");
                }
                "shutdown" => {
                    osa("tell application \"System Events\" to shut down");
                }
                _ => {}
            }
        }
        #[cfg(all(unix, not(target_os = "macos")))]
        {
            match act.as_str() {
                "lock" => {
                    first(&[("loginctl", &["lock-session"]), ("xdg-screensaver", &["lock"]), ("gnome-screensaver-command", &["-l"])]);
                }
                "sleep" => {
                    ok("systemctl", &["suspend"]);
                }
                "restart" => {
                    ok("systemctl", &["reboot"]);
                }
                "shutdown" => {
                    ok("systemctl", &["poweroff"]);
                }
                _ => {}
            }
        }
    });
}

pub fn task_manager() {
    #[cfg(windows)]
    {
        let _ = Command::new("taskmgr.exe").spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").args(["-a", "Activity Monitor"]).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        for t in ["gnome-system-monitor", "plasma-systemmonitor", "ksysguard", "xfce4-taskmanager"] {
            if which(t) {
                let _ = Command::new(t).spawn();
                break;
            }
        }
    }
}

/// Interface languages. Each one except English has a dictionary in src/renderer/lang.
pub const LANGUAGES: [&str; 6] = ["en", "tr", "de", "es", "fr", "ru"];

/// The interface language. Automatic follows the system.
pub fn language(settings: &serde_json::Value) -> &'static str {
    static SYSTEM: once_cell::sync::Lazy<&'static str> = once_cell::sync::Lazy::new(|| {
        #[cfg(windows)]
        let name = {
            let mut b = [0u16; 85];
            let n = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut b) };
            String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize])
        };
        #[cfg(target_os = "macos")]
        let name = run("defaults", &["read", "-g", "AppleLocale"], 3).map(|r| r.1).unwrap_or_default();
        #[cfg(all(unix, not(target_os = "macos")))]
        let name = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty())).unwrap_or_default();
        let name = name.to_lowercase();
        LANGUAGES.iter().find(|l| name.starts_with(**l)).copied().unwrap_or("en")
    });
    let chosen = settings["language"].as_str().unwrap_or("auto");
    LANGUAGES.iter().find(|l| **l == chosen).copied().unwrap_or(*SYSTEM)
}

/// The command that starts HoverDock from outside when it runs from an MSIX package.
/// The real path in WindowsApps is not reachable for other programs.
pub fn package_alias() -> Option<String> {
    #[cfg(windows)]
    {
        static ALIAS: once_cell::sync::Lazy<Option<String>> = once_cell::sync::Lazy::new(|| {
            let mut n = 0u32;
            let r = unsafe { windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName(&mut n, None) };
            // Without a package the call reports APPMODEL_ERROR_NO_PACKAGE.
            (r == windows::Win32::Foundation::ERROR_INSUFFICIENT_BUFFER).then(|| dirs::data_local_dir().unwrap_or_default().join("Microsoft/WindowsApps/HoverDock.exe").to_string_lossy().into_owned())
        });
        return ALIAS.clone();
    }
    #[cfg(not(windows))]
    None
}

/// Windows manages start-up for packaged apps, so the Run key does not apply.
#[cfg(windows)]
fn startup_task(on: bool) {
    std::thread::spawn(move || {
        use windows::ApplicationModel::{StartupTask, StartupTaskState};
        let set = || -> windows::core::Result<()> {
            let t = StartupTask::GetAsync(&windows::core::HSTRING::from("HoverDockStartup"))?.join()?;
            match (on, t.State()?) {
                (true, StartupTaskState::Disabled) => t.RequestEnableAsync()?.join().map(|_| ()),
                (false, StartupTaskState::Enabled) => t.Disable(),
                _ => Ok(()),
            }
        };
        let _ = set();
    });
}

/// True when Windows started the packaged app at sign-in. A startup task has no arguments.
pub fn started_at_sign_in() -> bool {
    #[cfg(windows)]
    if package_alias().is_some() {
        use windows::ApplicationModel::{Activation::ActivationKind, AppInstance};
        return AppInstance::GetActivatedEventArgs().and_then(|a| a.Kind()).is_ok_and(|k| k == ActivationKind::StartupTask);
    }
    false
}

pub fn apply_autostart(on: bool) {
    if cfg!(debug_assertions) {
        return;
    }
    #[cfg(windows)]
    if package_alias().is_some() {
        return startup_task(on);
    }
    let exe = std::env::current_exe().map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
    #[cfg(windows)]
    {
        use windows::core::HSTRING;
        use windows::Win32::System::Registry::*;
        unsafe {
            let mut key = HKEY::default();
            if RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from("Software\\Microsoft\\Windows\\CurrentVersion\\Run"), Some(0), KEY_SET_VALUE, &mut key).is_ok() {
                let name = HSTRING::from("com.hoverdock.app");
                if on {
                    let val: Vec<u16> = format!("\"{exe}\" --hidden").encode_utf16().chain(std::iter::once(0)).collect();
                    let bytes = std::slice::from_raw_parts(val.as_ptr() as *const u8, val.len() * 2);
                    let _ = RegSetValueExW(key, &name, Some(0), REG_SZ, Some(bytes));
                } else {
                    let _ = RegDeleteValueW(key, &name);
                }
                let _ = RegCloseKey(key);
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        let dir = dirs::home_dir().unwrap_or_default().join("Library/LaunchAgents");
        let file = dir.join("com.hoverdock.app.plist");
        if on {
            let _ = std::fs::create_dir_all(&dir);
            // Only an installed app bundle has a path that still works at the next login.
            let Some((root, _)) = exe.split_once(".app/").filter(|_| !exe.starts_with("/Volumes/") && !exe.contains("/AppTranslocation/")) else { return };
            let app = format!("{root}.app").replace('&', "&amp;").replace('<', "&lt;");
            let plist = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict><key>Label</key><string>com.hoverdock.app</string><key>ProgramArguments</key><array><string>/usr/bin/open</string><string>-a</string><string>{app}</string><string>--args</string><string>--hidden</string></array><key>RunAtLoad</key><true/></dict></plist>\n");
            let _ = std::fs::write(file, plist);
        } else {
            let _ = std::fs::remove_file(file);
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let file = dirs::config_dir().unwrap_or_default().join("autostart/hoverdock.desktop");
        if on {
            let _ = std::fs::create_dir_all(file.parent().unwrap());
            let target = std::env::var("APPIMAGE").unwrap_or(exe);
            let _ = std::fs::write(&file, format!("[Desktop Entry]\nType=Application\nName=HoverDock\nExec=\"{target}\" --hidden\nX-GNOME-Autostart-enabled=true\n"));
        } else {
            let _ = std::fs::remove_file(file);
        }
    }
}

pub fn reveal(path: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", path.display())).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").arg("-R").arg(path).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = open::that_detached(path.parent().unwrap_or(path));
    }
}
