//! Stable ID generation.
//!
//! ULIDs (not UUIDv4) so ids stay lexicographically sortable by creation
//! time — useful as a free default ordering fallback and for the
//! append-only event log — while remaining as suitable for future
//! multi-device replication as a UUID would be.

use ulid::Ulid;

/// Generate a new stable id. Called only from `promptpad-core` (never from
/// the frontend), so the two Tauri windows can never race on id generation.
pub fn new_id() -> String {
    Ulid::new().to_string()
}
