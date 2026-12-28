use promptpad_core::Prompt;
use tauri::{AppHandle, Emitter, State};

use crate::AppState;

const PROMPTS_CHANGED_EVENT: &str = "prompts-changed";

/// The on-disk path of the workspace folder (see `AGENTS.md`'s on-disk
/// layout note), for display in the UI -- e.g. a status bar -- so the
/// user can find their data without knowing Tauri's per-OS app-data
/// conventions by heart.
#[tauri::command]
pub fn get_workspace_path(state: State<AppState>) -> Result<String, String> {
    Ok(state.store.lock().unwrap().root().display().to_string())
}

#[tauri::command]
pub fn get_last_active_bucket(state: State<AppState>) -> Result<Option<String>, String> {
    state
        .store
        .lock()
        .unwrap()
        .get_last_active_bucket()
        .map_err(|e| e.to_string())
}

/// Called whenever the main window's bucket selection changes — this is
/// the single persisted signal the capture window's quick-capture flow
/// reads, standing in for "the bucket open the last time the main window
/// had focus" without any separate focus-tracking code.
#[tauri::command]
pub fn set_last_active_bucket(state: State<AppState>, bucket_id: String) -> Result<(), String> {
    state
        .store
        .lock()
        .unwrap()
        .set_last_active_bucket(&bucket_id)
        .map_err(|e| e.to_string())
}

/// The capture window's one command: create a prompt in the last-active
/// bucket. Returns a clear error (surfaced inline in the capture box)
/// rather than failing silently if no bucket has ever been selected yet.
#[tauri::command]
pub fn capture_quick_prompt(state: State<AppState>, app: AppHandle, text: String) -> Result<Prompt, String> {
    let store = state.store.lock().unwrap();

    let bucket_id = store
        .get_last_active_bucket()
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "Create a bucket in the main window first".to_string())?;

    let prompt = store
        .create_prompt(&bucket_id, text)
        .map_err(|e| e.to_string())?;

    let _ = app.emit(PROMPTS_CHANGED_EVENT, &bucket_id);
    Ok(prompt)
}
