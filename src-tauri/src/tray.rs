//! System tray icon + menu. Exists so the app can keep the global hotkey
//! registered and running even with no window open — the app only truly
//! exits via the tray's "Quit" (see `lib.rs`'s close-hides-not-quits main
//! window handling).

use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::AppHandle;

use crate::main_window;

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let open_item = MenuItem::with_id(app, "open", "Open promptpad", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open_item, &quit_item])?;

    TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip("promptpad")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => main_window::show(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;

    Ok(())
}
