#![recursion_limit = "256"]
mod plus;
mod ai;
#[cfg(windows)] mod native;
#[cfg(windows)] mod desktop;
mod config;
mod core;
mod features;
mod platform;
mod store;
mod sys;
mod tray;
mod wins;
mod wheel;

use crate::core::Core;
use serde_json::{json, Value};
use std::sync::{Arc,atomic::Ordering};
use tauri::Manager;

// Control + Option on a Mac: Command + Option + Space and V already belong to Finder.
const SHORTCUTS: [&str; 4] = ["Control+Alt+Space", "Control+Alt+K", "Control+Alt+V", "Control+Alt+Q"];
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

#[tauri::command]
async fn hd(app: tauri::AppHandle, window: tauri::WebviewWindow, ch: String, args: Vec<Value>) -> Result<Value, String> {
    let core = app.state::<Arc<Core>>().inner().clone();
    crate::core::dispatch(&core, &ch, &args, window.label()).await
}

// The macro embeds Info.plist as a linker symbol on macOS, so it may expand only once.
fn context() -> tauri::Context<tauri::Wry> {
    tauri::generate_context!()
}

pub fn run() {
    platform::extend_path();
    let argv: Vec<String> = std::env::args().collect();
    if argv.iter().any(|a| a == "--hd-uninstall") {
        features::claude::uninstall_hooks();
        platform::apply_autostart(false);
        return;
    }
    let event = Core::args_event(&argv);
    let start_hidden = argv.iter().any(|a| a == "--hidden");
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(move |app, args, _cwd| {
            let core = app.state::<Arc<Core>>().inner().clone();
            match Core::args_event(&args) {
                Some(ev) => core.handle_event(&ev),
                None => core.show_menu(None),
            }
        }));
    if event.is_some() {
        let _ = builder.build(context()).map(|a| a.cleanup_before_exit());
        return;
    }
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().with_handler(|app, sc, ev| {
            if ev.state() != ShortcutState::Pressed {
                if sc.key==tauri_plugin_global_shortcut::Code::KeyQ { plus::RELEASE.store(true,Ordering::Relaxed); use tauri::Emitter; let _=app.emit_to("wheel","wheel:release",()); }
                return;
            }
            let core = app.state::<Arc<Core>>().inner().clone();
            features::shortcut(&core, sc);
        }).build())
        .on_window_event(|w, e| {
            // The red button and Command + W hide the window, so drafts survive.
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                if cfg!(target_os = "macos") && w.label() != "whatsnew" {
                    api.prevent_close();
                    if w.label() == "menu" {
                        let _ = w.hide();
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![hd])
        .setup(move |app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let core = Core::new(app.handle().clone());
            app.manage(core.clone());
            features::migrate(&core);
            platform::apply_autostart(core.setting_b("autoStart"));
            sys::start(&core);
            features::start_all(&core);
            plus::start(&core);
            #[cfg(windows)] native::start(&core);
            if !plus::LEAN.load(Ordering::Relaxed){wins::create_all(&core);}
            #[cfg(target_os = "macos")]
            sys::mac::track_pointer(core.clone());
            tray::create(&core);
            core.apply_keep_awake();
            let gs = app.global_shortcut();
            for k in SHORTCUTS {
                let _ = gs.register(k);
            }
            features::voice::register_hotkeys(&core);
            if !start_hidden {
                core.show_menu(None);
            }
            let c = core.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(1500));
                wins::refresh_island(&c);
                features::whatsnew::check_on_start(&c);
            });
            let _ = json!(null);
            Ok(())
        })
        .build(context())
        .expect("HoverDock failed to start")
        .run(|app, e| {
            #[cfg(target_os = "macos")]
            match &e {
                // Opening HoverDock again from Finder or the Dock.
                tauri::RunEvent::Reopen { .. } => app.state::<Arc<Core>>().show_menu(None),
                // Command + Q skips Core::quit.
                tauri::RunEvent::Exit => {
                    let core = app.state::<Arc<Core>>().inner().clone();
                    if !core.quitting.swap(true, Ordering::SeqCst) {
                        features::stop_all(&core);
                    }
                }
                _ => {}
            }
            if let tauri::RunEvent::ExitRequested { api, code, .. } = e {
                let core = app.state::<Arc<Core>>().inner().clone();
                if code.is_none() && !core.quitting.load(std::sync::atomic::Ordering::SeqCst) {
                    api.prevent_exit();
                }
            }
        });
}
