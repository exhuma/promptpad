//! The user's settings. They are kept apart from the workspace, because
//! they say where the workspace is.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::store::{atomic_write_json, StoreError};

/// A shortcut that is `null` in the file is switched off. One that is
/// missing has its default.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub capture_shortcut: Option<String>,
    pub main_window_shortcut: Option<String>,
    /// `None` stands for the default folder of the operating system.
    pub workspace_dir: Option<PathBuf>,
    /// Whether promptpad asks GitHub for a newer release on start.
    pub check_for_updates: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            capture_shortcut: Some("Ctrl+Shift+Space".to_string()),
            main_window_shortcut: Some("Ctrl+Alt+P".to_string()),
            workspace_dir: None,
            check_for_updates: true,
        }
    }
}

impl Settings {
    /// Reads the settings, or returns the defaults if there is no file yet.
    pub fn load(path: &Path) -> Result<Self, StoreError> {
        match fs::read(path) {
            Ok(data) => Ok(serde_json::from_slice(&data)?),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(err) => Err(err.into()),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), StoreError> {
        atomic_write_json(path, self)
    }
}
