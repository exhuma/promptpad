//! Plain Rust domain logic for promptpad: data model, on-disk storage, and
//! fractional-index ordering math. Zero Tauri imports, so it is
//! independently unit-testable against a real filesystem without any GUI
//! toolkit dependencies.

pub mod events;
pub mod ids;
pub mod model;
pub mod position;
pub mod relocate;
pub mod settings;
pub mod store;
pub mod update;

pub use model::{Bucket, BucketFile, Prompt, PromptEvent, WorkspaceMeta};
pub use relocate::{prepare_folder, Arrival};
pub use settings::Settings;
pub use store::{StoreError, WorkspaceStore};
