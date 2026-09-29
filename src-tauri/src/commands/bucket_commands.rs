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
