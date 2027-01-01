//! Integration tests for `WorkspaceStore`, against a real temp directory —
//! no mocking of the filesystem. Each test follows Arrange-Act-Assert.

use std::fs;
use std::path::Path;

use promptpad_core::store::StoreError;
use promptpad_core::WorkspaceStore;
use serde_json::Value;
use tempfile::tempdir;

/// Reads every event line under `<root>/events/*.jsonl` and returns their
/// `type` tags, in the order they were appended.
fn event_types(root: &Path) -> Vec<String> {
    let mut types = Vec::new();
    let events_dir = root.join("events");
    if !events_dir.exists() {
        return types;
    }
    let mut files: Vec<_> = fs::read_dir(&events_dir).unwrap().map(|e| e.unwrap().path()).collect();
    files.sort();
    for path in files {
        let content = fs::read_to_string(path).unwrap();
        for line in content.lines() {
            let value: Value = serde_json::from_str(line).unwrap();
            types.push(value["type"].as_str().unwrap().to_string());
        }
    }
    types
}

#[test]
fn create_bucket_writes_expected_file_and_event() {
    let dir = tempdir().unwrap();
    let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();

    let bucket = store.create_bucket("Project Alpha".to_string()).unwrap();

    let bucket_file_path = dir.path().join("buckets").join(format!("{}.json", bucket.id));
    assert!(bucket_file_path.exists());

    let raw = fs::read_to_string(&bucket_file_path).unwrap();
    let parsed: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(parsed["bucket"]["name"], "Project Alpha");
    assert_eq!(parsed["bucket"]["archived"], false);
    assert_eq!(parsed["prompts"].as_array().unwrap().len(), 0);

    assert_eq!(event_types(dir.path()), vec!["BucketCreated"]);
}

#[test]
fn create_prompt_assigns_position_and_appends_event() {
    let dir = tempdir().unwrap();
    let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    let bucket = store.create_bucket("Inbox".to_string()).unwrap();

    let first = store.create_prompt(&bucket.id, "first thought".to_string()).unwrap();
    let second = store.create_prompt(&bucket.id, "second thought".to_string()).unwrap();

    assert_eq!(first.position, 1000.0);
    assert_eq!(second.position, 2000.0);
    assert_eq!(event_types(dir.path()), vec!["BucketCreated", "PromptCreated", "PromptCreated"]);
}

#[test]
fn a_fresh_store_reloaded_from_the_same_path_sees_identical_data() {
    let dir = tempdir().unwrap();
    let bucket_id;
    let prompt_id;
    {
        let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
        let bucket = store.create_bucket("Project Alpha".to_string()).unwrap();
        let prompt = store
            .create_prompt(&bucket.id, "Look at the authentication flow".to_string())
            .unwrap();
        bucket_id = bucket.id;
        prompt_id = prompt.id;
    }
    // Drop the first store entirely and open a brand new one against the
    // same directory — this is the actual serialization round-trip proof,
    // not just an in-memory assertion.
    let reopened = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();

    let buckets = reopened.list_buckets().unwrap();
    assert_eq!(buckets.len(), 1);
    assert_eq!(buckets[0].id, bucket_id);
    assert_eq!(buckets[0].name, "Project Alpha");

    let prompts = reopened.list_prompts(&bucket_id).unwrap();
    assert_eq!(prompts.len(), 1);
    assert_eq!(prompts[0].id, prompt_id);
    assert_eq!(prompts[0].text, "Look at the authentication flow");
}

#[test]
fn edit_prompt_updates_text_and_timestamp_but_not_creation_metadata() {
    let dir = tempdir().unwrap();
    let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    let bucket = store.create_bucket("Inbox".to_string()).unwrap();
    let created = store.create_prompt(&bucket.id, "draft".to_string()).unwrap();

    let edited = store
        .edit_prompt(&bucket.id, &created.id, "final text".to_string())
        .unwrap();

    assert_eq!(edited.text, "final text");
    assert_eq!(edited.created_at, created.created_at);
    assert_eq!(edited.position, created.position);
    assert!(edited.updated_at >= created.updated_at);

    let edited_events: Vec<_> = event_types(dir.path())
        .into_iter()
        .filter(|t| t == "PromptEdited")
        .collect();
    assert_eq!(edited_events.len(), 1);
}

#[test]
fn move_prompt_lands_strictly_between_its_neighbors_and_records_from_to() {
    let dir = tempdir().unwrap();
    let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    let bucket = store.create_bucket("Inbox".to_string()).unwrap();
    let first = store.create_prompt(&bucket.id, "first".to_string()).unwrap();
    let second = store.create_prompt(&bucket.id, "second".to_string()).unwrap();
    let third = store.create_prompt(&bucket.id, "third".to_string()).unwrap();

    // Move "third" to sit between "first" and "second".
    let moved = store
        .move_prompt(&bucket.id, &third.id, Some(&first.id), Some(&second.id))
        .unwrap();

    assert!(moved.position > first.position);
    assert!(moved.position < second.position);

    let prompts = store.list_prompts(&bucket.id).unwrap();
    let ids: Vec<&str> = prompts.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, vec![first.id.as_str(), third.id.as_str(), second.id.as_str()]);

    assert!(event_types(dir.path()).contains(&"PromptMoved".to_string()));
}

#[test]
fn archive_prompt_hides_it_without_destroying_the_data() {
    let dir = tempdir().unwrap();
    let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    let bucket = store.create_bucket("Inbox".to_string()).unwrap();
    let keep = store.create_prompt(&bucket.id, "keep me".to_string()).unwrap();
    let doomed = store.create_prompt(&bucket.id, "delete me".to_string()).unwrap();

    store.archive_prompt(&bucket.id, &doomed.id).unwrap();

    let prompts = store.list_prompts(&bucket.id).unwrap();
    let ids: Vec<&str> = prompts.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, vec![keep.id.as_str()]);

    // The prompt is hidden, not destroyed -- still present in the raw
    // bucket file on disk, just flagged archived.
    let raw = fs::read_to_string(
        dir.path().join("buckets").join(format!("{}.json", bucket.id)),
    )
    .unwrap();
    let parsed: Value = serde_json::from_str(&raw).unwrap();
    let doomed_json = parsed["prompts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == doomed.id)
        .expect("archived prompt should still exist in the bucket file");
    assert_eq!(doomed_json["archived"], true);
    assert_eq!(doomed_json["text"], "delete me");

    assert!(event_types(dir.path()).contains(&"PromptArchived".to_string()));
}

/// Ensure an archived prompt returns to its old place in the list when it
/// is restored.
#[test]
fn restore_prompt_brings_it_back_where_it_was() {
    let dir = tempdir().unwrap();
    let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    let bucket = store.create_bucket("Inbox".to_string()).unwrap();
    for text in ["one", "two", "three"] {
        store.create_prompt(&bucket.id, text.to_string()).unwrap();
    }
    let second = store.list_prompts(&bucket.id).unwrap()[1].id.clone();
    store.archive_prompt(&bucket.id, &second).unwrap();

    store.restore_prompt(&bucket.id, &second).unwrap();

    let prompts = store.list_prompts(&bucket.id).unwrap();
    let texts: Vec<&str> = prompts.iter().map(|p| p.text.as_str()).collect();
    assert_eq!(texts, vec!["one", "two", "three"]);
    assert_eq!(event_types(dir.path()).last().unwrap(), "PromptRestored");
}

#[test]
fn copy_prompt_appends_event_without_mutating_the_prompt() {
    let dir = tempdir().unwrap();
    let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    let bucket = store.create_bucket("Inbox".to_string()).unwrap();
    let prompt = store.create_prompt(&bucket.id, "copy me".to_string()).unwrap();

    store.record_prompt_copied(&bucket.id, &prompt.id).unwrap();

    let prompts = store.list_prompts(&bucket.id).unwrap();
    assert_eq!(prompts[0].text, prompt.text);
    assert_eq!(prompts[0].updated_at, prompt.updated_at);

    assert!(event_types(dir.path()).contains(&"PromptCopied".to_string()));
}

#[test]
fn last_active_bucket_round_trips_through_a_reload() {
    let dir = tempdir().unwrap();
    let bucket_id;
    {
        let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
        let bucket = store.create_bucket("Inbox".to_string()).unwrap();
        store.set_last_active_bucket(&bucket.id).unwrap();
        bucket_id = bucket.id;
    }

    let reopened = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    assert_eq!(reopened.get_last_active_bucket().unwrap(), Some(bucket_id));
}

/// Ensure a collapsed prompt is still collapsed after the bucket file is read
/// back, and that collapsing is view state: no new `updated_at`, no event.
#[test]
fn collapsed_prompts_stay_collapsed_after_a_reload_without_counting_as_an_edit() {
    let dir = tempdir().unwrap();
    let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    let bucket = store.create_bucket("Inbox".to_string()).unwrap();
    let first = store.create_prompt(&bucket.id, "one".to_string()).unwrap();
    let second = store.create_prompt(&bucket.id, "two".to_string()).unwrap();
    let events_before = event_types(dir.path());

    store
        .set_prompts_collapsed(&bucket.id, std::slice::from_ref(&first.id), true)
        .unwrap();

    let reopened = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    let prompts = reopened.list_prompts(&bucket.id).unwrap();
    assert!(prompts[0].collapsed);
    assert!(!prompts[1].collapsed);
    assert_eq!(prompts[0].updated_at, first.updated_at);
    assert_eq!(prompts[1].id, second.id);
    assert_eq!(event_types(dir.path()), events_before);
}

/// Ensure a bucket file from before `collapsed` existed loads, expanded.
#[test]
fn a_bucket_file_without_the_collapsed_field_loads_as_expanded() {
    let dir = tempdir().unwrap();
    let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    let bucket = store.create_bucket("Inbox".to_string()).unwrap();
    store.create_prompt(&bucket.id, "old".to_string()).unwrap();
    let path = dir.path().join("buckets").join(format!("{}.json", bucket.id));
    let mut file: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let removed = file["prompts"][0].as_object_mut().unwrap().remove("collapsed");
    assert!(removed.is_some(), "the fixture must have had the field");
    fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();

    let prompts = store.list_prompts(&bucket.id).unwrap();

    assert_eq!(prompts.len(), 1);
    assert!(!prompts[0].collapsed);
}

#[test]
fn a_missing_bucket_surfaces_a_store_error_not_a_panic() {
    let dir = tempdir().unwrap();
    let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();

    let result = store.list_prompts("does-not-exist");

    assert!(matches!(result, Err(StoreError::Io(_))));
}

#[test]
fn a_malformed_bucket_file_surfaces_a_store_error_not_a_panic() {
    let dir = tempdir().unwrap();
    let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    let bucket = store.create_bucket("Inbox".to_string()).unwrap();

    let bucket_file_path = dir.path().join("buckets").join(format!("{}.json", bucket.id));
    fs::write(&bucket_file_path, "{ not valid json").unwrap();

    let result = store.list_prompts(&bucket.id);

    assert!(matches!(result, Err(StoreError::Serde(_))));
}

/// Ensure a deleted bucket comes back with its prompts when it is restored,
/// and without the ones that were deleted before.
#[test]
fn restore_bucket_brings_back_its_prompts() {
    let dir = tempdir().unwrap();
    let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    let bucket = store.create_bucket("Inbox".to_string()).unwrap();
    store.create_prompt(&bucket.id, "keep me".to_string()).unwrap();
    let gone = store.create_prompt(&bucket.id, "gone before".to_string()).unwrap();
    store.archive_prompt(&bucket.id, &gone.id).unwrap();

    store.archive_bucket(&bucket.id).unwrap();
    assert!(store.list_buckets().unwrap().is_empty());
    store.restore_bucket(&bucket.id).unwrap();

    assert_eq!(store.list_buckets().unwrap()[0].id, bucket.id);
    let prompts = store.list_prompts(&bucket.id).unwrap();
    let texts: Vec<&str> = prompts.iter().map(|p| p.text.as_str()).collect();
    assert_eq!(texts, vec!["keep me"]);
}

/// Ensure quick capture stops going to a bucket once it is deleted, and only
/// then.
#[test]
fn archive_bucket_clears_it_as_the_capture_target() {
    let dir = tempdir().unwrap();
    let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    let target = store.create_bucket("Target".to_string()).unwrap();
    let other = store.create_bucket("Other".to_string()).unwrap();
    store.set_last_active_bucket(&target.id).unwrap();

    store.archive_bucket(&other.id).unwrap();
    assert_eq!(store.get_last_active_bucket().unwrap(), Some(target.id.clone()));

    store.archive_bucket(&target.id).unwrap();
    assert_eq!(store.get_last_active_bucket().unwrap(), None);
}

/// Ensure a renamed bucket keeps its prompts, and shows the new name after a
/// restart.
#[test]
fn rename_bucket_changes_only_the_name() {
    let dir = tempdir().unwrap();
    let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    let bucket = store.create_bucket("Tpyo".to_string()).unwrap();
    store.create_prompt(&bucket.id, "keep me".to_string()).unwrap();

    store.rename_bucket(&bucket.id, "Typo".to_string()).unwrap();

    let reopened = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    let buckets = reopened.list_buckets().unwrap();
    assert_eq!(buckets.len(), 1);
    assert_eq!((&buckets[0].id, buckets[0].name.as_str()), (&bucket.id, "Typo"));
    assert_eq!(reopened.list_prompts(&bucket.id).unwrap()[0].text, "keep me");
    assert_eq!(event_types(dir.path()).last().unwrap(), "BucketRenamed");
}

/// Marks a file as written by the next version of the format, with content
/// that this version can't read, and returns what is in it now.
fn write_newer_format(path: &Path) -> String {
    let content = r#"{ "schema_version": 2, "something": "new" }"#;
    fs::write(path, content).unwrap();
    content.to_string()
}

/// Ensure a workspace of a newer version is refused with the reason, and left
/// as it is.
#[test]
fn a_newer_workspace_is_refused_and_not_touched() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("workspace.json");
    let content = write_newer_format(&path);

    let result = WorkspaceStore::open(dir.path().to_path_buf());

    let Err(StoreError::Refused(reason)) = result else {
        panic!("the workspace was not refused");
    };
    assert!(reason.contains("newer version of promptpad"));
    assert_eq!(fs::read_to_string(&path).unwrap(), content);
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
}

/// Ensure a bucket that a newer version saved, while this one is running, is
/// refused and not overwritten.
#[test]
fn a_newer_bucket_is_refused_and_not_touched() {
    let dir = tempdir().unwrap();
    let store = WorkspaceStore::open(dir.path().to_path_buf()).unwrap();
    let bucket = store.create_bucket("Inbox".to_string()).unwrap();
    let path = dir.path().join("buckets").join(format!("{}.json", bucket.id));
    let content = write_newer_format(&path);

    let listed = store.list_buckets();
    let created = store.create_prompt(&bucket.id, "too old".to_string());

    assert!(matches!(listed, Err(StoreError::Refused(_))));
    assert!(matches!(created, Err(StoreError::Refused(_))));
    assert_eq!(fs::read_to_string(&path).unwrap(), content);
}
