//! Live calendars from private iCal links (Google, Outlook, iCloud and others).
//! Links are secrets, so they are kept with the API keys and never shown in full.
use super::voice;
use crate::core::Core;
use crate::store::{arg_s, now_ms};
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, NaiveDateTime, TimeZone, Utc, Weekday};
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

const KEY: &str = "calendars";
const MAX_LINKS: usize = 5;
const MAX_SIZE: usize = 12 * 1024 * 1024;
const REFRESH_MS: i64 = 10 * 60_000;
const DAYS_AHEAD: i64 = 14;

#[derive(Clone, Debug, PartialEq)]
struct Event {
    name: String,
    at: i64,
    end: i64,
    all_day: bool,
    place: String,
    join: String,
}

#[derive(Default)]
struct State {
    /// By link id, so a calendar that is offline keeps its last known events.
    events: HashMap<String, Vec<Event>>,
    errors: HashMap<String, String>,
    checked: i64,
}

impl State {
    fn all(&self) -> Vec<&Event> {
        let mut l: Vec<&Event> = self.events.values().flatten().collect();
        l.sort_by(|a, b| (a.at, &a.name).cmp(&(b.at, &b.name)));
        l.dedup();
        l
    }
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

/* iCalendar */

struct Line {
    name: String,
    params: HashMap<String, String>,
    value: String,
}

fn lines(raw: &str) -> Vec<Line> {
    let flat = raw.replace("\r\n", "\n").replace("\n ", "").replace("\n\t", "");
    flat.lines().filter_map(|l| {
        // The value starts at the first colon outside quotes.
        let mut quoted = false;
        let at = l.char_indices().find(|(_, c)| {
            quoted ^= *c == '"';
            *c == ':' && !quoted
        })?.0;
        let (head, value) = (&l[..at], &l[at + 1..]);
        let mut parts = head.split(';');
        let name = parts.next()?.to_uppercase();
        let params = parts.filter_map(|p| p.split_once('=')).map(|(k, v)| (k.to_uppercase(), v.trim_matches('"').to_string())).collect();
        Some(Line { name, params, value: value.to_string() })
    }).collect()
}

fn unescape(s: &str) -> String {
    let mut out = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        match c {
            '\\' => match it.next() {
                Some('n' | 'N') => out.push('\n'),
                Some(x) => out.push(x),
                None => {}
            },
            c => out.push(c),
        }
    }
    out
}

fn stamp(v: &str) -> Option<NaiveDateTime> {
    let v = v.trim().trim_end_matches('Z');
    if v.len() == 8 {
        return NaiveDate::parse_from_str(v, "%Y%m%d").ok()?.and_hms_opt(0, 0, 0);
    }
    NaiveDateTime::parse_from_str(v, "%Y%m%dT%H%M%S").ok()
}

fn offset(v: &str) -> Option<i64> {
    let sign = if v.starts_with('-') { -1 } else { 1 };
    let d = v.trim_start_matches(['+', '-']);
    let n = |r: std::ops::Range<usize>| d.get(r).and_then(|x| x.parse::<i64>().ok());
    Some(sign * (n(0..2)? * 3600 + n(2..4)? * 60 + n(4..6).unwrap_or(0)))
}

/// One STANDARD or DAYLIGHT block of a time zone.
struct Shift {
    from: NaiveDateTime,
    to_offset: i64,
    rule: Option<String>,
}

#[derive(Default)]
struct Zones(HashMap<String, Vec<Shift>>);

impl Zones {
    fn to_ms(&self, wall: NaiveDateTime, zone: Option<&str>, utc: bool) -> i64 {
        if utc {
            return wall.and_utc().timestamp_millis();
        }
        if let Some(shifts) = zone.and_then(|z| self.0.get(z)).filter(|s| !s.is_empty()) {
            let latest = shifts.iter().filter_map(|s| {
                let at = match &s.rule {
                    Some(r) if wall > s.from => expand(s.from, r, wall - Duration::days(400), wall, 8).last().copied().or(Some(s.from)),
                    _ => (s.from <= wall).then_some(s.from),
                }?;
                Some((at, s.to_offset))
            }).max_by_key(|(at, _)| *at);
            let off = latest.map(|l| l.1).unwrap_or(shifts[0].to_offset);
            return wall.and_utc().timestamp_millis() - off * 1000;
        }
        // Floating times, and zones the file does not describe, count as this computer's time.
        Local.from_local_datetime(&wall).earliest().map(|d| d.timestamp_millis()).unwrap_or_else(|| wall.and_utc().timestamp_millis())
    }
}

fn weekday(s: &str) -> Option<Weekday> {
    Some(match s {
        "MO" => Weekday::Mon,
        "TU" => Weekday::Tue,
        "WE" => Weekday::Wed,
        "TH" => Weekday::Thu,
        "FR" => Weekday::Fri,
        "SA" => Weekday::Sat,
        "SU" => Weekday::Sun,
        _ => return None,
    })
}

fn month_len(d: NaiveDate) -> u32 {
    let (y, m) = if d.month() == 12 { (d.year() + 1, 1) } else { (d.year(), d.month() + 1) };
    NaiveDate::from_ymd_opt(y, m, 1).and_then(|n| n.pred_opt()).map(|n| n.day()).unwrap_or(30)
}

/// Dates of a recurrence rule between `lo` and `hi`, in wall-clock time.
/// Covers daily to yearly rules with INTERVAL, COUNT, UNTIL, BYDAY, BYMONTHDAY, BYMONTH, BYSETPOS and WKST.
fn expand(start: NaiveDateTime, rule: &str, lo: NaiveDateTime, hi: NaiveDateTime, limit: usize) -> Vec<NaiveDateTime> {
    let r: HashMap<String, String> = rule.split(';').filter_map(|p| p.split_once('=')).map(|(k, v)| (k.to_uppercase(), v.to_uppercase())).collect();
    let list = |k: &str| r.get(k).map(|v| v.split(',').map(|x| x.trim().to_string()).collect::<Vec<_>>()).unwrap_or_default();
    let nums = |k: &str| list(k).iter().filter_map(|x| x.parse::<i64>().ok()).collect::<Vec<_>>();
    let freq = r.get("FREQ").map(String::as_str).unwrap_or("");
    if !matches!(freq, "DAILY" | "WEEKLY" | "MONTHLY" | "YEARLY") {
        return if start >= lo && start <= hi { vec![start] } else { vec![] };
    }
    let every = r.get("INTERVAL").and_then(|v| v.parse::<i64>().ok()).unwrap_or(1).max(1);
    let count = r.get("COUNT").and_then(|v| v.parse::<usize>().ok());
    let until = r.get("UNTIL").and_then(|v| stamp(v).map(|d| if v.len() == 8 { d + Duration::days(1) - Duration::seconds(1) } else { d }));
    let wkst = r.get("WKST").and_then(|v| weekday(v)).unwrap_or(Weekday::Mon);
    let (months, month_days, set_pos) = (nums("BYMONTH"), nums("BYMONTHDAY"), nums("BYSETPOS"));
    let days: Vec<(i64, Weekday)> = list("BYDAY").iter().filter_map(|d| {
        let cut = d.len().checked_sub(2)?;
        Some((d.get(..cut)?.parse().unwrap_or(0), weekday(d.get(cut..)?)?))
    }).collect();
    let first = start.date();
    let week = |d: NaiveDate| d.week(wkst).first_day();
    let period = |d: NaiveDate| match freq {
        "DAILY" => (d - first).num_days(),
        "WEEKLY" => (week(d) - week(first)).num_weeks(),
        "MONTHLY" => (d.year() - first.year()) as i64 * 12 + d.month() as i64 - first.month() as i64,
        _ => (d.year() - first.year()) as i64,
    };
    let fits = |d: NaiveDate| {
        if !months.is_empty() && !months.contains(&(d.month() as i64)) {
            return false;
        }
        let len = month_len(d) as i64;
        let day = d.day() as i64;
        if !month_days.is_empty() && !month_days.iter().any(|m| *m == day || *m < 0 && len + m + 1 == day) {
            return false;
        }
        if !days.is_empty() {
            // "2TU" counts inside the month, or inside the year for a yearly rule without months.
            let (pos, total) = if freq == "YEARLY" && months.is_empty() { (d.ordinal() as i64, if d.leap_year() { 366 } else { 365 }) } else { (day, len) };
            return days.iter().any(|(n, w)| *w == d.weekday() && (*n == 0 || *n > 0 && (pos - 1) / 7 + 1 == *n || *n < 0 && (total - pos) / 7 + 1 == -n));
        }
        if !month_days.is_empty() {
            return true;
        }
        match freq {
            "DAILY" => true,
            "WEEKLY" => d.weekday() == first.weekday(),
            "MONTHLY" => d.day() == first.day(),
            _ => d.day() == first.day() && (!months.is_empty() || d.month() == first.month()),
        }
    };
    // Whole periods are collected first, because BYSETPOS picks from a complete one.
    let mut out = vec![];
    let mut found = 0usize;
    let mut day = match freq {
        "WEEKLY" => week(first),
        "MONTHLY" => first.with_day(1).unwrap_or(first),
        "YEARLY" => first.with_ordinal(1).unwrap_or(first),
        _ => first,
    };
    let last = until.map(|u| u.min(hi)).unwrap_or(hi).date();
    while day <= last {
        let p = period(day);
        let mut set = vec![];
        while period(day) == p {
            if p % every == 0 && fits(day) {
                set.push(day);
            }
            let Some(next) = day.succ_opt() else { return out };
            day = next;
        }
        let n = set.len() as i64;
        for (i, d) in set.into_iter().enumerate() {
            let i = i as i64;
            if !set_pos.is_empty() && !set_pos.iter().any(|s| *s == i + 1 || *s < 0 && n + s == i) {
                continue;
            }
            let at = d.and_time(start.time());
            if at < start {
                continue;
            }
            found += 1;
            if count.is_some_and(|c| found > c) || until.is_some_and(|u| at > u) || at > hi {
                return out;
            }
            if at >= lo {
                out.push(at);
                if out.len() >= limit {
                    return out;
                }
            }
        }
    }
    out
}

/// A meeting link from a known service, or an empty string.
fn join_link(texts: &[&str]) -> String {
    for t in texts {
        for part in t.split(|c: char| c.is_whitespace() || matches!(c, '"' | '<' | '>' | '(' | ')' | '[' | ']')) {
            let Some(at) = part.find("https://") else { continue };
            let link = part[at..].trim_end_matches(['.', ',', ';']);
            if joinable(link) {
                return link.to_string();
            }
        }
    }
    String::new()
}

pub fn joinable(link: &str) -> bool {
    let Ok(u) = url::Url::parse(link) else { return false };
    let (host, path) = (u.host_str().unwrap_or("").to_lowercase(), u.path());
    let is = |d: &str| host == d || host.ends_with(&format!(".{d}"));
    u.scheme() == "https" && path.len() > 1
        && (host == "meet.google.com"
            || is("zoom.us") && ["/j/", "/my/", "/w/", "/s/"].iter().any(|p| path.starts_with(p))
            || host == "teams.microsoft.com" && (path.starts_with("/l/meetup-join") || path.starts_with("/meet"))
            || host == "teams.live.com" && path.starts_with("/meet")
            || is("webex.com")
            || host == "whereby.com"
            || host == "meet.jit.si")
}

fn parse(raw: &str, lo: i64, hi: i64) -> Vec<Event> {
    let all = lines(raw);
    let mut zones = Zones::default();
    let mut tzid = String::new();
    let mut shift: Option<(Option<NaiveDateTime>, i64, Option<String>)> = None;
    let mut blocks: Vec<Vec<&Line>> = vec![];
    let (mut event, mut depth) = (None::<Vec<&Line>>, 0);
    for l in &all {
        match (l.name.as_str(), l.value.trim().to_uppercase().as_str()) {
            ("BEGIN", "VEVENT") => event = Some(vec![]),
            ("END", "VEVENT") => blocks.extend(event.take()),
            // Alarms inside an event have their own fields.
            ("BEGIN", _) if event.is_some() => depth += 1,
            ("END", _) if event.is_some() => depth -= 1,
            ("BEGIN", "STANDARD" | "DAYLIGHT") => shift = Some((None, 0, None)),
            ("END", "STANDARD" | "DAYLIGHT") => {
                if let Some((Some(from), to_offset, rule)) = shift.take() {
                    zones.0.entry(tzid.clone()).or_default().push(Shift { from, to_offset, rule });
                }
            }
            ("TZID", _) if event.is_none() => tzid = l.value.trim().to_string(),
            (name, _) => {
                if let Some(e) = event.as_mut().filter(|_| depth == 0) {
                    e.push(l);
                } else if let Some(s) = shift.as_mut() {
                    match name {
                        "DTSTART" => s.0 = stamp(&l.value),
                        "TZOFFSETTO" => s.1 = offset(l.value.trim()).unwrap_or(0),
                        "RRULE" => s.2 = Some(l.value.clone()),
                        _ => {}
                    }
                }
            }
        }
    }
    let ms = |l: &Line, wall: NaiveDateTime| zones.to_ms(wall, l.params.get("TZID").map(String::as_str), l.value.trim().ends_with('Z'));
    // Edited occurrences replace the one the rule would create.
    let mut replaced: HashSet<(String, i64)> = HashSet::new();
    for b in &blocks {
        if let (Some(r), Some(uid)) = (b.iter().find(|l| l.name == "RECURRENCE-ID"), b.iter().find(|l| l.name == "UID")) {
            if let Some(w) = stamp(&r.value) {
                replaced.insert((uid.value.clone(), ms(r, w)));
            }
        }
    }
    let mut out = vec![];
    for b in &blocks {
        let get = |n: &str| b.iter().find(|l| l.name == n).copied();
        let text = |n: &str| get(n).map(|l| unescape(&l.value).trim().to_string()).unwrap_or_default();
        let Some((start, wall)) = get("DTSTART").and_then(|l| Some((l, stamp(&l.value)?))) else { continue };
        if text("STATUS").eq_ignore_ascii_case("CANCELLED") {
            continue;
        }
        let all_day = start.value.trim().len() == 8;
        let length = get("DTEND").and_then(|l| Some(ms(l, stamp(&l.value)?) - ms(start, wall))).filter(|d| *d > 0).unwrap_or(if all_day { 86_400_000 } else { 0 });
        let mut name: String = text("SUMMARY").chars().take(120).collect();
        if name.is_empty() {
            name = "Meeting".into();
        }
        let place: String = text("LOCATION").lines().next().unwrap_or("").chars().take(120).collect();
        let join = join_link(&[&text("X-GOOGLE-CONFERENCE"), &text("X-MICROSOFT-SKYPETEAMSMEETINGURL"), &text("X-MICROSOFT-ONLINEMEETINGJOINLINK"), &text("LOCATION"), &text("URL"), &text("DESCRIPTION")]);
        let skipped: HashSet<i64> = b.iter().filter(|l| l.name == "EXDATE").flat_map(|l| l.value.split(',').filter_map(stamp).map(|w| ms(l, w)).collect::<Vec<_>>()).collect();
        let uid = text("UID");
        let edited = get("RECURRENCE-ID").is_some();
        let times: Vec<i64> = match get("RRULE").filter(|_| !edited) {
            Some(r) => {
                // UNTIL in UTC cannot be compared with wall-clock time, so the rule gets a day of slack
                // and the exact limit is checked afterwards.
                let mut until = i64::MAX;
                let rule = r.value.split(';').map(|p| match p.split_once('=') {
                    Some(("UNTIL", v)) if v.ends_with('Z') => stamp(v).map(|u| {
                        until = u.and_utc().timestamp_millis();
                        format!("UNTIL={}", (u + Duration::days(1)).format("%Y%m%dT%H%M%S"))
                    }).unwrap_or_default(),
                    _ => p.to_string(),
                }).collect::<Vec<_>>().join(";");
                let day = |ms: i64, d: i64| DateTime::<Utc>::from_timestamp_millis(ms).unwrap_or_default().naive_utc() + Duration::days(d);
                expand(wall, &rule, day(lo - length, -1), day(hi, 1), 400).into_iter().map(|w| ms(start, w)).filter(|t| *t <= until && !skipped.contains(t) && !replaced.contains(&(uid.clone(), *t))).collect()
            }
            None => vec![ms(start, wall)],
        };
        for at in times.into_iter().filter(|t| *t <= hi && t + length.max(1) > lo) {
            out.push(Event { name: name.clone(), at, end: at + length, all_day, place: place.clone(), join: join.clone() });
        }
    }
    out.sort_by(|a, b| (a.at, &a.name).cmp(&(b.at, &b.name)));
    out.dedup();
    out.truncate(200);
    out
}

/* Links */

fn links(core: &Core) -> Vec<String> {
    serde_json::from_str(&voice::get_key(core, KEY)).unwrap_or_default()
}

fn save_links(l: &[String]) {
    voice::set_key(KEY, &if l.is_empty() { String::new() } else { json!(l).to_string() });
}

fn clean_link(raw: &str) -> Result<String, String> {
    let raw = raw.trim();
    let https = raw.strip_prefix("webcal://").map(|r| format!("https://{r}")).unwrap_or_else(|| raw.to_string());
    let u = url::Url::parse(&https).map_err(|_| "Paste the full iCal link")?;
    if u.scheme() != "https" || u.host_str().is_none() {
        return Err("The link must start with https://".into());
    }
    Ok(u.to_string())
}

/// A stable name for a link that does not give the link away.
fn link_id(link: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(link.as_bytes()).iter().take(6).map(|b| format!("{b:02x}")).collect()
}

fn host(link: &str) -> String {
    url::Url::parse(link).ok().and_then(|u| u.host_str().map(String::from)).unwrap_or_default()
}

async fn fetch(link: &str) -> Result<Vec<Event>, String> {
    let client = reqwest::Client::builder().timeout(std::time::Duration::from_secs(25)).user_agent("HoverDock").https_only(true).build().map_err(|_| "Could not connect")?;
    // reqwest errors contain the address, and the address is a secret.
    let mut r = client.get(link).send().await.map_err(|_| "Could not reach the calendar")?;
    if !r.status().is_success() {
        return Err(format!("The calendar answered {}", r.status().as_u16()));
    }
    let mut body = vec![];
    while let Some(c) = r.chunk().await.map_err(|_| "Could not reach the calendar")? {
        body.extend_from_slice(&c);
        if body.len() > MAX_SIZE {
            return Err("This calendar is too large".into());
        }
    }
    let text = String::from_utf8_lossy(&body).into_owned();
    if !text.trim_start_matches('\u{feff}').trim_start().starts_with("BEGIN:VCALENDAR") {
        return Err("This link is not an iCal calendar".into());
    }
    let now = now_ms();
    tokio::task::spawn_blocking(move || parse(&text, now, now + DAYS_AHEAD * 86_400_000)).await.map_err(|e| e.to_string())
}

async fn refresh(core: &Arc<Core>) -> Value {
    let mut events = HashMap::new();
    let mut errors = HashMap::new();
    let mut previous = STATE.lock().as_ref().map(|s| s.events.clone()).unwrap_or_default();
    for l in links(core) {
        let id = link_id(&l);
        match fetch(&l).await {
            Ok(e) => {
                events.insert(id, e);
            }
            Err(e) => {
                events.insert(id.clone(), previous.remove(&id).unwrap_or_default());
                errors.insert(id, e);
            }
        }
    }
    *STATE.lock() = Some(State { events, errors, checked: now_ms() });
    let v = view(core);
    core.broadcast("calendar", v.clone());
    v
}

fn event_json(e: &Event) -> Value {
    json!({ "name": e.name, "at": e.at, "end": e.end, "allDay": e.all_day, "place": e.place, "join": e.join })
}

fn view(core: &Core) -> Value {
    let s = STATE.lock();
    let now = now_ms();
    let (events, checked) = s.as_ref().map(|s| (s.all().into_iter().filter(|e| e.end.max(e.at) > now).map(event_json).collect::<Vec<_>>(), s.checked)).unwrap_or_default();
    let error = |l: &str| s.as_ref().and_then(|s| s.errors.get(&link_id(l)).cloned());
    json!({ "links": links(core).iter().map(|l| json!({ "id": link_id(l), "host": host(l), "error": error(l) })).collect::<Vec<_>>(), "events": events, "checkedAt": checked })
}

/// The next timed event, for the status views.
pub fn next() -> Option<Value> {
    let now = now_ms();
    STATE.lock().as_ref()?.all().into_iter().find(|e| !e.all_day && e.at > now).map(event_json)
}

pub fn start(core: &Arc<Core>) {
    let core = core.clone();
    tauri::async_runtime::spawn(async move {
        let mut told: HashSet<(i64, String)> = HashSet::new();
        tokio::time::sleep(std::time::Duration::from_secs(4)).await;
        while crate::sys::running() {
            let checked = STATE.lock().as_ref().map(|s| s.checked).unwrap_or(0);
            if now_ms() - checked > REFRESH_MS {
                if links(&core).is_empty() {
                    *STATE.lock() = Some(State { checked: now_ms(), ..Default::default() });
                } else {
                    refresh(&core).await;
                }
            }
            let now = now_ms();
            let due: Vec<Event> = STATE.lock().as_ref().map(|s| s.all().into_iter().filter(|e| !e.all_day && (0..=300_000).contains(&(e.at - now))).cloned().collect()).unwrap_or_default();
            for e in due {
                if told.insert((e.at, e.name.clone())) {
                    remind(&core, &e);
                }
            }
            told.retain(|(at, _)| *at >= now);
            tokio::time::sleep(std::time::Duration::from_secs(15)).await;
        }
    });
}

fn remind(core: &Core, e: &Event) {
    let time = Local.timestamp_millis_opt(e.at).single().map(|d| d.format("%H:%M").to_string()).unwrap_or_default();
    let mut n = json!({ "title": e.name, "text": if e.place.is_empty() || e.place.contains("://") { time } else { format!("{time} · {}", e.place) }, "kind": "upcoming", "raw": true, "sound": "chime" });
    if !e.join.is_empty() {
        n["actions"] = json!([{ "type": "join", "label": "Join", "url": e.join }]);
        n["sticky"] = json!(true);
    }
    core.notify(n);
}

pub fn stop(_core: &Core) {}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], label: &str) -> Option<Result<Value, String>> {
    match ch {
        "calendar:get" => Some(Ok(view(core))),
        "calendar:refresh" => Some(Ok(refresh(core).await)),
        "calendar:join" => {
            let u = arg_s(args, 0);
            Some(Ok(json!(joinable(&u) && open::that_detached(u).is_ok())))
        }
        "calendar:add" if label == "menu" => {
            let link = match clean_link(&arg_s(args, 0)) {
                Ok(l) => l,
                Err(e) => return Some(Err(e)),
            };
            let mut l = links(core);
            if l.len() >= MAX_LINKS {
                return Some(Err("Remove a calendar first".into()));
            }
            // A wrong link is not worth saving.
            if let Err(e) = fetch(&link).await {
                return Some(Err(e));
            }
            if !l.contains(&link) {
                l.push(link);
                save_links(&l);
            }
            Some(Ok(refresh(core).await))
        }
        "calendar:remove" if label == "menu" => {
            let id = arg_s(args, 0);
            let mut l = links(core);
            l.retain(|x| link_id(x) != id);
            save_links(&l);
            *STATE.lock() = None;
            Some(Ok(refresh(core).await))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(s: &str) -> NaiveDateTime {
        stamp(s).unwrap()
    }

    fn days(start: &str, rule: &str, lo: &str, hi: &str) -> Vec<String> {
        expand(at(start), rule, at(lo), at(hi), 100).iter().map(|d| d.format("%m%d").to_string()).collect()
    }

    #[test]
    fn expands_common_rules() {
        assert_eq!(days("20260105T090000", "FREQ=WEEKLY;BYDAY=MO,WE;COUNT=3", "20260101", "20260301"), ["0105", "0107", "0112"]);
        assert_eq!(days("20260106T090000", "FREQ=WEEKLY;INTERVAL=2", "20260110", "20260210"), ["0120", "0203"]);
        assert_eq!(days("20260113T090000", "FREQ=MONTHLY;BYDAY=2TU", "20260101", "20260401"), ["0113", "0210", "0310"]);
        assert_eq!(days("20260130T090000", "FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1", "20260101", "20260401"), ["0130", "0227", "0331"]);
        assert_eq!(days("20260131T090000", "FREQ=MONTHLY", "20260101", "20260601"), ["0131", "0331", "0531"]);
        assert_eq!(days("20200229T090000", "FREQ=YEARLY", "20230101", "20290101"), ["0229", "0229"]);
        assert_eq!(days("20260101T090000", "FREQ=DAILY;UNTIL=20260103", "20260101", "20260201"), ["0101", "0102", "0103"]);
        assert_eq!(days("20260101T090000", "FREQ=HOURLY", "20260101", "20260201"), ["0101"]);
    }

    const ICS: &str = "BEGIN:VCALENDAR\r\nBEGIN:VTIMEZONE\r\nTZID:W. Europe Standard Time\r\nBEGIN:STANDARD\r\nDTSTART:16010101T030000\r\nTZOFFSETFROM:+0200\r\nTZOFFSETTO:+0100\r\nRRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=-1SU;BYMONTH=10\r\nEND:STANDARD\r\nBEGIN:DAYLIGHT\r\nDTSTART:16010101T020000\r\nTZOFFSETFROM:+0100\r\nTZOFFSETTO:+0200\r\nRRULE:FREQ=YEARLY;INTERVAL=1;BYDAY=-1SU;BYMONTH=3\r\nEND:DAYLIGHT\r\nEND:VTIMEZONE\r\n\
BEGIN:VEVENT\r\nUID:a\r\nSUMMARY:Stand\\, up\r\nDTSTART;TZID=\"W. Europe Standard Time\":20260323T100000\r\nDTEND;TZID=\"W. Europe Standard Time\":20260323T103000\r\nRRULE:FREQ=WEEKLY;UNTIL=20260413T080000Z\r\nEXDATE;TZID=\"W. Europe Standard Time\":20260406T100000\r\nDESCRIPTION:Join here: https://acme.zoom.us/j/12\r\n 345?pwd=x\\nThanks\r\nBEGIN:VALARM\r\nDESCRIPTION:Reminder\r\nEND:VALARM\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:a\r\nRECURRENCE-ID;TZID=\"W. Europe Standard Time\":20260330T100000\r\nSUMMARY:Moved\r\nDTSTART:20260330T120000Z\r\nDTEND:20260330T123000Z\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:b\r\nSUMMARY:Off\r\nDTSTART;VALUE=DATE:20260401\r\nEND:VEVENT\r\n\
BEGIN:VEVENT\r\nUID:c\r\nSUMMARY:No\r\nSTATUS:CANCELLED\r\nDTSTART:20260401T100000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    #[test]
    fn reads_zones_changes_and_links() {
        let t = |s: &str| at(s).and_utc().timestamp_millis();
        let e = parse(ICS, t("20260320"), t("20260501"));
        let got: Vec<(String, i64)> = e.iter().filter(|e| !e.all_day).map(|e| (e.name.clone(), e.at)).collect();
        // 10:00 is 09:00 UTC before the clocks change on 29 March, and 08:00 UTC after.
        assert_eq!(got, [("Stand, up".into(), t("20260323T090000")), ("Moved".into(), t("20260330T120000")), ("Stand, up".into(), t("20260413T080000"))]);
        assert_eq!(e[0].join, "https://acme.zoom.us/j/12345?pwd=x");
        assert_eq!(e[0].end - e[0].at, 1_800_000);
        assert!(e.iter().any(|e| e.all_day && e.name == "Off"));
    }

    #[test]
    fn joins_known_services_only() {
        assert!(joinable("https://meet.google.com/abc-defg-hij"));
        assert!(joinable("https://teams.microsoft.com/l/meetup-join/19%3a"));
        assert!(!joinable("https://zoom.us.evil.example/j/1"));
        assert!(!joinable("http://meet.google.com/abc"));
        assert!(!joinable("file:///c:/x.exe"));
        assert!(clean_link("webcal://p1.icloud.com/x").unwrap().starts_with("https://"));
        assert!(clean_link("http://a.b/c").is_err());
    }
}
