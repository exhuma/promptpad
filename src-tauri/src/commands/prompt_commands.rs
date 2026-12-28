use promptpad_core::Prompt;
use tauri::{AppHandle, Emitter, State};

use crate::AppState;

/// Emitted after any mutating prompt command succeeds, so an already-open
/// main window can refresh the affected bucket — used in particular so a
/// prompt captured via the global hotkey shows up without a manual reload.
/// A narrow, justified use of Tauri's event bus, not a general pub/sub
/// layer: this is the one place the main and capture windows' state needs
/// to stay in sync.
const PROMPTS_CHANGED_EVENT: &str = "prompts-changed";

#[tauri::command]
pub fn create_prompt(
    state: State<AppState>,
    app: AppHandle,
    bucket_id: String,
    text: String,
) -> Result<Prompt, String> {
    let prompt = state
        .store
        .lock()
        .unwrap()
        .create_prompt(&bucket_id, text)
        .map_err(|e| e.to_string())?;
    let _ = app.emit(PROMPTS_CHANGED_EVENT, &bucket_id);
    Ok(prompt)
}

#[tauri::command]
pub fn list_prompts(state: State<AppState>, bucket_id: String) -> Result<Vec<Prompt>, String> {
    state
        .store
        .lock()
        .unwrap()
        .list_prompts(&bucket_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn edit_prompt(
    state: State<AppState>,
    app: AppHandle,
    bucket_id: String,
    prompt_id: String,
    text: String,
) -> Result<Prompt, String> {
    let prompt = state
        .store
        .lock()
        .unwrap()
        .edit_prompt(&bucket_id, &prompt_id, text)
        .map_err(|e| e.to_string())?;
    let _ = app.emit(PROMPTS_CHANGED_EVENT, &bucket_id);
    Ok(prompt)
}

/// `before_id`/`after_id` are the neighboring prompts the frontend detected
/// the drop landed between (either may be absent at a list boundary) — the
/// actual fractional-index math happens only in `promptpad_core::position`.
#[tauri::command]
pub fn move_prompt(
    state: State<AppState>,
    app: AppHandle,
    bucket_id: String,
    prompt_id: String,
    before_id: Option<String>,
    after_id: Option<String>,
) -> Result<Prompt, String> {
    let prompt = state
        .store
        .lock()
        .unwrap()
        .move_prompt(
            &bucket_id,
            &prompt_id,
            before_id.as_deref(),
            after_id.as_deref(),
        )
        .map_err(|e| e.to_string())?;
    let _ = app.emit(PROMPTS_CHANGED_EVENT, &bucket_id);
    Ok(prompt)
}

/// Records that a prompt's text was copied to the clipboard. The actual
/// clipboard write happens on the frontend via
/// `@tauri-apps/plugin-clipboard-manager` — this only appends the
/// `PromptCopied` event, it does not touch the clipboard itself.
#[tauri::command]
pub fn copy_prompt(state: State<AppState>, bucket_id: String, prompt_id: String) -> Result<(), String> {
    state
        .store
        .lock()
        .unwrap()
        .record_prompt_copied(&bucket_id, &prompt_id)
        .map_err(|e| e.to_string())
}

/// Archives a prompt (see promptpad_core::store's "persistence instead of
/// deletion" doc comment) so it stops appearing in the list.
#[tauri::command]
pub fn archive_prompt(
    state: State<AppState>,
    app: AppHandle,
    bucket_id: String,
    prompt_id: String,
) -> Result<(), String> {
    state
        .store
        .lock()
        .unwrap()
        .archive_prompt(&bucket_id, &prompt_id)
        .map_err(|e| e.to_string())?;
    let _ = app.emit(PROMPTS_CHANGED_EVENT, &bucket_id);
    Ok(())
}

/// Reverses `archive_prompt` -- the backend half of "Undo delete".
#[tauri::command]
pub fn restore_prompt(
    state: State<AppState>,
    app: AppHandle,
    bucket_id: String,
    prompt_id: String,
) -> Result<(), String> {
    state
        .store
        .lock()
        .unwrap()
        .restore_prompt(&bucket_id, &prompt_id)
        .map_err(|e| e.to_string())?;
    let _ = app.emit(PROMPTS_CHANGED_EVENT, &bucket_id);
    Ok(())
}
