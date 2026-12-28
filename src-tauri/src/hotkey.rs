//! Global (system-wide) hotkey that opens the quick-capture window from
//! anywhere, even with the main window closed/unfocused.
//!
//! Hardcoded shortcut for this slice — no settings UI exists yet to let
//! the user change it; that's a known, accepted limitation, not an
//! oversight.

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const CAPTURE_SHORTCUT_MODIFIERS: Modifiers = Modifiers::SHIFT.union(Modifiers::CONTROL);
const CAPTURE_SHORTCUT_CODE: Code = Code::Space;

/// Builds the global-shortcut plugin with its press handler wired up.
/// Registered via `.plugin(...)` on the `tauri::Builder` in `lib.rs`. The
/// shortcut itself is registered with the OS separately, by `register()`
/// below, once an `AppHandle` exists (from `.setup()`).
pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, shortcut, event| {
            if shortcut.matches(CAPTURE_SHORTCUT_MODIFIERS, CAPTURE_SHORTCUT_CODE)
                && event.state() == ShortcutState::Pressed
            {
                show_capture_window(app);
            }
        })
        .build()
}

/// Registers the capture shortcut with the OS. Call once, from `.setup()`.
pub fn register(app: &AppHandle) -> Result<(), tauri_plugin_global_shortcut::Error> {
    let shortcut = Shortcut::new(Some(CAPTURE_SHORTCUT_MODIFIERS), CAPTURE_SHORTCUT_CODE);
    app.global_shortcut().register(shortcut)
}

fn show_capture_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("capture") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}
