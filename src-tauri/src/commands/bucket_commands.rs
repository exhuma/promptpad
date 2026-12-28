use promptpad_core::Bucket;
use tauri::State;

use crate::AppState;

#[tauri::command]
pub fn create_bucket(state: State<AppState>, name: String) -> Result<Bucket, String> {
    state
        .store
        .lock()
        .unwrap()
        .create_bucket(name)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_buckets(state: State<AppState>) -> Result<Vec<Bucket>, String> {
    state
        .store
        .lock()
        .unwrap()
        .list_buckets()
        .map_err(|e| e.to_string())
}

/// "Delete" for the user; see `WorkspaceStore::archive_bucket`.
#[tauri::command]
pub fn archive_bucket(state: State<AppState>, bucket_id: String) -> Result<(), String> {
    state
        .store
        .lock()
        .unwrap()
        .archive_bucket(&bucket_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn restore_bucket(state: State<AppState>, bucket_id: String) -> Result<(), String> {
    state
        .store
        .lock()
        .unwrap()
        .restore_bucket(&bucket_id)
        .map_err(|e| e.to_string())
}
