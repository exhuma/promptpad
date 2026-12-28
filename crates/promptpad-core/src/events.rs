//! Append-only event log: `events/<YYYY-MM-DD>.jsonl`, one JSON object per
//! line, rotated by UTC date. Kept separate from the bucket files so an
//! autosave-driven edit never forces a read-modify-write of a growing
//! array — appending a line is the only write this module ever does.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use chrono::Utc;

use crate::model::PromptEvent;
use crate::store::StoreError;

/// Append one event to the current UTC day's log file under
/// `<workspace_root>/events/`.
pub fn append_event(workspace_root: &Path, event: &PromptEvent) -> Result<(), StoreError> {
    let dir = workspace_root.join("events");
    std::fs::create_dir_all(&dir)?;

    let filename = format!("{}.jsonl", Utc::now().format("%Y-%m-%d"));
    let path = dir.join(filename);

    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    let line = serde_json::to_string(event)?;
    writeln!(file, "{line}")?;
    Ok(())
}
