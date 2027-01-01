//! App assembly: plugins, tray, menu, global shortcuts, windows, and the
//! IPC command registry. Domain logic lives in `promptpad-core`; everything
//! in this crate is Tauri wiring around it.

mod capture_window;
mod commands;
mod guide_window;
mod hotkey;
mod main_window;
mod menu;
mod state;
mod tray;

use tauri::{Manager, WindowEvent};

use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Has to be the first plugin: a second start must stop before it
        // tries to register the hotkey, which the first one already owns.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            main_window::show(app);
        }))
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let state = AppState::load(app.handle())?;
            state.report(hotkey::register_all(app.handle(), &state.settings()));
            app.manage(state);

            tray::setup(app.handle())?;
            menu::setup(app.handle())?;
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
            commands::bucket_commands::rename_bucket,
            commands::bucket_commands::archive_bucket,
            commands::bucket_commands::restore_bucket,
            commands::prompt_commands::create_prompt,
            commands::prompt_commands::list_prompts,
            commands::prompt_commands::edit_prompt,
            commands::prompt_commands::move_prompt,
            commands::prompt_commands::set_prompts_collapsed,
            commands::prompt_commands::copy_prompt,
            commands::prompt_commands::archive_prompt,
            commands::prompt_commands::restore_prompt,
            commands::workspace_commands::get_last_active_bucket,
            commands::workspace_commands::set_last_active_bucket,
            commands::workspace_commands::capture_quick_prompt,
            commands::settings_commands::get_settings,
            commands::settings_commands::pause_shortcuts,
            commands::settings_commands::resume_shortcuts,
            commands::settings_commands::set_shortcut,
            commands::settings_commands::pick_folder,
            commands::settings_commands::change_workspace,
            commands::settings_commands::reopen_workspace,
            commands::settings_commands::set_check_for_updates,
            commands::update_commands::newer_release,
            menu::set_menu_state,
            menu::quit,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
