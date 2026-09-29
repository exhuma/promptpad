//! Thin `#[tauri::command]` handlers — the IPC boundary only. Each command
//! translates its arguments, calls into `promptpad_core::WorkspaceStore`,
//! and maps `StoreError` to a plain `String` for the frontend. All actual
//! domain logic lives in the `promptpad-core` crate, not here.

pub mod bucket_commands;
pub mod prompt_commands;
pub mod workspace_commands;
