//! The global (system-wide) shortcuts. They work from any application, also
//! while the main window is closed.

use promptpad_core::Settings;
use serde::Deserialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::main_window;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    Capture,
    MainWindow,
}

impl Action {
    const ALL: [Self; 2] = [Self::Capture, Self::MainWindow];

    fn label(self) -> &'static str {
        match self {
            Self::Capture => "quick capture",
            Self::MainWindow => "showing the main window",
        }
    }

    fn keys(self, settings: &Settings) -> Option<&String> {
        match self {
            Self::Capture => settings.capture_shortcut.as_ref(),
            Self::MainWindow => settings.main_window_shortcut.as_ref(),
        }
    }

    fn run(self, app: &AppHandle) {
        match self {
            Self::Capture => show_capture_window(app),
            Self::MainWindow => main_window::show(app),
        }
    }
}

/// Returns *settings* with new keys for *action*, or why they can't be used.
pub fn with_keys(
    mut settings: Settings,
    action: Action,
    keys: Option<String>,
) -> Result<Settings, String> {
    if let Some(keys) = &keys {
        let wanted = parse(keys)?;
        for other in Action::ALL.into_iter().filter(|other| *other != action) {
            let taken = other.keys(&settings).and_then(|keys| parse(keys).ok());
            if taken == Some(wanted) {
                return Err(format!("{keys} is already used for {}", other.label()));
            }
        }
    }
    match action {
        Action::Capture => settings.capture_shortcut = keys,
        Action::MainWindow => settings.main_window_shortcut = keys,
    }
    Ok(settings)
}

/// Replaces all shortcuts with those in *settings*. Returns a message for
/// each one that could not be registered. The others still work.
pub fn register_all(app: &AppHandle, settings: &Settings) -> Vec<String> {
    unregister_all(app);
    let register = |action| register(app, settings, action).err();
    Action::ALL.into_iter().filter_map(register).collect()
}

pub fn unregister_all(app: &AppHandle) {
    let _ = app.global_shortcut().unregister_all();
}

/// Registers the keys of a single action, if it has any.
pub fn register(app: &AppHandle, settings: &Settings, action: Action) -> Result<(), String> {
    let Some(keys) = action.keys(settings) else {
        return Ok(());
    };
    app.global_shortcut()
        .on_shortcut(parse(keys)?, move |app, _, event| {
            if event.state() == ShortcutState::Pressed {
                action.run(app);
            }
        })
        .map_err(|_| {
            format!(
                "Could not use {keys} for {}, maybe another application has it",
                action.label()
            )
        })
}

fn parse(keys: &str) -> Result<Shortcut, String> {
    keys.parse()
        .map_err(|_| format!("{keys} can't be used as a shortcut"))
}

fn show_capture_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("capture") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}
