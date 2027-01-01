use promptpad_core::Prompt;
use tauri::{AppHandle, Emitter, State};

use crate::state::AppState;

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
    let prompt = state.with_store(|store| store.create_prompt(&bucket_id, text))?;
    let _ = app.emit(PROMPTS_CHANGED_EVENT, &bucket_id);
    Ok(prompt)
}

#[tauri::command]
pub fn list_prompts(state: State<AppState>, bucket_id: String) -> Result<Vec<Prompt>, String> {
    state.with_store(|store| store.list_prompts(&bucket_id))
}

#[tauri::command]
pub fn edit_prompt(
    state: State<AppState>,
    app: AppHandle,
    bucket_id: String,
    prompt_id: String,
    text: String,
) -> Result<Prompt, String> {
    let prompt = state.with_store(|store| store.edit_prompt(&bucket_id, &prompt_id, text))?;
    let _ = app.emit(PROMPTS_CHANGED_EVENT, &bucket_id);
    Ok(prompt)
}

/// Collapses or expands prompts of one bucket. View state only: no event and
/// no new `updated_at`. The window that asked already shows the change, and
/// the capture window shows no prompts, so nothing is emitted.
#[tauri::command]
pub fn set_prompts_collapsed(
    state: State<AppState>,
    bucket_id: String,
    prompt_ids: Vec<String>,
    collapsed: bool,
) -> Result<(), String> {
    state.with_store(|store| store.set_prompts_collapsed(&bucket_id, &prompt_ids, collapsed))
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
    let prompt = state.with_store(|store| store.move_prompt(&bucket_id, &prompt_id, before_id.as_deref(), after_id.as_deref()))?;
    let _ = app.emit(PROMPTS_CHANGED_EVENT, &bucket_id);
    Ok(prompt)
}

/// Records that a prompt's text was copied to the clipboard. The actual
/// clipboard write happens on the frontend via
/// `@tauri-apps/plugin-clipboard-manager` — this only appends the
/// `PromptCopied` event, it does not touch the clipboard itself.
#[tauri::command]
pub fn copy_prompt(state: State<AppState>, bucket_id: String, prompt_id: String) -> Result<(), String> {
    state.with_store(|store| store.record_prompt_copied(&bucket_id, &prompt_id))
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
    state.with_store(|store| store.archive_prompt(&bucket_id, &prompt_id))?;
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
    state.with_store(|store| store.restore_prompt(&bucket_id, &prompt_id))?;
    let _ = app.emit(PROMPTS_CHANGED_EVENT, &bucket_id);
    Ok(())
}
