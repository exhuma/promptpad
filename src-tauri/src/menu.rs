//! The menu bar of the main window. Most entries only send their id to the
//! main window, which already knows how to do these things.
//!
//! Single keys are part of the label and not real accelerators: those would
//! also take the key away while the user is typing.

use std::collections::HashMap;

use tauri::menu::{
    AboutMetadata, IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu,
};
use tauri::{AppHandle, Emitter, Manager, State, Wry};

use crate::guide_window;

const MENU_COMMAND_EVENT: &str = "menu-command";
const GUIDE: &str = "guide";

/// The entries that the main window switches on and off.
pub struct MenuItems(HashMap<&'static str, MenuItem<Wry>>);

type Entry = Option<(&'static str, &'static str)>;

const FILE: [Entry; 6] = [
    Some(("new-prompt", "New &Prompt (n)")),
    Some(("new-bucket", "New &Bucket")),
    None,
    Some(("settings", "&Settings… (Ctrl+,)")),
    None,
    Some(("quit-app", "&Quit")),
];
const EDIT: [Entry; 11] = [
    Some(("undo", "&Undo (u)")),
    Some(("redo", "&Redo (Shift+u)")),
    None,
    Some(("copy-prompt", "&Copy Prompt (c)")),
    Some(("duplicate-prompt", "Dup&licate Prompt (d)")),
    Some(("delete-prompt", "&Delete Prompt (x)")),
    None,
    Some(("rename-bucket", "Re&name Bucket (F2)")),
    Some(("delete-bucket", "Delete &Bucket…")),
    None,
    Some(("search", "&Search Prompts… (Ctrl+K)")),
];
const HELP: [Entry; 3] = [
    Some((GUIDE, "User &Guide")),
    Some(("shortcuts", "&Keyboard Shortcuts (?)")),
    None,
];

pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let mut items = HashMap::new();
    let file = submenu(app, "&File", &FILE, &mut items)?;
    let edit = submenu(app, "&Edit", &EDIT, &mut items)?;
    let help = submenu(app, "&Help", &HELP, &mut items)?;
    let about = AboutMetadata {
        version: Some(app.package_info().version.to_string()),
        comments: Some(app.package_info().description.to_string()),
        license: Some("MIT".to_string()),
        icon: app.default_window_icon().cloned(),
        ..Default::default()
    };
    help.append(&PredefinedMenuItem::about(app, Some("&About promptpad"), Some(about))?)?;

    let menu = Menu::with_items(app, &[&file, &edit, &help])?;
    if cfg!(target_os = "macos") {
        // The first menu carries the name of the app, and Cmd+C and the
        // like only work in text fields with these entries.
        let hide = PredefinedMenuItem::hide(app, None)?;
        menu.prepend(&Submenu::with_items(app, "promptpad", true, &[&hide])?)?;
        edit.append_items(&[
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ])?;
        app.set_menu(menu)?;
    } else if let Some(window) = app.get_webview_window("main") {
        // Only this window: the capture window has no room for a menu.
        window.set_menu(menu)?;
    }
    app.on_menu_event(on_menu_event);
    app.manage(MenuItems(items));
    Ok(())
}

fn submenu(
    app: &AppHandle,
    title: &str,
    entries: &[Entry],
    items: &mut HashMap<&'static str, MenuItem<Wry>>,
) -> tauri::Result<Submenu<Wry>> {
    let submenu = Submenu::new(app, title, true)?;
    for entry in entries {
        let Some((id, label)) = *entry else {
            submenu.append(&PredefinedMenuItem::separator(app)?)?;
            continue;
        };
        let item = MenuItem::with_id(app, id, label, true, None::<&str>)?;
        submenu.append(&item as &dyn IsMenuItem<Wry>)?;
        items.insert(id, item);
    }
    Ok(submenu)
}

fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    let id = event.id.as_ref();
    if id == GUIDE {
        guide_window::show(app);
    } else if app.state::<MenuItems>().0.contains_key(id) {
        let _ = app.emit_to("main", MENU_COMMAND_EVENT, id);
    }
}

/// Greys out the entries that would do nothing right now. Those which
/// *enabled* does not mention stay as they are.
#[tauri::command]
pub fn set_menu_state(
    items: State<MenuItems>,
    enabled: HashMap<String, bool>,
) -> Result<(), String> {
    for (id, is_enabled) in enabled {
        if let Some(item) = items.0.get(id.as_str()) {
            item.set_enabled(is_enabled).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// The main window calls this for "Quit", once all text is saved.
#[tauri::command]
pub fn quit(app: AppHandle) {
    app.exit(0);
}
