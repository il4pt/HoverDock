//! Lets the island answer Claude Code permission prompts.
//!
//! Claude Code starts `HoverDock --hd-approve` for its `PermissionRequest` hook. That short-lived
//! process sends the request to the running app over loopback and prints the answer. Without an
//! answer it prints nothing, and Claude Code asks in the terminal as usual.
use crate::core::Core;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const FLAG: &str = "--hd-approve";
/// Seconds Claude Code waits for the hook. The app gives up a little earlier.
pub const HOOK_TIMEOUT: u64 = 75;
const WAIT: Duration = Duration::from_secs(60);
const MAX_BODY: u64 = 2 * 1024 * 1024;
/// Longer requests cannot be reviewed in the island, so they are answered in the terminal.
const MAX_SHOWN: usize = 6000;

struct Pending {
    view: Value,
    answer: Sender<&'static str>,
}

static PENDING: Mutex<Vec<Pending>> = Mutex::new(Vec::new());

fn endpoint_file() -> std::path::PathBuf {
    crate::config::data_dir().join("approval.json")
}

pub fn waiting() -> bool {
    !PENDING.lock().is_empty()
}

fn list() -> Value {
    Value::Array(PENDING.lock().iter().map(|p| p.view.clone()).collect())
}

/// What the user has to read before allowing the tool.
fn detail(tool: &str, input: &Value) -> String {
    let s = |k: &str| input[k].as_str().unwrap_or("").to_string();
    match tool {
        "Bash" | "PowerShell" => s("command"),
        "Write" => format!("{}\n\n{}", s("file_path"), s("content")),
        "Edit" => {
            let mark = |sign: &str, text: String| text.lines().map(|l| format!("{sign} {l}\n")).collect::<String>();
            format!("{}\n\n{}{}", s("file_path"), mark("-", s("old_string")), mark("+", s("new_string")))
        }
        "WebFetch" => s("url"),
        "Read" => s("file_path"),
        _ => serde_json::to_string_pretty(input).unwrap_or_default(),
    }
}

/// Builds the card, or `None` when the request must be answered in the terminal.
fn card(req: &Value) -> Option<Value> {
    let tool = req["tool_name"].as_str().filter(|t| !t.is_empty())?;
    // These need a choice or typed text, not a yes or no.
    if matches!(tool, "AskUserQuestion" | "ExitPlanMode") {
        return None;
    }
    let text = detail(tool, &req["tool_input"]);
    if text.trim().is_empty() || text.chars().count() > MAX_SHOWN {
        return None;
    }
    let cwd = req["cwd"].as_str().unwrap_or("");
    let project = cwd.rsplit(['/', '\\']).find(|p| !p.is_empty()).unwrap_or("");
    Some(json!({ "id": crate::store::new_id(), "tool": tool, "detail": text, "project": project, "cwd": cwd }))
}

fn reply(decision: &str) -> Option<String> {
    let decision = match decision {
        "allow" => json!({ "behavior": "allow" }),
        "deny" => json!({ "behavior": "deny", "message": "The user denied this in HoverDock." }),
        _ => return None,
    };
    Some(json!({ "hookSpecificOutput": { "hookEventName": "PermissionRequest", "decision": decision } }).to_string())
}

fn gone(s: &TcpStream) -> bool {
    let _ = s.set_read_timeout(Some(Duration::from_millis(1)));
    matches!(s.peek(&mut [0u8; 1]), Ok(0)) || s.take_error().ok().flatten().is_some()
}

fn serve(core: &Core, mut stream: TcpStream, token: &str) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let Ok(copy) = stream.try_clone() else { return };
    let mut line = String::new();
    if BufReader::new(copy.take(MAX_BODY)).read_line(&mut line).is_err() {
        return;
    }
    let Ok(msg) = serde_json::from_str::<Value>(&line) else { return };
    if msg["token"].as_str() != Some(token) {
        return;
    }
    // Nothing can be shown here, so the terminal asks right away.
    let hidden = core.notch_hidden() || core.setting_b("streamQuiet") || crate::plus::LEAN.load(std::sync::atomic::Ordering::Relaxed);
    let Some(view) = card(&msg["request"]).filter(|_| !hidden) else { return };
    let id = view["id"].as_str().unwrap_or("").to_string();
    let (tx, rx) = channel();
    PENDING.lock().push(Pending { view, answer: tx });
    core.broadcast("approvals", list());
    let start = Instant::now();
    let answer = loop {
        match rx.recv_timeout(Duration::from_millis(300)) {
            Ok(a) => break a,
            Err(RecvTimeoutError::Disconnected) => break "",
            Err(RecvTimeoutError::Timeout) => {
                if start.elapsed() > WAIT || gone(&stream) {
                    break "";
                }
            }
        }
    };
    PENDING.lock().retain(|p| p.view["id"].as_str() != Some(id.as_str()));
    core.broadcast("approvals", list());
    let _ = stream.write_all(format!("{answer}\n").as_bytes());
}

pub fn start(core: &Arc<Core>) {
    let Ok(listener) = TcpListener::bind(("127.0.0.1", 0)) else { return };
    let Ok(addr) = listener.local_addr() else { return };
    let token: String = (0..4).map(|_| format!("{:016x}", rand::random::<u64>())).collect();
    let file = crate::store::Store::open(endpoint_file(), Value::Null);
    file.with(|v| *v = json!({ "port": addr.port(), "token": token }));
    file.flush_private();
    let core = core.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let (core, token) = (core.clone(), token.clone());
            std::thread::spawn(move || serve(&core, stream, &token));
        }
    });
}

pub fn stop(_core: &Core) {
    let _ = std::fs::remove_file(endpoint_file());
}

pub async fn handle(_core: &Arc<Core>, ch: &str, args: &[Value], label: &str) -> Option<Result<Value, String>> {
    Some(Ok(match ch {
        "approval:list" => list(),
        "approval:answer" if label == "island" => {
            let a = crate::store::arg(args, 0);
            let answer = match a["answer"].as_str() {
                Some("allow") => "allow",
                Some("deny") => "deny",
                _ => "",
            };
            let p = PENDING.lock();
            json!(p.iter().find(|p| p.view["id"] == a["id"]).map(|p| p.answer.send(answer).is_ok()).unwrap_or(false))
        }
        _ => return None,
    }))
}

fn ask(request: &Value, port: u16, token: &str) -> Option<String> {
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_millis(800)).ok()?;
    s.write_all(format!("{}\n", json!({ "token": token, "request": request })).as_bytes()).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(HOOK_TIMEOUT - 5))).ok()?;
    let mut line = String::new();
    BufReader::new(s.take(64)).read_line(&mut line).ok()?;
    reply(line.trim())
}

/// Entry point of the hook process.
pub fn client() {
    let mut raw = String::new();
    if std::io::stdin().take(MAX_BODY).read_to_string(&mut raw).is_err() {
        return;
    }
    let Ok(request) = serde_json::from_str::<Value>(&raw) else { return };
    let Some(end) = crate::store::read_json(&endpoint_file()) else { return };
    let port = end["port"].as_u64().and_then(|p| u16::try_from(p).ok()).unwrap_or(0);
    if let Some(out) = ask(&request, port, end["token"].as_str().unwrap_or("")) {
        println!("{out}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_the_whole_command() {
        let c = card(&json!({ "tool_name": "Bash", "tool_input": { "command": "rm -rf node_modules" }, "cwd": "C:\\work\\shop\\" })).unwrap();
        assert_eq!(c["detail"], "rm -rf node_modules");
        assert_eq!(c["project"], "shop");
        let e = card(&json!({ "tool_name": "Edit", "tool_input": { "file_path": "/a.rs", "old_string": "x", "new_string": "y\nz" } })).unwrap();
        assert_eq!(e["detail"], "/a.rs\n\n- x\n+ y\n+ z\n");
    }

    #[test]
    fn leaves_other_requests_to_the_terminal() {
        assert!(card(&json!({ "tool_name": "AskUserQuestion", "tool_input": { "questions": [] } })).is_none());
        assert!(card(&json!({ "tool_name": "Bash", "tool_input": { "command": "a".repeat(MAX_SHOWN + 1) } })).is_none());
        assert!(card(&json!({ "tool_name": "Bash", "tool_input": {} })).is_none());
        assert!(reply("").is_none());
        assert!(reply("yes").is_none());
    }

    #[test]
    fn answers_travel_back_to_the_hook() {
        let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = l.local_addr().unwrap().port();
        let t = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut line = String::new();
            BufReader::new(s.try_clone().unwrap()).read_line(&mut line).unwrap();
            let v: Value = serde_json::from_str(&line).unwrap();
            assert_eq!(v["token"], "t");
            s.write_all(b"deny\n").unwrap();
        });
        let out: Value = serde_json::from_str(&ask(&json!({ "tool_name": "Bash" }), port, "t").unwrap()).unwrap();
        t.join().unwrap();
        assert_eq!(out["hookSpecificOutput"]["decision"]["behavior"], "deny");
        assert_eq!(out["hookSpecificOutput"]["hookEventName"], "PermissionRequest");
    }
}
