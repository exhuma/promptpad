use promptpad_core::update::{newer_release_in_json, Update};

/// The newest release, if it is newer than this build. *releases* is the
/// body of GitHub's release list, which the webview fetches.
///
/// The version is the one of this crate, not the app version of
/// `tauri.conf.json`: the Windows build replaces that by an MSI-safe number.
#[tauri::command]
pub fn newer_release(releases: String) -> Result<Option<Update>, String> {
    newer_release_in_json(env!("CARGO_PKG_VERSION"), &releases).map_err(|e| e.to_string())
}
