//! What the commands share: the settings and the workspace they point to.

use std::path::PathBuf;
use std::sync::Mutex;

use promptpad_core::{prepare_folder, Arrival, Settings, StoreError, WorkspaceStore};
use tauri::{AppHandle, Manager};

pub struct AppState {
    settings: Mutex<Settings>,
    settings_path: PathBuf,
    default_workspace: PathBuf,
    /// `None` while the storage folder is not available, for example
    /// because it is on a disk that is not mounted.
    store: Mutex<Option<WorkspaceStore>>,
    /// What went wrong at startup, for the UI to show.
    problems: Mutex<Vec<String>>,
}

impl AppState {
    pub fn load(app: &AppHandle) -> tauri::Result<Self> {
        let settings_path = app.path().app_config_dir()?.join("settings.json");
        let mut problems = Vec::new();
        let settings = Settings::load(&settings_path).unwrap_or_else(|err| {
            problems.push(format!("Could not read the settings, using the defaults: {err}"));
            Settings::default()
        });
        let state = Self {
            settings: Mutex::new(settings),
            settings_path,
            default_workspace: app.path().app_data_dir()?.join("workspace"),
            store: Mutex::new(None),
            problems: Mutex::new(problems),
        };
        if let Err(problem) = state.reopen_workspace() {
            state.report(vec![problem]);
        }
        Ok(state)
    }

    pub fn settings(&self) -> Settings {
        self.settings.lock().unwrap().clone()
    }

    pub fn save_settings(&self, settings: Settings) -> Result<(), String> {
        settings
            .save(&self.settings_path)
            .map_err(|e| format!("Could not save the settings: {e}"))?;
        *self.settings.lock().unwrap() = settings;
        Ok(())
    }

    pub fn report(&self, problems: Vec<String>) {
        self.problems.lock().unwrap().extend(problems);
    }

    pub fn problems(&self) -> Vec<String> {
        self.problems.lock().unwrap().clone()
    }

    pub fn workspace_dir(&self) -> PathBuf {
        let chosen = self.settings().workspace_dir;
        chosen.unwrap_or_else(|| self.default_workspace.clone())
    }

    pub fn is_workspace_open(&self) -> bool {
        self.store.lock().unwrap().is_some()
    }

    /// Runs *action* on the workspace, or fails if that is not available.
    pub fn with_store<T>(
        &self,
        action: impl FnOnce(&WorkspaceStore) -> Result<T, StoreError>,
    ) -> Result<T, String> {
        let store = self.store.lock().unwrap();
        let store = store.as_ref().ok_or("The storage folder is not available")?;
        action(store).map_err(|e| e.to_string())
    }

    /// Opens the workspace the settings point to. A folder the user chose
    /// must exist: a new, empty workspace in place of an unmounted disk
    /// would look as if all prompts were lost.
    pub fn reopen_workspace(&self) -> Result<(), String> {
        let dir = self.workspace_dir();
        let is_chosen = self.settings().workspace_dir.is_some();
        if is_chosen && !WorkspaceStore::exists(&dir) {
            return Err(format!("There is no promptpad data in {}", dir.display()));
        }
        let opened = WorkspaceStore::open(dir).map_err(|e| e.to_string())?;
        *self.store.lock().unwrap() = Some(opened);
        Ok(())
    }

    /// Makes *dir* the workspace. Nothing changes if any step fails.
    pub fn change_workspace(&self, dir: PathBuf) -> Result<Arrival, String> {
        // Held until the end, so that no prompt is saved to the old folder
        // after it was copied.
        let mut store = self.store.lock().unwrap();
        let arrival = prepare_folder(store.as_ref().map(WorkspaceStore::root), &dir)
            .map_err(|e| e.to_string())?;
        let opened = WorkspaceStore::open(dir.clone()).map_err(|e| e.to_string())?;
        self.save_settings(Settings {
            workspace_dir: Some(dir),
            ..self.settings()
        })?;
        *store = Some(opened);
        Ok(arrival)
    }
}
