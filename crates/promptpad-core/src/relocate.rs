//! Prepares another folder to become the workspace. The old folder is only
//! ever read, so whatever goes wrong, the user's data is still there.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::store::{StoreError, WorkspaceStore, WORKSPACE_FILE};

/// What the new folder contains now.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Arrival {
    /// A verified copy of the current workspace.
    Copied,
    /// The workspace that was already in there. Nothing was copied.
    Opened,
    /// Nothing yet, since there is no current workspace to copy.
    Empty,
}

/// Makes `to` ready to be opened as the workspace. *from* is the current
/// one, if it is available.
pub fn prepare_folder(from: Option<&Path>, to: &Path) -> Result<Arrival, StoreError> {
    let to = to.canonicalize()?;
    let from = from.map(Path::canonicalize).transpose()?;

    if let Some(from) = &from {
        if to == *from {
            return Err(refused("your data is already in this folder"));
        }
        if to.starts_with(from) {
            return Err(refused("this folder is inside the current one"));
        }
    }
    if WorkspaceStore::exists(&to) {
        return Ok(Arrival::Opened);
    }
    if has_visible_entries(&to)? {
        return Err(refused("this folder contains other files, choose an empty one"));
    }
    let Some(from) = from else {
        return Ok(Arrival::Empty);
    };

    let mut created = Vec::new();
    if let Err(err) = copy_workspace(&from, &to, &mut created) {
        remove_created(&created);
        return Err(err);
    }
    Ok(Arrival::Copied)
}

fn refused(reason: &str) -> StoreError {
    StoreError::Refused(reason.to_string())
}

/// Hidden entries don't count: file systems and sync tools put their own
/// into folders that are empty to the user.
fn has_visible_entries(dir: &Path) -> Result<bool, StoreError> {
    for entry in fs::read_dir(dir)? {
        if !entry?.file_name().to_string_lossy().starts_with('.') {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Adds everything it creates to *created*, also if it fails half-way.
fn copy_workspace(from: &Path, to: &Path, created: &mut Vec<PathBuf>) -> Result<(), StoreError> {
    copy_tree(from, to, created)?;
    // This file makes a folder a workspace. It goes last, so an interrupted
    // copy is never taken for one.
    copy_file(&from.join(WORKSPACE_FILE), &to.join(WORKSPACE_FILE), created)
}

fn copy_tree(from: &Path, to: &Path, created: &mut Vec<PathBuf>) -> Result<(), StoreError> {
    for entry in fs::read_dir(from)? {
        let source = entry?.path();
        let Some(name) = source.file_name() else {
            continue;
        };
        let target = to.join(name);
        if source.is_dir() {
            if !target.exists() {
                fs::create_dir(&target)?;
                created.push(target.clone());
            }
            copy_tree(&source, &target, created)?;
        } else if name != WORKSPACE_FILE {
            copy_file(&source, &target, created)?;
        }
    }
    Ok(())
}

fn copy_file(source: &Path, target: &Path, created: &mut Vec<PathBuf>) -> Result<(), StoreError> {
    if target.exists() {
        return Err(refused(&format!("{} already exists", target.display())));
    }
    created.push(target.to_path_buf());
    fs::copy(source, target)?;
    if fs::read(source)? != fs::read(target)? {
        return Err(refused(&format!("{} was not copied correctly", source.display())));
    }
    Ok(())
}

/// Newest first, so a folder is empty by the time it is removed.
fn remove_created(created: &[PathBuf]) {
    for path in created.iter().rev() {
        let _ = if path.is_dir() { fs::remove_dir(path) } else { fs::remove_file(path) };
    }
}
