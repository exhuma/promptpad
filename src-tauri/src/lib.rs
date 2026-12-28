//! App assembly: plugins, tray, global hotkey, capture window, and the IPC
//! command registry. Domain logic lives in `promptpad-core`; everything in
//! this crate is Tauri wiring around it.

mod capture_window;
mod commands;
mod hotkey;
mod main_window;
mod tray;

use std::sync::Mutex;

use promptpad_core::WorkspaceStore;
use tauri::{Manager, WindowEvent};

pub struct AppState {
    pub store: Mutex<WorkspaceStore>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Has to be the first plugin: a second start must stop before it
        // tries to register the hotkey, which the first one already owns.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            main_window::show(app);
        }))
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(hotkey::plugin())
        .setup(|app| {
            let workspace_root = app.path().app_data_dir()?.join("workspace");
            let store = WorkspaceStore::open(workspace_root)
                .expect("failed to open workspace store");
            app.manage(AppState {
                store: Mutex::new(store),
            });

            tray::setup(app.handle())?;
            hotkey::register(app.handle())?;
            capture_window::create_hidden(app.handle())?;

            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the main window must not kill the tray/hotkey — the
            // app only truly exits via the tray's "Quit" menu item.
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::bucket_commands::create_bucket,
            commands::bucket_commands::list_buckets,
            commands::bucket_commands::archive_bucket,
            commands::bucket_commands::restore_bucket,
            commands::prompt_commands::create_prompt,
            commands::prompt_commands::list_prompts,
            commands::prompt_commands::edit_prompt,
            commands::prompt_commands::move_prompt,
            commands::prompt_commands::copy_prompt,
            commands::prompt_commands::archive_prompt,
            commands::prompt_commands::restore_prompt,
            commands::workspace_commands::get_workspace_path,
            commands::workspace_commands::get_last_active_bucket,
            commands::workspace_commands::set_last_active_bucket,
            commands::workspace_commands::capture_quick_prompt,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
