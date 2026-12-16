use crate::core::Core;
use serde_json::json;
use std::sync::Arc;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

fn build(core: &Core) -> tauri::Result<Menu<tauri::Wry>> {
    let app = &core.app;
    let open_key = if cfg!(target_os = "macos") { "Cmd+Alt+Space" } else { "Ctrl+Alt+Space" };
    let pal_key = if cfg!(target_os = "macos") { "Cmd+Alt+K" } else { "Ctrl+Alt+K" };
    Menu::with_items(app, &[
        &MenuItem::with_id(app, "open", "Open HoverDock 4.0", true, None::<&str>)?,
        &MenuItem::with_id(app, "wheel", "Quick wheel", true, None::<&str>)?,
        &MenuItem::with_id(app, "island", format!("Open Island\t{open_key}"), true, None::<&str>)?,
        &MenuItem::with_id(app, "palette", format!("Command Palette\t{pal_key}"), true, None::<&str>)?,
        &PredefinedMenuItem::separator(app)?,
        &CheckMenuItem::with_id(app, "awake", "Keep Awake", true, core.setting_b("keepAwake"), None::<&str>)?,
        &CheckMenuItem::with_id(app, "sounds", "Sounds", true, core.setting_b("sounds"), None::<&str>)?,
        &PredefinedMenuItem::separator(app)?,
        &MenuItem::with_id(app, "quit", "Quit HoverDock 4.0", true, None::<&str>)?,
    ])
}

pub fn create(core: &Arc<Core>) {
    let Ok(menu) = build(core) else { return };
    let icon = tauri::image::Image::from_bytes(include_bytes!("../../src/assets/tray.png")).ok();
    let mut b = TrayIconBuilder::with_id("main").tooltip("HoverDock 4.0").menu(&menu).show_menu_on_left_click(false);
    if let Some(i) = icon {
        b = b.icon(i);
    }
    let c = core.clone();
    let c2 = core.clone();
    let _ = b
        .on_menu_event(move |_app, e| match e.id.as_ref() {
            "open" => c.show_menu(None),
            "wheel" => crate::wheel::toggle(&c),
            "island" => c.toggle_island(json!(true)),
            "palette" => c.toggle_island(json!({ "palette": true })),
            "awake" => {
                let on = !c.setting_b("keepAwake");
                c.update_settings(json!({ "keepAwake": on }));
                c.apply_keep_awake();
            }
            "sounds" => {
                let on = !c.setting_b("sounds");
                c.update_settings(json!({ "sounds": on }));
                update(&c);
            }
            "quit" => c.quit(),
            _ => {}
        })
        .on_tray_icon_event(move |_t, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                if c2.setting_b("trayWheel") { crate::wheel::toggle(&c2); } else { c2.show_menu(None); }
            }
        })
        .build(&core.app);
}

pub fn update(core: &Core) {
    if let Some(t) = core.app.tray_by_id("main") {
        if let Ok(m) = build(core) {
            let _ = t.set_menu(Some(m));
        }
    }
}
