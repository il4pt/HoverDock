use crate::config::clean_theme;
use crate::core::Core;
use crate::store::{arg, now_ms};
use base64::Engine;
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Arc;
use tauri_plugin_dialog::DialogExt;

const EXTS: [&str; 6] = ["png", "jpg", "jpeg", "webp", "gif", "bmp"];

fn mime(ext: &str) -> &'static str {
    match ext.trim_start_matches('.') {
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        _ => "image/png",
    }
}

fn data_url(file: &Path, ext: &str) -> Option<String> {
    let b = std::fs::read(file).ok()?;
    Some(format!("data:{};base64,{}", mime(ext), base64::engine::general_purpose::STANDARD.encode(b)))
}

fn pick_image(core: &Core, title: &str) -> Option<Result<(std::path::PathBuf, String), String>> {
    let f = core.app.dialog().file().set_title(title).add_filter("Images", &EXTS).blocking_pick_file()?;
    let p = f.into_path().ok()?;
    let ext = format!(".{}", p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default());
    if !EXTS.contains(&ext.trim_start_matches('.')) {
        return Some(Err("Unsupported image type".into()));
    }
    if std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0) > 25 * 1024 * 1024 {
        return Some(Err("The image must be smaller than 25 MB".into()));
    }
    Some(Ok((p, ext)))
}

fn set_theme(core: &Core, t: Value) {
    core.config.lock()["settings"]["theme"] = t;
}

fn theme(core: &Core) -> Value {
    core.setting("theme")
}

fn config(core: &Core) -> Value {
    core.config.lock().clone()
}

pub fn desktop_image() -> Option<String> {
    let file = crate::sys::current_wallpaper();
    if file.is_empty() || !Path::new(&file).exists() {
        return None;
    }
    let img = image::ImageReader::open(&file).ok()?.with_guessed_format().ok()?.decode().ok()?;
    let img = if img.width() > 1280 { img.resize(1280, 1280 * img.height() / img.width().max(1), image::imageops::FilterType::Triangle) } else { img };
    let mut out = Vec::new();
    img.to_rgb8().write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Jpeg).ok()?;
    Some(format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(out)))
}

pub fn start(_core: &Arc<Core>) {}

pub fn stop(_core: &Core) {}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], _label: &str) -> Option<Result<Value, String>> {
    let img = core.data.join("theme-bg");
    let isl = core.data.join("island-bg");
    let out = match ch {
        "theme:image" => {
            let t = theme(core);
            if t["image"].as_bool() == Some(true) { data_url(&img, t["imageExt"].as_str().unwrap_or(".png")).map(Value::String).unwrap_or(Value::Null) } else { Value::Null }
        }
        "theme:desktop" => tokio::task::spawn_blocking(desktop_image).await.ok().flatten().map(Value::String).unwrap_or(Value::Null),
        "island:image" => {
            let i = core.setting("island");
            if i["image"].as_bool() == Some(true) { data_url(&isl, i["imageExt"].as_str().unwrap_or(".png")).map(Value::String).unwrap_or(Value::Null) } else { Value::Null }
        }
        "island:pickImage" => match pick_image(core, "Choose an island background") {
            None => Value::Null,
            Some(Err(e)) => json!({ "error": e }),
            Some(Ok((p, ext))) => {
                let _ = std::fs::copy(&p, &isl);
                {
                    let mut c = core.config.lock();
                    let i = &mut c["settings"]["island"];
                    i["image"] = json!(true);
                    i["imageExt"] = json!(ext);
                    i["imageVer"] = json!(now_ms());
                    i["style"] = json!("image");
                }
                core.save_config();
                config(core)
            }
        },
        "island:removeImage" => {
            let _ = std::fs::remove_file(&isl);
            {
                let mut c = core.config.lock();
                let i = &mut c["settings"]["island"];
                i["image"] = json!(false);
                i["imageVer"] = json!(now_ms());
                if i["style"].as_str() == Some("image") {
                    i["style"] = json!("solid");
                }
            }
            core.save_config();
            config(core)
        }
        "theme:set" => {
            let cur = theme(core);
            let mut t = cur.clone();
            crate::store::merge(&mut t, &arg(args, 0));
            for k in ["image", "imageExt", "imageVer"] {
                t[k] = cur[k].clone();
            }
            set_theme(core, clean_theme(&t));
            core.save_config();
            config(core)
        }
        "theme:pickImage" => match pick_image(core, "Choose a background image") {
            None => Value::Null,
            Some(Err(e)) => json!({ "error": e }),
            Some(Ok((p, ext))) => {
                let _ = std::fs::copy(&p, &img);
                let mut t = theme(core);
                t["image"] = json!(true);
                t["imageExt"] = json!(ext);
                t["imageVer"] = json!(now_ms());
                set_theme(core, t);
                core.save_config();
                config(core)
            }
        },
        "theme:removeImage" => {
            let _ = std::fs::remove_file(&img);
            let mut t = theme(core);
            t["image"] = json!(false);
            t["imageVer"] = json!(now_ms());
            set_theme(core, t);
            core.save_config();
            config(core)
        }
        "theme:import" => {
            let Some(f) = core.app.dialog().file().set_title("Import a theme").add_filter("HoverDock theme", &["hdtheme", "patitheme", "json"]).blocking_pick_file() else { return Some(Ok(Value::Null)) };
            let Ok(p) = f.into_path() else { return Some(Ok(Value::Null)) };
            if std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0) > 40 * 1024 * 1024 {
                return Some(Ok(json!({ "error": "Theme file is too large" })));
            }
            let Some(data) = crate::store::read_json(&p) else { return Some(Ok(json!({ "error": "That file is not a valid theme" }))) };
            let mut d = data.clone();
            d["image"] = json!(false);
            let mut t = clean_theme(&d);
            if data["id"].is_null() {
                t["id"] = json!("custom");
            }
            let embedded = data["imageData"].as_str().and_then(|s| s.strip_prefix("data:image/")).and_then(|r| r.split_once(";base64,")).and_then(|(kind, b)| base64::engine::general_purpose::STANDARD.decode(b).ok().map(|bytes| (kind.to_string(), bytes)));
            match embedded {
                Some((kind, bytes)) if ["png", "jpeg", "webp", "gif", "bmp"].contains(&kind.as_str()) => {
                    let _ = std::fs::write(&img, bytes);
                    t["image"] = json!(true);
                    t["imageExt"] = json!(if kind == "jpeg" { ".jpg".to_string() } else { format!(".{kind}") });
                    t["imageVer"] = json!(now_ms());
                }
                _ => {
                    let _ = std::fs::remove_file(&img);
                }
            }
            set_theme(core, t);
            core.save_config();
            config(core)
        }
        "theme:export" => {
            let t = theme(core);
            let name: String = t["name"].as_str().unwrap_or("theme").chars().filter(|c| !"\\/:*?\"<>|".contains(*c)).collect();
            let Some(f) = core.app.dialog().file().set_title("Export theme").set_file_name(format!("{name}.hdtheme")).add_filter("HoverDock theme", &["hdtheme", "json"]).blocking_save_file() else { return Some(Ok(Value::Null)) };
            let Ok(p) = f.into_path() else { return Some(Ok(Value::Null)) };
            let mut o = t.clone();
            if let Some(m) = o.as_object_mut() {
                m.remove("image");
                m.remove("imageVer");
                m.remove("imageExt");
                m.insert("hoverdock".into(), json!(1));
            }
            if t["image"].as_bool() == Some(true) {
                if let Some(u) = data_url(&img, t["imageExt"].as_str().unwrap_or(".png")) {
                    o["imageData"] = json!(u);
                }
            }
            let _ = crate::store::write_json(&p, &o);
            json!({ "ok": true, "path": p.to_string_lossy() })
        }
        _ => return None,
    };
    Some(Ok(out))
}
