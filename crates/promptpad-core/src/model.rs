//! The persisted data model: `Workspace` metadata, `Bucket`, `Prompt`, and
//! the `PromptEvent` log. See `../../../AGENTS.md` for the on-disk layout
//! these types serialize to.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// `workspace.json` — top-level workspace metadata. Not a container for
/// buckets/prompts themselves; those live one-file-per-bucket (see
/// `BucketFile`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceMeta {
    pub schema_version: u32,
    pub workspace_id: String,
    /// The bucket the main window last had selected. Read by the capture
    /// window's quick-capture flow so a hotkey-captured prompt lands
    /// somewhere sensible without the user choosing a bucket every time.
    pub last_active_bucket_id: Option<String>,
}

/// The on-disk shape of `buckets/<bucketId>.json`: a bucket and all of its
/// prompts together, since a bucket's prompts are the natural cohesive
/// unit — editing one bucket never touches another bucket's file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BucketFile {
    pub schema_version: u32,
    pub bucket: Bucket,
    pub prompts: Vec<Prompt>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bucket {
    pub id: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
    /// Present for forward schema compatibility; always `false` this
    /// slice — no archive/delete UI or commands exist yet to set it.
    pub archived: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prompt {
    pub id: String,
    pub bucket_id: String,
    /// Raw text is authoritative. A placeholder title (the first line) is
    /// computed at render time in the frontend and never stored here.
    pub text: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Fractional index driving drag-order; see `position.rs`. Not a
    /// priority field — purely a sort key.
    pub position: f64,
    /// Present for forward schema compatibility; always `false` this
    /// slice, same as `Bucket::archived`.
    pub archived: bool,
}

/// A lightweight, append-only log entry. Current state (`Bucket`/`Prompt`
/// above) is always the source of truth — this is not an event-sourcing
/// engine, just enough history to answer "did I already send this" and to
/// keep future replication feasible.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum PromptEvent {
    PromptCreated {
        id: String,
        prompt_id: String,
        bucket_id: String,
        at: DateTime<Utc>,
    },
    PromptEdited {
        id: String,
        prompt_id: String,
        bucket_id: String,
        at: DateTime<Utc>,
    },
    PromptMoved {
        id: String,
        prompt_id: String,
        bucket_id: String,
        from_position: f64,
        to_position: f64,
        at: DateTime<Utc>,
    },
    PromptCopied {
        id: String,
        prompt_id: String,
        bucket_id: String,
        at: DateTime<Utc>,
    },
    BucketCreated {
        id: String,
        bucket_id: String,
        at: DateTime<Utc>,
    },
    // Modeled now for forward-compatibility with the full spec's event
    // list; not constructed anywhere this slice, since archive/restore and
    // bucket-rename UI are out of scope until a later pass.
    #[allow(dead_code)]
    PromptArchived {
        id: String,
        prompt_id: String,
        at: DateTime<Utc>,
    },
    #[allow(dead_code)]
    PromptRestored {
        id: String,
        prompt_id: String,
        at: DateTime<Utc>,
    },
    #[allow(dead_code)]
    BucketRenamed {
        id: String,
        bucket_id: String,
        old_name: String,
        new_name: String,
        at: DateTime<Utc>,
    },
}
