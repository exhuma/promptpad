//! Tests for the settings file and for moving the workspace, against real
//! temporary folders.

use std::fs;

use promptpad_core::{prepare_folder, Arrival, Settings, WorkspaceStore};
use tempfile::tempdir;

/// Ensure a shortcut that was switched off stays off, while one that the
/// file does not mention gets its default.
#[test]
fn settings_tell_switched_off_from_missing() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("settings.json");
    assert_eq!(Settings::load(&path).unwrap(), Settings::default());

    fs::write(&path, r#"{"capture_shortcut": null}"#).unwrap();
    let loaded = Settings::load(&path).unwrap();

    assert_eq!(loaded.capture_shortcut, None);
    assert_eq!(loaded.main_window_shortcut, Settings::default().main_window_shortcut);
    assert!(loaded.check_for_updates);
    loaded.save(&path).unwrap();
    assert_eq!(Settings::load(&path).unwrap(), loaded);
}

/// Ensure a settings file that can't be read is reported, not replaced by
/// the defaults without a word.
#[test]
fn broken_settings_are_an_error() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("settings.json");
    fs::write(&path, "{ oops").unwrap();

    assert!(Settings::load(&path).is_err());
}

/// Ensure an empty folder gets all the data and the old one keeps it. A
/// hidden file, for example of a sync tool, does not make a folder "used".
#[test]
fn an_empty_folder_gets_a_copy() {
    let dir = tempdir().unwrap();
    let (old, new) = (dir.path().join("old"), dir.path().join("new"));
    let store = WorkspaceStore::open(old.clone()).unwrap();
    let bucket = store.create_bucket("Inbox".to_string()).unwrap();
    store.create_prompt(&bucket.id, "keep me".to_string()).unwrap();
    store.set_last_active_bucket(&bucket.id).unwrap();
    fs::create_dir(&new).unwrap();
    fs::write(new.join(".stfolder"), "").unwrap();

    assert_eq!(prepare_folder(Some(&old), &new).unwrap(), Arrival::Copied);

    for root in [old, new] {
        let copy = WorkspaceStore::open(root).unwrap();
        assert_eq!(copy.list_prompts(&bucket.id).unwrap()[0].text, "keep me");
        assert_eq!(copy.get_last_active_bucket().unwrap(), Some(bucket.id.clone()));
    }
}

/// Ensure a folder with other data in it is opened and not overwritten.
#[test]
fn an_existing_workspace_is_left_as_it_is() {
    let dir = tempdir().unwrap();
    let (old, new) = (dir.path().join("old"), dir.path().join("new"));
    WorkspaceStore::open(old.clone()).unwrap().create_bucket("Old".to_string()).unwrap();
    WorkspaceStore::open(new.clone()).unwrap().create_bucket("New".to_string()).unwrap();

    assert_eq!(prepare_folder(Some(&old), &new).unwrap(), Arrival::Opened);

    let buckets = WorkspaceStore::open(new).unwrap().list_buckets().unwrap();
    assert_eq!(buckets.iter().map(|b| b.name.as_str()).collect::<Vec<_>>(), ["New"]);
}

/// Ensure we refuse folders in which the data would get mixed up.
#[test]
fn unsuitable_folders_are_refused() {
    let dir = tempdir().unwrap();
    let (old, used) = (dir.path().join("old"), dir.path().join("used"));
    WorkspaceStore::open(old.clone()).unwrap();
    fs::create_dir(&used).unwrap();
    fs::create_dir(old.join("nested")).unwrap();
    fs::write(used.join("holiday.jpg"), "").unwrap();

    assert!(prepare_folder(Some(&old), &old).is_err());
    assert!(prepare_folder(Some(&old), &old.join("nested")).is_err());
    assert!(prepare_folder(Some(&old), &used).is_err());
    assert_eq!(fs::read_dir(&used).unwrap().count(), 1);
}

/// Ensure a failed copy leaves nothing behind, so the user can try again.
#[test]
fn a_failed_copy_is_cleaned_up() {
    let dir = tempdir().unwrap();
    let (old, new) = (dir.path().join("old"), dir.path().join("new"));
    WorkspaceStore::open(old.clone()).unwrap().create_bucket("Inbox".to_string()).unwrap();
    fs::create_dir(&new).unwrap();
    // The marker file is copied last, so everything else is there by then.
    fs::remove_file(old.join("workspace.json")).unwrap();

    assert!(prepare_folder(Some(&old), &new).is_err());

    assert_eq!(fs::read_dir(&new).unwrap().count(), 0);
}
