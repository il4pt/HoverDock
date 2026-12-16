use crate::core::Core;
use crate::store::{arg_s, now_ms};
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::sync::Arc;

static DATA: Mutex<Value> = Mutex::new(Value::Null);

fn code(c: i64) -> (&'static str, &'static str) {
    match c {
        0 => ("Clear sky", "sun"),
        1 => ("Mostly clear", "sun"),
        2 => ("Partly cloudy", "cloud-sun"),
        3 => ("Overcast", "cloud"),
        45 => ("Fog", "fog"),
        48 => ("Freezing fog", "fog"),
        51 => ("Light drizzle", "drizzle"),
        53 => ("Drizzle", "drizzle"),
        55 => ("Heavy drizzle", "drizzle"),
        56 | 57 => ("Freezing drizzle", "drizzle"),
        61 => ("Light rain", "rain"),
        63 => ("Rain", "rain"),
        65 => ("Heavy rain", "rain"),
        66 | 67 => ("Freezing rain", "rain"),
        71 => ("Light snow", "snow"),
        73 => ("Snow", "snow"),
        75 => ("Heavy snow", "snow"),
        77 => ("Snow grains", "snow"),
        80 | 81 => ("Rain showers", "rain"),
        82 => ("Violent showers", "rain"),
        85 | 86 => ("Snow showers", "snow"),
        95 => ("Thunderstorm", "storm"),
        96 | 99 => ("Thunderstorm, hail", "storm"),
        _ => ("-", "cloud"),
    }
}

pub async fn get_json(url: &str) -> Result<Value, String> {
    let r = reqwest::Client::builder().user_agent("HoverDock").timeout(std::time::Duration::from_secs(15)).build().map_err(|e| e.to_string())?.get(url).send().await.map_err(|e| e.to_string())?;
    if !r.status().is_success() {
        return Err(format!("HTTP {}", r.status().as_u16()));
    }
    r.json().await.map_err(|e| e.to_string())
}

pub async fn refresh_now(core: &Arc<Core>) -> Value {
    let w = core.setting("weather");
    if w["enabled"].as_bool() != Some(true) || w["lat"].is_null() || w["lon"].is_null() {
        *DATA.lock() = Value::Null;
        core.broadcast("weather", Value::Null);
        return Value::Null;
    }
    let f = w["unit"].as_str() == Some("f");
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,apparent_temperature,relative_humidity_2m,weather_code,is_day,wind_speed_10m&daily=weather_code,temperature_2m_max,temperature_2m_min&forecast_days=5&timezone=auto&temperature_unit={}",
        w["lat"], w["lon"], if f { "fahrenheit" } else { "celsius" }
    );
    match get_json(&url).await {
        Ok(j) => {
            let c = &j["current"];
            let d = &j["daily"];
            let daily: Vec<Value> = d["time"].as_array().map(|t| t.iter().enumerate().map(|(i, t)| json!({
                "date": t, "max": d["temperature_2m_max"][i].as_f64().unwrap_or(0.0).round(), "min": d["temperature_2m_min"][i].as_f64().unwrap_or(0.0).round(),
                "icon": code(d["weather_code"][i].as_i64().unwrap_or(-1)).1
            })).collect()).unwrap_or_default();
            let wc = code(c["weather_code"].as_i64().unwrap_or(-1));
            let v = json!({
                "place": w["name"], "unit": if f { "°F" } else { "°C" }, "temp": c["temperature_2m"].as_f64().unwrap_or(0.0).round(), "feels": c["apparent_temperature"].as_f64().unwrap_or(0.0).round(),
                "humidity": c["relative_humidity_2m"], "wind": c["wind_speed_10m"].as_f64().unwrap_or(0.0).round(), "day": c["is_day"].as_i64() == Some(1),
                "text": wc.0, "icon": wc.1, "daily": daily, "at": now_ms()
            });
            *DATA.lock() = v.clone();
            core.broadcast("weather", v.clone());
            v
        }
        Err(e) => {
            if DATA.lock().is_null() {
                core.broadcast("weather", json!({ "error": format!("Weather unavailable ({e})") }));
            }
            DATA.lock().clone()
        }
    }
}

pub fn refresh(core: &Arc<Core>) {
    let c = core.clone();
    tauri::async_runtime::spawn(async move {
        refresh_now(&c).await;
    });
}

pub fn start(core: &Arc<Core>) {
    let c = core.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        loop {
            refresh_now(&c).await;
            tokio::time::sleep(std::time::Duration::from_secs(20 * 60)).await;
        }
    });
}

pub fn stop(_core: &Core) {}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    let out = match ch {
        "weather:get" => DATA.lock().clone(),
        "weather:refresh" => refresh_now(core).await,
        "weather:search" => {
            let q = arg_s(args, 0).trim().to_string();
            if q.chars().count() < 2 {
                return Some(Ok(json!([])));
            }
            let enc: String = url::form_urlencoded::byte_serialize(q.as_bytes()).collect();
            match get_json(&format!("https://geocoding-api.open-meteo.com/v1/search?name={enc}&count=6&language=en&format=json")).await {
                Ok(j) => Value::Array(j["results"].as_array().map(|l| l.iter().map(|r| {
                    let detail: Vec<&str> = [r["admin1"].as_str(), r["country"].as_str()].into_iter().flatten().collect();
                    json!({ "name": r["name"], "detail": detail.join(", "), "lat": r["latitude"], "lon": r["longitude"] })
                }).collect()).unwrap_or_default()),
                Err(_) => json!([]),
            }
        }
        _ => return None,
    };
    Some(Ok(out))
}
