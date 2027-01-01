//! Thin `#[tauri::command]` handlers — the IPC boundary only. Each command
//! translates its arguments and calls into `promptpad_core` or one of the
//! modules next to `commands/`. All actual
//! domain logic lives in the `promptpad-core` crate, not here.

pub mod bucket_commands;
pub mod prompt_commands;
pub mod settings_commands;
pub mod update_commands;
pub mod workspace_commands;
