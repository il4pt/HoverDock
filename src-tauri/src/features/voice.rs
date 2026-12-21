use crate::core::{platform, Core};
use crate::store::{arg, arg_s, now_ms, Store};
use base64::Engine;
use once_cell::sync::OnceCell;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut};

const B64: base64::engine::GeneralPurpose = base64::engine::general_purpose::STANDARD;
const ACTIONS: [&str; 21] = ["open_app", "open_url", "search", "media", "volume", "add_task", "focus", "timer", "remind", "run_command", "wallpaper", "clip", "record", "power_mode", "open_page", "keep_awake", "lock_pc", "type_text", "tidy_desktop", "start_chat", "answer"];
const PAGES: [&str; 17] = ["home", "music", "tasks", "focus", "clipboard", "shelf", "launcher", "clips", "system", "processes", "performance", "dev", "wallpaper", "theme", "settings", "voice", "about"];
const SEARCH: [(&str, &str); 12] = [
    ("google", "https://www.google.com/search?q="), ("youtube", "https://www.youtube.com/results?search_query="), ("amazon", "https://www.amazon.com/s?k="),
    ("wikipedia", "https://en.wikipedia.org/w/index.php?search="), ("maps", "https://www.google.com/maps/search/"), ("spotify", "https://open.spotify.com/search/"),
    ("github", "https://github.com/search?q="), ("images", "https://www.google.com/search?tbm=isch&q="), ("translate", "https://translate.google.com/?sl=auto&tl=en&text="),
    ("news", "https://news.google.com/search?q="), ("twitter", "https://x.com/search?q="), ("reddit", "https://www.reddit.com/search/?q="),
];
const CAT_VOICES: [(&str, &str, &str, &str); 4] = [("sweet", "Leda", "coral", "Sweet"), ("bright", "Autonoe", "nova", "Bright"), ("playful", "Laomedeia", "shimmer", "Playful"), ("calm", "Vindemiatrix", "sage", "Calm")];
const TTS_STYLE: &str = "Speak clearly, naturally and concisely.";

struct Provider {
    id: &'static str,
    name: &'static str,
    free: bool,
    key_url: &'static str,
    base: &'static str,
    stt: &'static str,
    llm: &'static str,
}

const PROVIDERS: [Provider; 3] = [
    Provider { id: "gemini", name: "Google Gemini", free: true, key_url: "https://aistudio.google.com/apikey", base: "", stt: "", llm: "" },
    Provider { id: "groq", name: "Groq", free: true, key_url: "https://console.groq.com/keys", base: "https://api.groq.com/openai/v1", stt: "whisper-large-v3-turbo", llm: "llama-3.3-70b-versatile" },
    Provider { id: "openai", name: "OpenAI", free: false, key_url: "https://platform.openai.com/api-keys", base: "https://api.openai.com/v1", stt: "gpt-4o-mini-transcribe", llm: "gpt-4o-mini" },
];

static STORE: OnceCell<Arc<Store>> = OnceCell::new();
static BUSY: AtomicBool = AtomicBool::new(false);
static REGISTERED: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
static TTS_CACHE: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());
static TTS_MODEL: Mutex<(String, bool)> = Mutex::new((String::new(), false));
static REMINDER_GEN: Mutex<u64> = Mutex::new(0);

fn provider(id: &str) -> Option<&'static Provider> {
    PROVIDERS.iter().find(|p| p.id == id)
}

fn cfg(core: &Core) -> Value {
    let mut c = json!({ "enabled": true, "provider": "gemini", "hotkey": "Ctrl+Shift+Space", "dictateHotkey": "Ctrl+Alt+D", "speak": false, "catVoice": "sweet", "conversation": false });
    crate::store::merge(&mut c, &core.setting("voice"));
    c
}

fn set_cfg(core: &Core, patch: Value) {
    let mut c = cfg(core);
    crate::store::merge(&mut c, &patch);
    core.update_settings(json!({ "voice": c }));
}

#[cfg(windows)]
mod secret {
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB};

    fn blob(b: &[u8]) -> CRYPT_INTEGER_BLOB {
        CRYPT_INTEGER_BLOB { cbData: b.len() as u32, pbData: b.as_ptr() as *mut u8 }
    }

    pub fn protect(b: &[u8]) -> Option<Vec<u8>> {
        unsafe {
            let mut out = CRYPT_INTEGER_BLOB::default();
            CryptProtectData(&blob(b), None, None, None, None, 0, &mut out).ok()?;
            let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
            let _ = LocalFree(Some(HLOCAL(out.pbData as _)));
            Some(v)
        }
    }

    pub fn unprotect(b: &[u8]) -> Option<Vec<u8>> {
        unsafe {
            let mut out = CRYPT_INTEGER_BLOB::default();
            CryptUnprotectData(&blob(b), None, None, None, None, 0, &mut out).ok()?;
            let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
            let _ = LocalFree(Some(HLOCAL(out.pbData as _)));
            Some(v)
        }
    }

    pub fn electron(data_dir: &std::path::Path, cipher: &[u8]) -> Option<String> {
        use aes_gcm::aead::{Aead, KeyInit};
        if cipher.len() < 3 + 12 + 16 || &cipher[..3] != b"v10" {
            return None;
        }
        let state = crate::store::read_json(&data_dir.join("Local State"))?;
        let enc = state["os_crypt"]["encrypted_key"].as_str()?;
        let raw = base64::Engine::decode(&base64::engine::general_purpose::STANDARD, enc).ok()?;
        let key = unprotect(raw.strip_prefix(b"DPAPI")?)?;
        let aes = aes_gcm::Aes256Gcm::new_from_slice(&key).ok()?;
        let nonce = aes_gcm::Nonce::from_slice(&cipher[3..15]);
        let plain = aes.decrypt(nonce, &cipher[15..]).ok()?;
        String::from_utf8(plain).ok()
    }
}

pub(crate) fn get_key(core: &Core, p: &str) -> String {
    let Some(s) = STORE.get() else { return String::new() };
    let v = s.get()["keys"][p].as_str().unwrap_or("").to_string();
    if v.is_empty() {
        return String::new();
    }
    if let Some(r) = v.strip_prefix("dpapi:") {
        #[cfg(windows)]
        {
            return B64.decode(r).ok().and_then(|b| secret::unprotect(&b)).and_then(|b| String::from_utf8(b).ok()).unwrap_or_default();
        }
        #[cfg(not(windows))]
        {
            let _ = r;
            return String::new();
        }
    }
    if let Some(r) = v.strip_prefix("b64:") {
        return B64.decode(r).ok().and_then(|b| String::from_utf8(b).ok()).unwrap_or_default();
    }
    let Ok(raw) = B64.decode(&v) else { return String::new() };
    #[cfg(windows)]
    {
        if let Some(k) = secret::electron(&core.data, &raw) {
            set_key(p, &k);
            return k;
        }
    }
    let _ = core;
    String::from_utf8(raw).ok().filter(|s| s.chars().all(|c| !c.is_control())).unwrap_or_default()
}

pub(crate) fn set_key(p: &str, key: &str) {
    let Some(s) = STORE.get() else { return };
    let stored = if key.is_empty() {
        Value::Null
    } else {
        #[cfg(windows)]
        let v = secret::protect(key.as_bytes()).map(|b| format!("dpapi:{}", B64.encode(b))).unwrap_or_else(|| format!("b64:{}", B64.encode(key)));
        #[cfg(not(windows))]
        let v = format!("b64:{}", B64.encode(key));
        json!(v)
    };
    s.with(|v| {
        if !v["keys"].is_object() {
            v["keys"] = json!({});
        }
        if stored.is_null() {
            v["keys"].as_object_mut().unwrap().remove(p);
        } else {
            v["keys"][p] = stored;
        }
    });
    s.flush_private();
}

fn masked(k: &str) -> String {
    let c: Vec<char> = k.chars().collect();
    if c.len() < 8 {
        return if k.is_empty() { String::new() } else { "••••".into() };
    }
    format!("{}••••{}", c[..4].iter().collect::<String>(), c[c.len() - 4..].iter().collect::<String>())
}

fn mock() -> bool {
    cfg!(debug_assertions) && std::env::var("HD_VOICE_MOCK").is_ok()
}

pub fn view(core: &Core) -> Value {
    let c = cfg(core);
    let mut out = c.clone();
    let prov = c["provider"].as_str().unwrap_or("gemini").to_string();
    out["providers"] = Value::Array(PROVIDERS.iter().map(|p| {
        let k = get_key(core, p.id);
        json!({ "id": p.id, "name": p.name, "free": p.free, "keyUrl": p.key_url, "key": masked(&k), "hasKey": !k.is_empty() })
    }).collect());
    out["ready"] = json!(!get_key(core, &prov).is_empty() || mock());
    out["catVoices"] = Value::Array(CAT_VOICES.iter().map(|v| json!({ "id": v.0, "name": v.3 })).collect());
    out["aiVoice"] = json!(prov != "groq");
    out
}

fn system_prompt(mode: &str) -> String {
    let pc = match platform() {
        "darwin" => "Mac",
        "linux" => "Linux PC",
        _ => "Windows PC",
    };
    if mode == "dictate" {
        return "You turn a spoken recording into clean written text, as the speaker meant it.\nFix false starts, self-corrections (\"at nine... no, ten\" -> \"at ten\"), filler words, punctuation and capitalisation.\nKeep the speaker's language (Turkish stays Turkish, English stays English) and their meaning; do not add anything.\nReturn JSON: {\"transcript\": what was literally said, \"reply\": \"\", \"actions\": [{\"type\": \"type_text\", \"text\": the clean text}]}.\nIf nothing intelligible was said, return an empty actions list.".into();
    }
    if mode == "chat" {
        return format!("You are HoverDock, a helpful desktop assistant on the user's {pc}.\nYou are having a spoken conversation. Listen to the recording and answer like a friend would: natural, kind, a little playful.\nReply in the language the user spoke. Keep each reply short (one to three sentences, under 45 words) because it is read aloud.\nAsk a follow-up question now and then so the talk keeps going, but do not interrogate. Never use emoji or markdown.\nIf the user asks you to do something on the PC, do it with actions (same list as below) and mention it in your reply.\nReturn JSON only: {{\"transcript\": exactly what was said, \"reply\": what you say back, \"actions\": [...], \"end\": true only when the user says goodbye or wants to stop talking}}.\nActions you can use: open_app {{app}}, open_url {{url}}, search {{query, site}}, media {{command}}, volume {{level|command}}, add_task {{title, due}},\nfocus {{minutes}}, timer {{minutes}}, remind {{text, minutes}}, wallpaper {{command}}, tidy_desktop {{}}, lock_pc {{}}, answer {{}}.");
    }
    let sites: Vec<&str> = SEARCH.iter().map(|s| s.0).collect();
    format!("You are the voice of HoverDock, a helpful assistant that lives in a notch at the top of the user's computer (a {pc}).
Listen to the recording and decide what the user wants. Reply in the language the user spoke (Turkish or English or other).
Return JSON only: {{\"transcript\": exactly what was said, \"reply\": one short friendly sentence saying what you did or answering, \"actions\": [...]}}.
Each action is an object with \"type\" plus the fields it needs:
- open_app {{app}}: start a program by name (e.g. \"Spotify\", \"Discord\", \"Visual Studio Code\", \"Notepad\", \"Calculator\").
- open_url {{url}}: open a website (full https URL).
- search {{query, site}}: site is one of {} (default google).
- media {{command}}: play, pause, toggle, next, previous (music / video playing on the PC).
- volume {{level}} 0-100, or {{command}}: up, down, mute.
- add_task {{title, due}}: due is YYYY-MM-DD or empty.
- focus {{minutes}}: start a focus (pomodoro) session; minutes optional.
- timer {{minutes}}: a countdown timer.
- remind {{text, minutes}}: remind the user of something after that many minutes (convert times like \"at 18:30\" using the current time).
- run_command {{command}}: run one of the user's saved HoverDock commands by its name (only from the list below).
- wallpaper {{command}}: next, previous or random desktop wallpaper.
- clip {{}}: save the last moments of the screen (Instant Replay).  record {{command}}: start or stop screen recording.
- power_mode {{mode}}: silent, balanced or performance.
- open_page {{page}}: open a HoverDock page: {}.
- keep_awake {{on}}: true or false.  lock_pc {{}}: lock the computer.
- type_text {{text}}: type text where the cursor is (when the user asks to write/type something).
- start_chat {{}}: the user wants to have a conversation or just chat (\"let's talk\", \"sohbet edelim\", \"konuşalım\"); reply warmly.
- tidy_desktop {{}}: tidy up / clean up / organise the desktop (\"masaüstünü topla\"): HoverDock sorts loose files on the desktop into folders by type.
- answer {{}}: just answer a question in \"reply\" (no action on the PC).
Several actions may be combined in order. If the request is unclear or impossible, explain briefly in \"reply\" and return no actions.
Never invent apps or commands that were not asked for. Keep \"reply\" under 20 words.", sites.join(", "), PAGES.join(", "))
}

fn schema() -> Value {
    json!({
        "type": "OBJECT",
        "properties": {
            "transcript": { "type": "STRING" }, "reply": { "type": "STRING" }, "end": { "type": "BOOLEAN" },
            "actions": { "type": "ARRAY", "items": { "type": "OBJECT", "properties": {
                "type": { "type": "STRING", "enum": ACTIONS }, "app": { "type": "STRING" }, "url": { "type": "STRING" }, "query": { "type": "STRING" }, "site": { "type": "STRING" },
                "command": { "type": "STRING" }, "level": { "type": "NUMBER" }, "title": { "type": "STRING" }, "due": { "type": "STRING" }, "minutes": { "type": "NUMBER" },
                "text": { "type": "STRING" }, "mode": { "type": "STRING" }, "food": { "type": "STRING" }, "page": { "type": "STRING" }, "on": { "type": "BOOLEAN" }
            }, "required": ["type"] } }
        },
        "required": ["transcript", "reply", "actions"]
    })
}

struct ApiErr {
    status: u16,
    msg: String,
}

fn client(timeout: u64) -> reqwest::Client {
    reqwest::Client::builder().timeout(std::time::Duration::from_secs(timeout)).build().unwrap_or_default()
}

async fn send_json(req: reqwest::RequestBuilder) -> Result<Value, ApiErr> {
    let r = req.send().await.map_err(|e| ApiErr { status: 0, msg: if e.is_timeout() { "The AI took too long to answer".into() } else { format!("network: {e}") } })?;
    let status = r.status().as_u16();
    let text = r.text().await.unwrap_or_default();
    let body: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if !(200..300).contains(&status) {
        let msg = body["error"]["message"].as_str().map(String::from).or_else(|| body["error"].as_str().map(String::from)).unwrap_or_else(|| text.chars().take(200).collect());
        return Err(ApiErr { status, msg: msg.chars().take(240).collect() });
    }
    Ok(body)
}

fn parse(txt: &str) -> Result<Value, ApiErr> {
    let bad = || ApiErr { status: 0, msg: "I couldn't make sense of that. Try saying it again.".into() };
    let (a, b) = (txt.find('{').ok_or_else(bad)?, txt.rfind('}').ok_or_else(bad)?);
    let o: Value = serde_json::from_str(&txt[a..=b]).map_err(|_| bad())?;
    Ok(json!({ "transcript": o["transcript"].as_str().unwrap_or(""), "reply": o["reply"].as_str().unwrap_or(""), "actions": if o["actions"].is_array() { o["actions"].clone() } else { json!([]) }, "end": o["end"].as_bool() == Some(true) }))
}

fn turns(history: &Value) -> Vec<(String, String)> {
    let list = history.as_array().cloned().unwrap_or_default();
    let start = list.len().saturating_sub(12);
    list[start..].iter().filter_map(|h| {
        let t = h["text"].as_str()?.trim();
        if t.is_empty() {
            return None;
        }
        Some((if h["role"].as_str() == Some("model") { "model".into() } else { "user".into() }, t.chars().take(600).collect()))
    }).collect()
}

async fn gemini(core: &Core, wav: &[u8], mode: &str, ctx: &str, history: &Value) -> Result<Value, ApiErr> {
    let key = get_key(core, "gemini");
    let mut last = ApiErr { status: 0, msg: "No model answered".into() };
    for model in ["gemini-flash-latest", "gemini-2.5-flash"] {
        let mut contents: Vec<Value> = turns(history).into_iter().map(|(r, t)| json!({ "role": r, "parts": [{ "text": t }] })).collect();
        contents.push(json!({ "role": "user", "parts": [{ "inlineData": { "mimeType": "audio/wav", "data": B64.encode(wav) } }, { "text": ctx }] }));
        let body = json!({ "systemInstruction": { "parts": [{ "text": system_prompt(mode) }] }, "contents": contents, "generationConfig": { "temperature": 0.2, "responseMimeType": "application/json", "responseSchema": schema() } });
        let req = client(30).post(format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent")).header("x-goog-api-key", &key).json(&body);
        match send_json(req).await {
            Ok(b) => {
                let txt: String = b["candidates"][0]["content"]["parts"].as_array().map(|p| p.iter().filter_map(|x| x["text"].as_str()).collect()).unwrap_or_default();
                return parse(&txt);
            }
            Err(e) => {
                let retry = [404, 429, 500, 503].contains(&e.status);
                last = e;
                if !retry {
                    break;
                }
            }
        }
    }
    Err(last)
}

async fn openai_like(core: &Core, id: &str, wav: &[u8], mode: &str, ctx: &str, history: &Value) -> Result<Value, ApiErr> {
    let p = provider(id).unwrap();
    let key = get_key(core, id);
    let part = reqwest::multipart::Part::bytes(wav.to_vec()).file_name("speech.wav").mime_str("audio/wav").map_err(|e| ApiErr { status: 0, msg: e.to_string() })?;
    let form = reqwest::multipart::Form::new().part("file", part).text("model", p.stt);
    let stt = send_json(client(30).post(format!("{}/audio/transcriptions", p.base)).bearer_auth(&key).multipart(form)).await?;
    let transcript = stt["text"].as_str().unwrap_or("").trim().to_string();
    if transcript.is_empty() {
        return Ok(json!({ "transcript": "", "reply": "", "actions": [], "end": false }));
    }
    let mut messages = vec![json!({ "role": "system", "content": format!("{}\nThe recording has already been transcribed for you; \"transcript\" must repeat it.", system_prompt(mode)) })];
    for (r, t) in turns(history) {
        messages.push(json!({ "role": if r == "model" { "assistant" } else { "user" }, "content": t }));
    }
    messages.push(json!({ "role": "user", "content": format!("{ctx}\n\nThe user said: \"{transcript}\"") }));
    let chat = send_json(client(30).post(format!("{}/chat/completions", p.base)).bearer_auth(&key).json(&json!({ "model": p.llm, "temperature": 0.2, "response_format": { "type": "json_object" }, "messages": messages }))).await?;
    let mut out = parse(chat["choices"][0]["message"]["content"].as_str().unwrap_or(""))?;
    if out["transcript"].as_str().unwrap_or("").is_empty() {
        out["transcript"] = json!(transcript);
    }
    Ok(out)
}

fn context_text(core: &Core) -> String {
    let now = chrono::Local::now().format("%A, %e %B %Y, %H:%M").to_string();
    let cmds: Vec<String> = core.config.lock()["commands"].as_array().map(|l| l.iter().filter_map(|c| c["name"].as_str().map(String::from)).collect()).unwrap_or_default();
    let persona = match core.setting("catPersona").as_str().unwrap_or("calm") {
        "playful" => "playful and cheerful, no emoji",
        "sassy" => "witty and a little sassy, but always helpful",
        "shy" => "shy and sweet, very short replies",
        _ => "calm and gentle, short sentences",
    };
    let mut lines = vec![
        format!("Current date and time: {now}."),
        format!("User's saved HoverDock commands: {}.", if cmds.is_empty() { "none".to_string() } else { cmds.join(", ") }),
        format!("You are HoverDock. Personality: {persona}."),
    ];
    let m = crate::sys::MEDIA.lock().clone();
    if m["has"].as_bool() == Some(true) {
        lines.push(format!("Now playing: {} by {} ({}).", m["title"].as_str().unwrap_or(""), m["artist"].as_str().unwrap_or(""), if m["playing"].as_bool() == Some(true) { "playing" } else { "paused" }));
    }
    lines.join("\n")
}

async fn run(core: &Arc<Core>, a: &Value) -> Option<String> {
    let s = |k: &str| a[k].as_str().unwrap_or("").to_string();
    let num = |k: &str, d: f64| a[k].as_f64().or_else(|| a[k].as_str().and_then(|x| x.parse().ok())).unwrap_or(d);
    match a["type"].as_str().unwrap_or("") {
        "open_app" => {
            let name = s("app");
            let found = super::launcher::find_app(&name).await;
            match found {
                Some((n, t)) => {
                    super::launcher::launch_entry(core, &n, &t);
                    Some(format!("Opened {n}"))
                }
                None => Some(format!("Could not find “{name}”")),
            }
        }
        "open_url" => {
            let mut u = s("url").trim().to_string();
            if !u.starts_with("http://") && !u.starts_with("https://") {
                u = format!("https://{u}");
            }
            let parsed = url::Url::parse(&u).ok()?;
            let _ = open::that_detached(&u);
            Some(format!("Opened {}", parsed.host_str().unwrap_or("")))
        }
        "search" => {
            let site = s("site").to_lowercase();
            let (name, base) = SEARCH.iter().find(|x| x.0 == site).copied().unwrap_or(SEARCH[0]);
            let q: String = url::form_urlencoded::byte_serialize(s("query").as_bytes()).collect();
            let _ = open::that_detached(format!("{base}{q}"));
            Some(format!("Searched {name}"))
        }
        "media" => {
            let cmd = match s("command").to_lowercase().as_str() {
                "next" => "next",
                "previous" | "prev" => "prev",
                _ => "toggle",
            };
            crate::sys::media_cmd(core, cmd, None);
            Some("Music".into())
        }
        "volume" => {
            let cmd = s("command").to_lowercase();
            if cmd == "mute" {
                crate::sys::toggle_mute();
                return Some("Muted".into());
            }
            let cur = crate::sys::VOLUME.lock()["v"].as_f64().unwrap_or(50.0);
            let level = if !a["level"].is_null() { num("level", cur) } else if cmd == "up" { cur + 10.0 } else if cmd == "down" { cur - 10.0 } else { cur };
            let level = level.max(0.0).min(100.0);
            crate::sys::set_volume(level / 100.0);
            Some(format!("Volume {}%", level.round()))
        }
        "add_task" => {
            let title = s("title");
            if title.is_empty() {
                return None;
            }
            let due = s("due");
            let due = if due.len() == 10 && due.chars().nth(4) == Some('-') { json!(due) } else { Value::Null };
            super::productivity::save_task(core, &json!({ "title": title, "due": due }));
            Some("Task added".into())
        }
        "focus" => {
            super::productivity::start_focus(core, &json!({ "mode": "pomodoro" }));
            Some("Focus started".into())
        }
        "timer" => {
            let m = num("minutes", 5.0);
            super::productivity::start_focus(core, &json!({ "mode": "countdown", "minutes": m }));
            Some(format!("{m} minute timer"))
        }
        "remind" => {
            let mins = num("minutes", 10.0).max(0.1).min(7.0 * 24.0 * 60.0);
            let text: String = (if s("text").is_empty() { "Reminder".to_string() } else { s("text") }).chars().take(200).collect();
            STORE.get().unwrap().with(|v| {
                if !v["reminders"].is_array() {
                    v["reminders"] = json!([]);
                }
                v["reminders"].as_array_mut().unwrap().push(json!({ "at": now_ms() + (mins * 60000.0) as i64, "text": text }));
            });
            STORE.get().unwrap().flush();
            schedule_reminders(core);
            Some(if mins < 60.0 { format!("Reminder in {} min", mins.round()) } else { format!("Reminder in {:.1} h", mins / 60.0) })
        }
        "run_command" => {
            let q = s("command").to_lowercase();
            let list = core.config.lock()["commands"].as_array().cloned().unwrap_or_default();
            let c = list.iter().find(|x| x["name"].as_str().map(|n| n.to_lowercase() == q).unwrap_or(false)).or_else(|| list.iter().find(|x| x["name"].as_str().map(|n| { let n = n.to_lowercase(); n.contains(&q) || q.contains(&n) }).unwrap_or(false))).cloned();
            match c {
                Some(c) => {
                    core.run_command(&c);
                    Some(format!("Ran {}", c["name"].as_str().unwrap_or("")))
                }
                None => Some(format!("No command called “{}”", s("command"))),
            }
        }
        "wallpaper" => {
            let cmd = s("command").to_lowercase();
            super::wallpaper::step(core, if cmd == "random" { 0 } else if cmd == "previous" { -1 } else { 1 }).await;
            Some("Wallpaper changed".into())
        }
        "clip" => {
            super::recorder::save_clip(core).await;
            Some("Saving clip".into())
        }
        "record" => {
            super::recorder::toggle_record(core).await;
            Some("Recording".into())
        }
        "power_mode" => {
            let m = s("mode").to_lowercase();
            if ["silent", "balanced", "performance"].contains(&m.as_str()) {
                super::power::apply(core, &m, "voice").await;
                return Some(format!("{m} mode"));
            }
            None
        }
        "open_page" => {
            let p = s("page");
            let pg = if PAGES.contains(&p.as_str()) { p } else { "home".into() };
            core.show_menu(Some(pg.clone()));
            Some(format!("Opened {pg}"))
        }
        "keep_awake" => {
            let on = a["on"].as_bool() != Some(false);
            core.update_settings(json!({ "keepAwake": on }));
            core.apply_keep_awake();
            Some(if on { "Keep awake on".into() } else { "Keep awake off".into() })
        }
        "lock_pc" => {
            crate::platform::power("lock");
            Some("Locked".into())
        }
        "type_text" => {
            let text = s("text");
            if text.is_empty() {
                return None;
            }
            let before = super::clipboard::read_text();
            super::clipboard::copy_text(&text);
            tokio::task::spawn_blocking(crate::sys::paste).await.ok();
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(800)).await;
                super::clipboard::copy_text(&before);
            });
            Some("Typed".into())
        }
        "tidy_desktop" => {
            let c = core.clone();
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(900)).await;
                super::tidy::run(&c).await;
            });
            Some("Tidying the desktop".into())
        }
        _ => None,
    }
}

fn schedule_reminders(core: &Arc<Core>) {
    let gen = {
        let mut g = REMINDER_GEN.lock();
        *g += 1;
        *g
    };
    let next = STORE.get().and_then(|s| s.get()["reminders"].as_array().and_then(|l| l.iter().filter_map(|r| r["at"].as_i64()).min()));
    let Some(at) = next else { return };
    let c = core.clone();
    std::thread::spawn(move || {
        let wait = (at - now_ms()).max(500).min(i32::MAX as i64) as u64;
        std::thread::sleep(std::time::Duration::from_millis(wait));
        if *REMINDER_GEN.lock() != gen {
            return;
        }
        let now = now_ms() + 500;
        let due: Vec<Value> = STORE.get().unwrap().with(|v| {
            let list = v["reminders"].as_array().cloned().unwrap_or_default();
            let (due, keep): (Vec<Value>, Vec<Value>) = list.into_iter().partition(|r| r["at"].as_i64().unwrap_or(0) <= now);
            v["reminders"] = Value::Array(keep);
            due
        });
        STORE.get().unwrap().flush();
        for r in due {
            c.notify(json!({ "title": "Reminder", "text": r["text"], "kind": "attention", "sound": "chime", "sticky": true }));
        }
        schedule_reminders(&c);
    });
}

fn mock_answer(mode: &str, history: &Value) -> Value {
    if mode == "chat" {
        let n = turns(history).iter().filter(|t| t.0 == "user").count();
        return if n >= 2 {
            json!({ "transcript": "Tamam görüşürüz", "reply": "Görüşürüz! Ben buradayım, istediğin zaman seslen.", "actions": [], "end": true })
        } else {
            json!({ "transcript": if n > 0 { "Bugün biraz yorgunum" } else { "Selam HoverDock, nasılsın?" }, "reply": if n > 0 { "Biraz mola ver, sana bir çay iyi gelir. Ne yapmak istersin?" } else { "Selam! Çok iyiyim, seni görmek güzel. Senin günün nasıl geçiyor?" }, "actions": [], "end": false })
        };
    }
    if mode == "dictate" {
        return json!({ "transcript": "uh so lets meet at nine no ten", "reply": "", "actions": [{ "type": "type_text", "text": "Let's meet at ten." }], "end": false });
    }
    json!({ "transcript": "Next wallpaper", "reply": "Done.", "actions": [{ "type": "wallpaper", "command": "next" }], "end": false })
}

async fn process_audio(core: &Arc<Core>, wav: Vec<u8>, mode: &str, history: Value) -> Value {
    if BUSY.swap(true, Ordering::SeqCst) {
        return json!({ "error": "Still working on the last request" });
    }
    let c = cfg(core);
    let provider = if mock() { "mock".to_string() } else { c["provider"].as_str().unwrap_or("gemini").to_string() };
    if provider != "mock" && get_key(core, &provider).is_empty() {
        BUSY.store(false, Ordering::SeqCst);
        return json!({ "error": "needs-key" });
    }
    let ctx = context_text(core);
    let res = match provider.as_str() {
        "mock" => Ok(mock_answer(mode, &history)),
        "gemini" => gemini(core, &wav, mode, &ctx, &history).await,
        p => openai_like(core, p, &wav, mode, &ctx, &history).await,
    };
    let out = match res {
        Ok(o) => {
            let mut done: Vec<String> = Vec::new();
            let mut start_chat = false;
            for a in o["actions"].as_array().cloned().unwrap_or_default().iter().take(6) {
                let t = a["type"].as_str().unwrap_or("");
                if !ACTIONS.contains(&t) {
                    continue;
                }
                if t == "start_chat" {
                    start_chat = true;
                    continue;
                }
                if let Some(r) = run(core, a).await {
                    done.push(r);
                }
            }
            json!({ "transcript": o["transcript"], "reply": o["reply"], "done": done, "mode": mode, "end": o["end"].as_bool() == Some(true), "startChat": start_chat })
        }
        Err(e) => {
            let m = e.msg.to_lowercase();
            let msg = if ["api key", "permission", "unauth", "401", "403"].iter().any(|x| m.contains(x)) || e.status == 401 || e.status == 403 {
                "The AI key was rejected. Check it in Voice settings.".to_string()
            } else if e.status == 429 || m.contains("quota") || m.contains("rate limit") || m.contains("exhausted") {
                "The free AI limit is used up for now. Try again in a minute.".to_string()
            } else if e.status >= 500 || m.contains("overloaded") || m.contains("unavailable") {
                "The AI is busy right now. Try again in a moment.".to_string()
            } else if m.starts_with("network") {
                "No internet connection.".to_string()
            } else {
                e.msg
            };
            json!({ "error": msg })
        }
    };
    BUSY.store(false, Ordering::SeqCst);
    out
}

fn wav_from_pcm(pcm: &[u8], rate: u32) -> Vec<u8> {
    let mut h = Vec::with_capacity(44 + pcm.len());
    h.extend_from_slice(b"RIFF");
    h.extend_from_slice(&(36 + pcm.len() as u32).to_le_bytes());
    h.extend_from_slice(b"WAVEfmt ");
    h.extend_from_slice(&16u32.to_le_bytes());
    h.extend_from_slice(&1u16.to_le_bytes());
    h.extend_from_slice(&1u16.to_le_bytes());
    h.extend_from_slice(&rate.to_le_bytes());
    h.extend_from_slice(&(rate * 2).to_le_bytes());
    h.extend_from_slice(&2u16.to_le_bytes());
    h.extend_from_slice(&16u16.to_le_bytes());
    h.extend_from_slice(b"data");
    h.extend_from_slice(&(pcm.len() as u32).to_le_bytes());
    h.extend_from_slice(pcm);
    h
}

fn as_wav(b: Vec<u8>, rate: u32) -> Vec<u8> {
    if b.starts_with(b"RIFF") {
        b
    } else {
        wav_from_pcm(&b, rate)
    }
}

async fn speak_gemini(key: &str, text: &str, voice: &str) -> Option<Vec<u8>> {
    let (known, old) = TTS_MODEL.lock().clone();
    if !old {
        let mut models = vec!["gemini-3.8-flash-tts", "gemini-3.8-flash-lite-tts", "gemini-3.1-flash-tts-preview"];
        if !known.is_empty() {
            models.sort_by_key(|m| *m != known);
        }
        for model in models {
            let body = json!({ "model": model, "input": [{ "type": "user_input", "content": [{ "type": "text", "text": text, "annotations": [{ "type": "speech_metadata", "style": TTS_STYLE }] }] }], "response_format": { "type": "audio" }, "generation_config": { "speech_config": [{ "voice": voice }] } });
            match send_json(client(15).post("https://generativelanguage.googleapis.com/v1beta/interactions").header("x-goog-api-key", key).json(&body)).await {
                Ok(b) => {
                    let audio = b["steps"].as_array().into_iter().flatten().flat_map(|s| s["content"].as_array().cloned().unwrap_or_default()).filter(|c| c["data"].is_string() && (c["type"].as_str() == Some("audio") || c["mime_type"].as_str().unwrap_or(c["mimeType"].as_str().unwrap_or("")).contains("audio"))).last();
                    if let Some(a) = audio {
                        *TTS_MODEL.lock() = (model.to_string(), false);
                        return B64.decode(a["data"].as_str().unwrap_or("")).ok().map(|b| as_wav(b, 24000));
                    }
                }
                Err(e) => {
                    if ![404, 400, 429, 500, 503].contains(&e.status) {
                        return None;
                    }
                }
            }
        }
    }
    for model in ["gemini-2.5-flash-preview-tts", "gemini-2.5-pro-preview-tts"] {
        let body = json!({ "contents": [{ "parts": [{ "text": format!("{TTS_STYLE}\n\n{text}") }] }], "generationConfig": { "responseModalities": ["AUDIO"], "speechConfig": { "voiceConfig": { "prebuiltVoiceConfig": { "voiceName": voice } } } } });
        match send_json(client(15).post(format!("https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent")).header("x-goog-api-key", key).json(&body)).await {
            Ok(b) => {
                let part = b["candidates"][0]["content"]["parts"].as_array().and_then(|p| p.iter().find(|x| x["inlineData"].is_object()).cloned())?;
                let mime = part["inlineData"]["mimeType"].as_str().unwrap_or("");
                let rate = mime.split("rate=").nth(1).and_then(|r| r.split(|c: char| !c.is_ascii_digit()).next()).and_then(|n| n.parse().ok()).unwrap_or(24000);
                *TTS_MODEL.lock() = (String::new(), true);
                return B64.decode(part["inlineData"]["data"].as_str().unwrap_or("")).ok().map(|b| as_wav(b, rate));
            }
            Err(e) => {
                if ![404, 400, 429, 500, 503].contains(&e.status) {
                    return None;
                }
            }
        }
    }
    None
}

async fn tts(core: &Core, text: &str) -> Option<String> {
    let c = cfg(core);
    let text: String = text.trim().chars().take(600).collect();
    let cv = c["catVoice"].as_str().unwrap_or("sweet").to_string();
    if text.is_empty() || cv == "windows" {
        return None;
    }
    let v = CAT_VOICES.iter().find(|x| x.0 == cv).unwrap_or(&CAT_VOICES[0]);
    let prov = c["provider"].as_str().unwrap_or("gemini").to_string();
    let key = get_key(core, &prov);
    if key.is_empty() || (prov != "gemini" && prov != "openai") {
        return None;
    }
    let id = format!("{prov}|{cv}|{text}");
    if let Some((_, w)) = TTS_CACHE.lock().iter().find(|x| x.0 == id) {
        return Some(w.clone());
    }
    let wav = if prov == "gemini" {
        speak_gemini(&key, &text, v.1).await?
    } else {
        let r = client(30).post(format!("{}/audio/speech", PROVIDERS[2].base)).bearer_auth(&key).json(&json!({ "model": "gpt-4o-mini-tts", "voice": v.2, "input": text, "instructions": TTS_STYLE, "response_format": "wav" })).send().await.ok()?;
        if !r.status().is_success() {
            return None;
        }
        r.bytes().await.ok()?.to_vec()
    };
    let enc = B64.encode(wav);
    let mut cache = TTS_CACHE.lock();
    if cache.len() > 20 {
        cache.remove(0);
    }
    cache.push((id, enc.clone()));
    Some(enc)
}

async fn test_key(core: &Core, p: &str, key: &str) -> Value {
    let k = if key.is_empty() { get_key(core, p) } else { key.to_string() };
    if k.is_empty() {
        return json!({ "ok": false, "error": "No key" });
    }
    let req = if p == "gemini" {
        client(15).get("https://generativelanguage.googleapis.com/v1beta/models?pageSize=1").header("x-goog-api-key", &k)
    } else {
        let Some(pr) = provider(p) else { return json!({ "ok": false, "error": "Unknown provider" }) };
        client(15).get(format!("{}/models", pr.base)).bearer_auth(&k)
    };
    match send_json(req).await {
        Ok(_) => json!({ "ok": true }),
        Err(e) => json!({ "ok": false, "error": if [400, 401, 403].contains(&e.status) { "This key was not accepted".to_string() } else { e.msg } }),
    }
}

pub(crate) fn to_shortcut(s: &str) -> String {
    s.split('+').map(|p| match p.trim().to_lowercase().as_str() {
        "ctrl" | "control" => "Control".to_string(),
        "cmd" | "command" | "meta" | "super" => "Super".to_string(),
        "cmdorctrl" | "commandorcontrol" => "CommandOrControl".to_string(),
        "alt" | "option" => "Alt".to_string(),
        "shift" => "Shift".to_string(),
        _ => p.trim().to_string(),
    }).collect::<Vec<_>>().join("+")
}

pub fn release_hotkeys(core: &Core) {
    for (k, _) in REGISTERED.lock().drain(..) {
        let _ = core.app.global_shortcut().unregister(k.as_str());
    }
}

pub fn register_hotkeys(core: &Arc<Core>) -> Vec<String> {
    let gs = core.app.global_shortcut();
    release_hotkeys(core);
    let c = cfg(core);
    let mut failed = Vec::new();
    if c["enabled"].as_bool() == Some(false) {
        return failed;
    }
    for (key, mode) in [(c["hotkey"].as_str().unwrap_or(""), "command"), (c["dictateHotkey"].as_str().unwrap_or(""), "dictate")] {
        if key.is_empty() {
            continue;
        }
        let sc = to_shortcut(key);
        match gs.register(sc.as_str()) {
            Ok(_) => REGISTERED.lock().push((sc, mode.to_string())),
            Err(_) => failed.push(key.to_string()),
        }
    }
    failed
}

pub fn on_shortcut(core: &Arc<Core>, sc: &Shortcut) -> bool {
    let reg = REGISTERED.lock().clone();
    for (k, mode) in reg {
        if let Ok(s) = k.parse::<Shortcut>() {
            if s.id() == sc.id() {
                let m = if mode == "command" && cfg(core)["conversation"].as_bool() == Some(true) { "chat" } else { mode.as_str() };
                core.start_listening(m);
                return true;
            }
        }
    }
    false
}

pub fn start(core: &Arc<Core>) {
    let s = Store::open(core.data.join("voice.json"), json!({ "keys": {}, "reminders": [] }));
    let _ = STORE.set(s);
    schedule_reminders(core);
}

pub fn stop(core: &Core) {
    release_hotkeys(core);
    if let Some(s) = STORE.get() {
        s.flush();
    }
}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    let out = match ch {
        "voice:get" => view(core),
        "voice:process" => {
            let wav = B64.decode(arg_s(args, 0)).unwrap_or_default();
            let mode = arg_s(args, 1);
            let mode = if mode == "dictate" || mode == "chat" { mode } else { "command".into() };
            process_audio(core, wav, &mode, arg(args, 2)).await
        }
        "voice:speak" => tts(core, &arg_s(args, 0)).await.map(Value::String).unwrap_or(Value::Null),
        "voice:setKey" => {
            let p = arg_s(args, 0);
            let key = arg_s(args, 1).trim().to_string();
            if provider(&p).is_none() {
                return Some(Ok(view(core)));
            }
            if !key.is_empty() {
                let t = test_key(core, &p, &key).await;
                if t["ok"].as_bool() != Some(true) {
                    let mut v = view(core);
                    v["error"] = t["error"].clone();
                    return Some(Ok(v));
                }
            }
            set_key(&p, &key);
            if !key.is_empty() {
                set_cfg(core, json!({ "provider": p }));
            }
            core.broadcast("voice", view(core));
            view(core)
        }
        "voice:test" => test_key(core, &arg_s(args, 0), "").await,
        "voice:settings" => {
            let patch = arg(args, 0);
            if !patch.is_object() {
                return Some(Ok(view(core)));
            }
            let mut next = json!({});
            for k in ["enabled", "speak", "conversation"] {
                if let Some(b) = patch[k].as_bool() {
                    next[k] = json!(b);
                }
            }
            if let Some(v) = patch["catVoice"].as_str() {
                if v == "windows" || CAT_VOICES.iter().any(|c| c.0 == v) {
                    next["catVoice"] = json!(v);
                }
            }
            if let Some(v) = patch["voiceName"].as_str() {
                next["voiceName"] = json!(v.chars().take(120).collect::<String>());
            }
            if let Some(v) = patch["provider"].as_str() {
                if provider(v).is_some() {
                    next["provider"] = json!(v);
                }
            }
            for k in ["hotkey", "dictateHotkey"] {
                if let Some(v) = patch[k].as_str() {
                    next[k] = json!(v.chars().take(60).collect::<String>());
                }
            }
            set_cfg(core, next);
            let failed = register_hotkeys(core);
            core.broadcast("voice", view(core));
            let mut v = view(core);
            v["failedHotkeys"] = json!(failed);
            v
        }
        _ => return None,
    };
    Some(Ok(out))
}

