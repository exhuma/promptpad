use std::path::PathBuf;

use promptpad_core::{Arrival, Settings};
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::hotkey::{self, Action};
use crate::state::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsView {
    capture_shortcut: Option<String>,
    main_window_shortcut: Option<String>,
    workspace_path: String,
    /// Why the folder can't be used, e.g. because its disk is not mounted.
    workspace_problem: Option<String>,
    check_for_updates: bool,
    /// What went wrong at startup.
    problems: Vec<String>,
}

#[tauri::command]
pub fn get_settings(state: State<AppState>) -> SettingsView {
    let settings = state.settings();
    SettingsView {
        capture_shortcut: settings.capture_shortcut,
        main_window_shortcut: settings.main_window_shortcut,
        workspace_path: state.workspace_dir().display().to_string(),
        workspace_problem: state.workspace_problem(),
        check_for_updates: settings.check_for_updates,
        problems: state.problems(),
    }
}

/// Lets go of all global shortcuts, so that the user can press one of them
/// while recording a new one.
#[tauri::command]
pub fn pause_shortcuts(app: AppHandle) {
    hotkey::unregister_all(&app);
}

#[tauri::command]
pub fn resume_shortcuts(app: AppHandle, state: State<AppState>) {
    hotkey::register_all(&app, &state.settings());
}

/// Uses *keys* for *action* from now on, or switches it off without any.
/// If that fails, the old ones stay in use.
#[tauri::command]
pub fn set_shortcut(
    app: AppHandle,
    state: State<AppState>,
    action: Action,
    keys: Option<String>,
) -> Result<(), String> {
    let old = state.settings();
    let changed = hotkey::with_keys(old.clone(), action, keys).and_then(|new| {
        // The other shortcut may have a problem of its own. That is no
        // reason to refuse this one.
        hotkey::unregister_all(&app);
        hotkey::register(&app, &new, action)?;
        state.save_settings(new)
    });
    hotkey::register_all(&app, &state.settings());
    changed
}

/// Shows the folder dialog of the operating system.
#[tauri::command(async)]
pub fn pick_folder(app: AppHandle) -> Option<String> {
    let folder = app.dialog().file().blocking_pick_folder()?;
    Some(folder.to_string())
}

#[tauri::command(async)]
pub fn change_workspace(state: State<AppState>, path: PathBuf) -> Result<Arrival, String> {
    state.change_workspace(path)
}

/// Tries again to open a folder that was missing.
#[tauri::command]
pub fn reopen_workspace(state: State<AppState>) -> Result<(), String> {
    state.reopen_workspace()
}

/// Switches the check for a newer release on start on or off.
#[tauri::command]
pub fn set_check_for_updates(state: State<AppState>, enabled: bool) -> Result<(), String> {
    state.save_settings(Settings {
        check_for_updates: enabled,
        ..state.settings()
    })
}
