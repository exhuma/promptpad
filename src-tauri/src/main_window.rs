//! Brings the main window back, whether it is hidden, minimised or behind
//! other windows.

use tauri::{AppHandle, Manager};

pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}
