//! The user guide in a window of its own, so it can stay open next to the
//! main window. The page is built from `docs/user-guide.md`.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

const LABEL: &str = "guide";

pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        let _ = window.unminimize();
        let _ = window.set_focus();
        return;
    }
    let app = app.clone();
    // Windows deadlocks if an event handler creates a window itself.
    std::thread::spawn(move || {
        let _ = WebviewWindowBuilder::new(&app, LABEL, WebviewUrl::App("guide.html".into()))
            .title("promptpad User Guide")
            .inner_size(820.0, 760.0)
            .build();
    });
}
