use promptpad_core::{Prompt, StoreError};
use tauri::{AppHandle, Emitter, State};

use crate::state::AppState;

const PROMPTS_CHANGED_EVENT: &str = "prompts-changed";

#[tauri::command]
pub fn get_last_active_bucket(state: State<AppState>) -> Result<Option<String>, String> {
    state.with_store(|store| store.get_last_active_bucket())
}

/// Called whenever the main window's bucket selection changes — this is
/// the single persisted signal the capture window's quick-capture flow
/// reads, standing in for "the bucket open the last time the main window
/// had focus" without any separate focus-tracking code.
#[tauri::command]
pub fn set_last_active_bucket(state: State<AppState>, bucket_id: String) -> Result<(), String> {
    state.with_store(|store| store.set_last_active_bucket(&bucket_id))
}

/// The capture window's one command: create a prompt in the last-active
/// bucket. Returns a clear error (surfaced inline in the capture box)
/// rather than failing silently if no bucket has ever been selected yet.
#[tauri::command]
pub fn capture_quick_prompt(state: State<AppState>, app: AppHandle, text: String) -> Result<Prompt, String> {
    let prompt = state.with_store(|store| {
        let bucket_id = store.get_last_active_bucket()?.ok_or_else(|| {
            StoreError::Refused("Create a bucket in the main window first".to_string())
        })?;
        store.create_prompt(&bucket_id, text)
    })?;

    let _ = app.emit(PROMPTS_CHANGED_EVENT, &prompt.bucket_id);
    Ok(prompt)
}
