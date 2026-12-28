use promptpad_core::Bucket;
use tauri::State;

use crate::state::AppState;

#[tauri::command]
pub fn create_bucket(state: State<AppState>, name: String) -> Result<Bucket, String> {
    state.with_store(|store| store.create_bucket(name))
}

#[tauri::command]
pub fn list_buckets(state: State<AppState>) -> Result<Vec<Bucket>, String> {
    state.with_store(|store| store.list_buckets())
}

#[tauri::command]
pub fn rename_bucket(
    state: State<AppState>,
    bucket_id: String,
    name: String,
) -> Result<Bucket, String> {
    state.with_store(|store| store.rename_bucket(&bucket_id, name))
}

/// "Delete" for the user; see `WorkspaceStore::archive_bucket`.
#[tauri::command]
pub fn archive_bucket(state: State<AppState>, bucket_id: String) -> Result<(), String> {
    state.with_store(|store| store.archive_bucket(&bucket_id))
}

#[tauri::command]
pub fn restore_bucket(state: State<AppState>, bucket_id: String) -> Result<(), String> {
    state.with_store(|store| store.restore_bucket(&bucket_id))
}
