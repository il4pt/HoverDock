use crate::core::Core;
use serde_json::json;
use std::sync::Arc;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

/// Menu labels in the order of platform::LANGUAGES.
const LABELS: [[&str; 6]; 7] = [
    ["Open HoverDock", "HoverDock'u aç", "HoverDock öffnen", "Abrir HoverDock", "Ouvrir HoverDock", "Открыть HoverDock"],
    ["Quick wheel", "Hızlı çark", "Schnellrad", "Rueda rápida", "Roue rapide", "Быстрое колесо"],
    ["Open island", "Adayı aç", "Insel öffnen", "Abrir la isla", "Ouvrir l'île", "Открыть остров"],
    ["Command palette", "Komut paleti", "Befehlspalette", "Paleta de comandos", "Palette de commandes", "Палитра команд"],
    ["Keep awake", "Uyanık tut", "Wach halten", "Mantener activo", "Garder éveillé", "Не засыпать"],
    ["Sounds", "Sesler", "Töne", "Sonidos", "Sons", "Звуки"],
    ["Quit HoverDock", "HoverDock'tan çık", "HoverDock beenden", "Salir de HoverDock", "Quitter HoverDock", "Выйти из HoverDock"],
];

fn build(core: &Core) -> tauri::Result<Menu<tauri::Wry>> {
    let app = &core.app;
    let lang = crate::platform::language(&json!({ "language": core.setting("language") }));
    let at = crate::platform::LANGUAGES.iter().position(|l| *l == lang).unwrap_or(0);
    let t = |i: usize| LABELS[i][at];
    let with_keys = |i: usize, id: &str| {
        let mut keys = crate::features::keys::of(core, id);
        if cfg!(target_os = "macos") {
            for (a, b) in [("Ctrl+", "⌃"), ("Alt+", "⌥"), ("Shift+", "⇧"), ("Super+", "⌘")] {
                keys = keys.replace(a, b);
            }
        }
        if keys.is_empty() { t(i).to_string() } else { format!("{}\t{keys}", t(i)) }
    };
    Menu::with_items(app, &[
        &MenuItem::with_id(app, "open", t(0), true, None::<&str>)?,
        &MenuItem::with_id(app, "wheel", with_keys(1, "wheel"), true, None::<&str>)?,
        &MenuItem::with_id(app, "island", with_keys(2, "island"), true, None::<&str>)?,
        &MenuItem::with_id(app, "palette", with_keys(3, "palette"), true, None::<&str>)?,
        &PredefinedMenuItem::separator(app)?,
        &CheckMenuItem::with_id(app, "awake", t(4), true, core.setting_b("keepAwake"), None::<&str>)?,
        &CheckMenuItem::with_id(app, "sounds", t(5), true, core.setting_b("sounds"), None::<&str>)?,
        &PredefinedMenuItem::separator(app)?,
        &MenuItem::with_id(app, "quit", t(6), true, None::<&str>)?,
    ])
}

pub fn create(core: &Arc<Core>) {
    let Ok(menu) = build(core) else { return };
    let icon = tauri::image::Image::from_bytes(include_bytes!("../../src/assets/tray.png")).ok();
    let mut b = TrayIconBuilder::with_id("main").tooltip("HoverDock").menu(&menu).show_menu_on_left_click(false);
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
