//! Creates the quick-capture window: small, undecorated, always-on-top,
//! excluded from the taskbar, hidden at startup. The global hotkey (see
//! `hotkey.rs`) shows and focuses it on press; it never appears in the
//! taskbar or window switcher, since it's meant to feel like a transient
//! Spotlight-style capture box, not a second application window.

use tauri::{AppHandle, WebviewUrl, WebviewWindowBuilder};

pub fn create_hidden(app: &AppHandle) -> tauri::Result<()> {
    WebviewWindowBuilder::new(app, "capture", WebviewUrl::App("capture.html".into()))
        .title("promptpad capture")
        // Tall enough for the bucket-target row plus the textarea.
        .inner_size(480.0, 190.0)
        .resizable(false)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible(false)
        .build()?;

    Ok(())
}
