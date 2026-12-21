//! Copy text from any part of the screen. Recognition runs on this computer with Windows OCR.
use crate::core::Core;
use parking_lot::Mutex;
use serde_json::{json, Value};
use std::sync::Arc;
#[cfg(windows)]
use tauri::Manager;

/// The last recognised text, kept for the Translate button.
static LAST: Mutex<String> = Mutex::new(String::new());

fn short(text: &str) -> String {
    let one = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if one.chars().count() > 220 { one.chars().take(220).collect::<String>() + "…" } else { one }
}

fn copy(text: &str) -> bool {
    arboard::Clipboard::new().and_then(|mut c| c.set_text(text.to_string())).is_ok()
}

#[cfg(windows)]
mod win {
    use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::DataWriter;
    use windows::Win32::Graphics::Gdi::*;

    /// Reads screen pixels as BGRA. Coordinates are physical pixels.
    pub fn grab(x: i32, y: i32, w: i32, h: i32) -> Option<Vec<u8>> {
        unsafe {
            let screen = GetDC(None);
            let mem = CreateCompatibleDC(Some(screen));
            let bmp = CreateCompatibleBitmap(screen, w, h);
            let old = SelectObject(mem, bmp.into());
            let ok = BitBlt(mem, 0, 0, w, h, Some(screen), x, y, SRCCOPY).is_ok();
            SelectObject(mem, old);
            let mut info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
            let mut px = vec![0u8; w as usize * h as usize * 4];
            let lines = GetDIBits(mem, bmp, 0, h as u32, Some(px.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(mem);
            ReleaseDC(None, screen);
            (ok && lines == h).then_some(px)
        }
    }

    pub fn read(px: Vec<u8>, w: u32, h: u32) -> Result<String, String> {
        // Screen text is small. The engine reads it better at twice the size.
        let max = OcrEngine::MaxImageDimension().unwrap_or(2600);
        let scale = if w.max(h) * 2 <= max.min(4000) { 2 } else { 1 };
        let img = image::RgbaImage::from_raw(w, h, px).ok_or("Could not read the screen")?;
        let img = if scale == 2 { image::imageops::resize(&img, w * 2, h * 2, image::imageops::FilterType::CatmullRom) } else { img };
        if img.width() > max || img.height() > max {
            return Err("Select a smaller area".into());
        }
        let mut raw = img.as_raw().clone();
        raw.chunks_exact_mut(4).for_each(|p| p[3] = 255);
        let run = || -> windows::core::Result<String> {
            let data = DataWriter::new()?;
            data.WriteBytes(&raw)?;
            let bmp = SoftwareBitmap::CreateCopyFromBuffer(&data.DetachBuffer()?, BitmapPixelFormat::Bgra8, img.width() as i32, img.height() as i32)?;
            let engine = OcrEngine::TryCreateFromUserProfileLanguages()?;
            let lines = engine.RecognizeAsync(&bmp)?.join()?.Lines()?;
            Ok(lines.into_iter().filter_map(|l| l.Text().ok()).map(|t| t.to_string()).collect::<Vec<_>>().join("\r\n"))
        };
        run().map_err(|_| "Windows text recognition is not available. Add a language with OCR in Windows settings.".to_string())
    }
}

/// Covers the screen under the cursor with the selection window.
#[cfg(windows)]
pub fn pick(core: &Arc<Core>) {
    let c = core.clone();
    let _ = core.app.run_on_main_thread(move || {
        if let Some(w) = c.app.get_webview_window("ocr") {
            let _ = w.close();
            return;
        }
        let Some(m) = c.app.cursor_position().ok().and_then(|p| c.app.monitor_from_point(p.x, p.y).ok().flatten()).or_else(|| c.app.primary_monitor().ok().flatten()) else { return };
        let r = crate::wins::Rect { x: 0.0, y: 0.0, w: 200.0, h: 200.0 };
        if let Ok(w) = crate::wins::overlay(&c.app, "ocr", "ocr.html", r, true) {
            let _ = w.set_position(*m.position());
            let _ = w.set_size(*m.size());
            // The page shows itself with ocr:ready once the shade is drawn.
        }
    });
}

#[cfg(windows)]
fn finish(core: &Arc<Core>, w: &tauri::WebviewWindow, r: &Value) -> Result<String, String> {
    let scale = w.scale_factor().unwrap_or(1.0);
    let pos = w.outer_position().map_err(|e| e.to_string())?;
    let n = |k: &str| (r[k].as_f64().unwrap_or(0.0) * scale).round() as i32;
    let (x, y, width, height) = (pos.x + n("x"), pos.y + n("y"), n("w"), n("h"));
    let _ = w.close();
    if width < 8 || height < 8 {
        return Err(String::new());
    }
    // Let the desktop repaint without the shade.
    std::thread::sleep(std::time::Duration::from_millis(160));
    let px = win::grab(x, y, width, height).ok_or("Could not read the screen")?;
    let text = win::read(px, width as u32, height as u32)?;
    if text.trim().is_empty() {
        return Err("No text found in that area".into());
    }
    if !copy(&text) {
        return Err("Could not copy the text".into());
    }
    *LAST.lock() = text.clone();
    let _ = core;
    Ok(text)
}

pub async fn translate(core: &Arc<Core>) -> bool {
    let text = LAST.lock().clone();
    if text.trim().is_empty() {
        return false;
    }
    core.notify(json!({ "title": "Translate", "text": "Translating…", "kind": "busy", "quiet": true }));
    match crate::ai::translate(core, &text).await {
        Ok(t) => {
            copy(&t);
            core.notify(json!({ "title": "Translation copied", "text": short(&t), "kind": "done", "raw": true, "quiet": true, "sticky": true }));
            true
        }
        Err(e) => {
            core.notify(json!({ "title": "Translate", "text": e, "kind": "error", "actions": [{ "type": "open-page", "label": "Voice settings", "page": "voice" }] }));
            false
        }
    }
}

pub fn start(_core: &Arc<Core>) {}

pub fn stop(_core: &Core) {}

pub async fn handle(core: &Arc<Core>, ch: &str, args: &[Value], label: &str) -> Option<Result<Value, String>> {
    match ch {
        #[cfg(windows)]
        "ocr:start" if matches!(label, "menu" | "island" | "wheel") => {
            pick(core);
            Some(Ok(Value::Null))
        }
        #[cfg(windows)]
        "ocr:ready" if label == "ocr" => {
            if let Some(w) = core.app.get_webview_window("ocr") {
                let _ = w.show();
                let _ = w.set_focus();
            }
            Some(Ok(Value::Null))
        }
        #[cfg(windows)]
        "ocr:done" if label == "ocr" => {
            let w = core.app.get_webview_window("ocr")?;
            let r = crate::store::arg(args, 0);
            if r.is_null() {
                let _ = w.close();
                return Some(Ok(Value::Null));
            }
            let c = core.clone();
            tauri::async_runtime::spawn_blocking(move || match finish(&c, &w, &r) {
                Ok(t) => c.notify(json!({ "title": "Text copied", "text": short(&t), "kind": "done", "raw": true, "quiet": true, "actions": [{ "type": "ocr-translate", "label": "Translate" }] })),
                Err(e) if e.is_empty() => {}
                Err(e) => c.notify(json!({ "title": "Copy text", "text": e, "kind": "error", "quiet": true })),
            });
            Some(Ok(Value::Null))
        }
        _ => {
            let _ = (core, args, label);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortens_long_text() {
        assert_eq!(short(" a\n b "), "a b");
        assert_eq!(short(&"ç".repeat(400)).chars().count(), 221);
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "needs a Windows OCR language"]
    fn reads_an_image() {
        let img = image::open(std::env::var("HD_OCR_IMAGE").unwrap()).unwrap().to_rgba8();
        let (w, h) = img.dimensions();
        println!("{}", win::read(img.into_raw(), w, h).unwrap());
    }
}
