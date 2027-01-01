//! `WorkspaceStore`: the storage engine. Every mutating call does
//! load -> mutate -> atomic write -> append event -> return the updated
//! struct. Current state on disk is always the source of truth; the event
//! log (see `events.rs`) is a side effect, never read back to reconstruct
//! state.

use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::de::DeserializeOwned;
use serde::Deserialize;

use crate::events;
use crate::ids::new_id;
use crate::model::{Bucket, BucketFile, Prompt, PromptEvent, WorkspaceMeta};
use crate::position;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("{0}")]
    Refused(String),
}

/// The version of the file format, stored in every file. Raise it for each
/// change that an older promptpad would damage by saving the file again. It
/// drops the fields that it doesn't know.
const SCHEMA_VERSION: u32 = 1;

/// The file that makes a folder a workspace.
pub(crate) const WORKSPACE_FILE: &str = "workspace.json";

pub struct WorkspaceStore {
    root: PathBuf,
}

impl WorkspaceStore {
    /// Open (or initialize) a workspace rooted at `root`, creating the
    /// directory structure and `workspace.json` if this is a fresh
    /// workspace. Refuses one that a newer version has written.
    pub fn open(root: PathBuf) -> Result<Self, StoreError> {
        let store = Self { root };

        if store.workspace_meta_path().exists() {
            store.load_workspace_meta()?;
        }
        fs::create_dir_all(store.root.join("buckets"))?;
        if !store.workspace_meta_path().exists() {
            let meta = WorkspaceMeta {
                schema_version: SCHEMA_VERSION,
                workspace_id: new_id(),
                last_active_bucket_id: None,
            };
            atomic_write_json(&store.workspace_meta_path(), &meta)?;
        }

        Ok(store)
    }

    /// Whether *dir* contains a workspace already.
    pub fn exists(dir: &Path) -> bool {
        dir.join(WORKSPACE_FILE).is_file()
    }

    /// The workspace's root directory on disk -- where `workspace.json`,
    /// `buckets/`, and `events/` live. Surfaced to the UI (see the
    /// `get_settings` Tauri command) so the user can find their data
    /// without digging through OS-specific app-data conventions.
    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn create_bucket(&self, name: String) -> Result<Bucket, StoreError> {
        let bucket = Bucket {
            id: new_id(),
            name,
            created_at: Utc::now(),
            archived: false,
        };
        let file = BucketFile {
            schema_version: SCHEMA_VERSION,
            bucket: bucket.clone(),
            prompts: Vec::new(),
        };
        self.save_bucket_file(&file)?;

        self.append_event(PromptEvent::BucketCreated {
            id: new_id(),
            bucket_id: bucket.id.clone(),
            at: Utc::now(),
        })?;

        Ok(bucket)
    }

    pub fn list_buckets(&self) -> Result<Vec<Bucket>, StoreError> {
        let dir = self.root.join("buckets");
        let mut buckets = Vec::new();

        for entry in fs::read_dir(&dir)? {
            let path = entry?.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let file: BucketFile = load_json(&path)?;
            if !file.bucket.archived {
                buckets.push(file.bucket);
            }
        }

        buckets.sort_by_key(|b| b.created_at);
        Ok(buckets)
    }

    pub fn rename_bucket(&self, bucket_id: &str, name: String) -> Result<Bucket, StoreError> {
        let mut file = self.load_bucket_file(bucket_id)?;
        let old_name = std::mem::replace(&mut file.bucket.name, name.clone());
        self.save_bucket_file(&file)?;

        self.append_event(PromptEvent::BucketRenamed {
            id: new_id(),
            bucket_id: bucket_id.to_string(),
            old_name,
            new_name: name,
            at: Utc::now(),
        })?;

        Ok(file.bucket)
    }

    /// Archives a bucket with everything in it. `restore_bucket` reverses
    /// it. The bucket also stops being the quick-capture target: a prompt
    /// captured into it would never be seen.
    pub fn archive_bucket(&self, bucket_id: &str) -> Result<(), StoreError> {
        self.set_bucket_archived(bucket_id, true)?;

        let mut meta = self.load_workspace_meta()?;
        if meta.last_active_bucket_id.as_deref() == Some(bucket_id) {
            meta.last_active_bucket_id = None;
            atomic_write_json(&self.workspace_meta_path(), &meta)?;
        }

        self.append_event(PromptEvent::BucketArchived {
            id: new_id(),
            bucket_id: bucket_id.to_string(),
            at: Utc::now(),
        })
    }

    pub fn restore_bucket(&self, bucket_id: &str) -> Result<(), StoreError> {
        self.set_bucket_archived(bucket_id, false)?;

        self.append_event(PromptEvent::BucketRestored {
            id: new_id(),
            bucket_id: bucket_id.to_string(),
            at: Utc::now(),
        })
    }

    fn set_bucket_archived(&self, bucket_id: &str, archived: bool) -> Result<(), StoreError> {
        let mut file = self.load_bucket_file(bucket_id)?;
        file.bucket.archived = archived;
        self.save_bucket_file(&file)
    }

    pub fn create_prompt(&self, bucket_id: &str, text: String) -> Result<Prompt, StoreError> {
        let mut file = self.load_bucket_file(bucket_id)?;
        let positions: Vec<f64> = file.prompts.iter().map(|p| p.position).collect();
        let now = Utc::now();

        let prompt = Prompt {
            id: new_id(),
            bucket_id: bucket_id.to_string(),
            text,
            created_at: now,
            updated_at: now,
            position: position::position_after(&positions),
            archived: false,
            collapsed: false,
        };
        file.prompts.push(prompt.clone());
        self.save_bucket_file(&file)?;

        self.append_event(PromptEvent::PromptCreated {
            id: new_id(),
            prompt_id: prompt.id.clone(),
            bucket_id: bucket_id.to_string(),
            at: now,
        })?;

        Ok(prompt)
    }

    pub fn list_prompts(&self, bucket_id: &str) -> Result<Vec<Prompt>, StoreError> {
        let file = self.load_bucket_file(bucket_id)?;
        let mut prompts: Vec<Prompt> = file.prompts.into_iter().filter(|p| !p.archived).collect();
        prompts.sort_by(|a, b| {
            a.position
                .partial_cmp(&b.position)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        Ok(prompts)
    }

    pub fn edit_prompt(
        &self,
        bucket_id: &str,
        prompt_id: &str,
        text: String,
    ) -> Result<Prompt, StoreError> {
        let mut file = self.load_bucket_file(bucket_id)?;
        let now = Utc::now();

        let prompt = {
            let prompt = find_prompt_mut(&mut file.prompts, prompt_id)?;
            prompt.text = text;
            prompt.updated_at = now;
            prompt.clone()
        };
        self.save_bucket_file(&file)?;

        self.append_event(PromptEvent::PromptEdited {
            id: new_id(),
            prompt_id: prompt_id.to_string(),
            bucket_id: bucket_id.to_string(),
            at: now,
        })?;

        Ok(prompt)
    }

    /// Sets whether the listed prompts of a bucket are collapsed, in one
    /// write. This is view state, not an edit: `updated_at` stays and no
    /// event is appended.
    pub fn set_prompts_collapsed(
        &self,
        bucket_id: &str,
        prompt_ids: &[String],
        collapsed: bool,
    ) -> Result<(), StoreError> {
        let mut file = self.load_bucket_file(bucket_id)?;
        for prompt_id in prompt_ids {
            find_prompt_mut(&mut file.prompts, prompt_id)?.collapsed = collapsed;
        }
        self.save_bucket_file(&file)
    }

    /// Move a prompt to sit between `before_id` and `after_id` (either may
    /// be absent for a drop at the very top/bottom of the list). Position
    /// math lives entirely here — the frontend only reports which two
    /// prompts the drop landed between.
    pub fn move_prompt(
        &self,
        bucket_id: &str,
        prompt_id: &str,
        before_id: Option<&str>,
        after_id: Option<&str>,
    ) -> Result<Prompt, StoreError> {
        let mut file = self.load_bucket_file(bucket_id)?;

        let mut prev_pos = before_id
            .map(|id| find_position(&file.prompts, id))
            .transpose()?;
        let mut next_pos = after_id
            .map(|id| find_position(&file.prompts, id))
            .transpose()?;

        if let (Some(p), Some(n)) = (prev_pos, next_pos) {
            if position::needs_renormalize((n - p).abs()) {
                position::renormalize_positions(&mut file.prompts);
                prev_pos = before_id
                    .map(|id| find_position(&file.prompts, id))
                    .transpose()?;
                next_pos = after_id
                    .map(|id| find_position(&file.prompts, id))
                    .transpose()?;
            }
        }

        let new_position = position::position_between(prev_pos, next_pos);

        let from_position = {
            let prompt = find_prompt_mut(&mut file.prompts, prompt_id)?;
            let from = prompt.position;
            prompt.position = new_position;
            from
        };
        self.save_bucket_file(&file)?;

        self.append_event(PromptEvent::PromptMoved {
            id: new_id(),
            prompt_id: prompt_id.to_string(),
            bucket_id: bucket_id.to_string(),
            from_position,
            to_position: new_position,
            at: Utc::now(),
        })?;

        find_prompt(&file.prompts, prompt_id).cloned()
    }

    /// Record that a prompt's text was copied to the clipboard. Does not
    /// mutate the prompt itself (see AGENTS.md's "copy indicator is
    /// transient, not persisted" decision) — this only appends an event.
    pub fn record_prompt_copied(&self, bucket_id: &str, prompt_id: &str) -> Result<(), StoreError> {
        let file = self.load_bucket_file(bucket_id)?;
        find_prompt(&file.prompts, prompt_id)?;

        self.append_event(PromptEvent::PromptCopied {
            id: new_id(),
            prompt_id: prompt_id.to_string(),
            bucket_id: bucket_id.to_string(),
            at: Utc::now(),
        })
    }

    /// Archives a prompt -- it stops appearing in `list_prompts` (which
    /// already filters `!archived`), but the data itself is kept, per the
    /// project's "persistence instead of deletion" principle.
    /// `restore_prompt` reverses it.
    pub fn archive_prompt(&self, bucket_id: &str, prompt_id: &str) -> Result<(), StoreError> {
        let mut file = self.load_bucket_file(bucket_id)?;
        {
            let prompt = find_prompt_mut(&mut file.prompts, prompt_id)?;
            prompt.archived = true;
        }
        self.save_bucket_file(&file)?;

        self.append_event(PromptEvent::PromptArchived {
            id: new_id(),
            prompt_id: prompt_id.to_string(),
            at: Utc::now(),
        })
    }

    /// Reverses `archive_prompt`: the prompt shows up in `list_prompts`
    /// again, at the position it had before.
    pub fn restore_prompt(&self, bucket_id: &str, prompt_id: &str) -> Result<(), StoreError> {
        let mut file = self.load_bucket_file(bucket_id)?;
        find_prompt_mut(&mut file.prompts, prompt_id)?.archived = false;
        self.save_bucket_file(&file)?;

        self.append_event(PromptEvent::PromptRestored {
            id: new_id(),
            prompt_id: prompt_id.to_string(),
            at: Utc::now(),
        })
    }

    pub fn get_last_active_bucket(&self) -> Result<Option<String>, StoreError> {
        Ok(self.load_workspace_meta()?.last_active_bucket_id)
    }

    pub fn set_last_active_bucket(&self, bucket_id: &str) -> Result<(), StoreError> {
        let mut meta = self.load_workspace_meta()?;
        meta.last_active_bucket_id = Some(bucket_id.to_string());
        atomic_write_json(&self.workspace_meta_path(), &meta)
    }

    fn workspace_meta_path(&self) -> PathBuf {
        self.root.join(WORKSPACE_FILE)
    }

    fn bucket_path(&self, bucket_id: &str) -> PathBuf {
        self.root.join("buckets").join(format!("{bucket_id}.json"))
    }

    fn load_workspace_meta(&self) -> Result<WorkspaceMeta, StoreError> {
        load_json(&self.workspace_meta_path())
    }

    fn load_bucket_file(&self, bucket_id: &str) -> Result<BucketFile, StoreError> {
        load_json(&self.bucket_path(bucket_id))
    }

    fn save_bucket_file(&self, file: &BucketFile) -> Result<(), StoreError> {
        atomic_write_json(&self.bucket_path(&file.bucket.id), file)
    }

    fn append_event(&self, event: PromptEvent) -> Result<(), StoreError> {
        events::append_event(&self.root, &event)
    }
}

#[derive(Deserialize)]
struct FileVersion {
    schema_version: u32,
}

/// Loads a workspace file, unless a newer version of promptpad has written
/// it. The version is read first, because the rest may not fit our types.
fn load_json<T: DeserializeOwned>(path: &Path) -> Result<T, StoreError> {
    let data = fs::read(path)?;
    let file: FileVersion = serde_json::from_slice(&data)?;
    if file.schema_version > SCHEMA_VERSION {
        return Err(StoreError::Refused(
            "This data was saved by a newer version of promptpad. \
             Install that version to open it."
                .to_string(),
        ));
    }
    Ok(serde_json::from_slice(&data)?)
}

fn find_prompt<'a>(prompts: &'a [Prompt], prompt_id: &str) -> Result<&'a Prompt, StoreError> {
    prompts
        .iter()
        .find(|p| p.id == prompt_id)
        .ok_or_else(|| StoreError::NotFound(prompt_id.to_string()))
}

fn find_prompt_mut<'a>(
    prompts: &'a mut [Prompt],
    prompt_id: &str,
) -> Result<&'a mut Prompt, StoreError> {
    prompts
        .iter_mut()
        .find(|p| p.id == prompt_id)
        .ok_or_else(|| StoreError::NotFound(prompt_id.to_string()))
}

fn find_position(prompts: &[Prompt], prompt_id: &str) -> Result<f64, StoreError> {
    find_prompt(prompts, prompt_id).map(|p| p.position)
}

/// Write `value` as pretty JSON via write-to-temp-then-rename, so a reader
/// never observes a partially-written file.
pub(crate) fn atomic_write_json<T: serde::Serialize>(path: &Path, value: &T) -> Result<(), StoreError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut tmp_os = path.as_os_str().to_owned();
    tmp_os.push(".tmp");
    let tmp_path = PathBuf::from(tmp_os);

    let data = serde_json::to_vec_pretty(value)?;
    fs::write(&tmp_path, data)?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}
