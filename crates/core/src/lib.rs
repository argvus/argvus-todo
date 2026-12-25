//! Shared core of ARGVUS TODO.
//!
//! Owns everything both interfaces need: the project → section → task model,
//! its rules (validation, ordering, reversible completion, cascading deletion),
//! the SQLite storage with its migrations, backups, restoration, JSON export and
//! import, the XDG locations, the configuration file and the translated texts.
//! The GTK window and the terminal interface only call this crate; neither keeps
//! a model or a rule of its own.

pub mod atomic;
pub mod backup;
pub mod board;
pub mod config;
pub mod desktop;
pub mod error;
pub mod export;
pub mod markdown;
mod migrations;
pub mod model;
pub mod paths;
pub mod prompts;
pub mod search;
mod store;
pub mod texts;
mod time;
pub mod validate;

pub use error::{Error, Result};
pub use model::{
  Counts, DeletionImpact, Destination, Direction, Project, ProjectId, ProjectSummary, ProjectView,
  Section, SectionId, SectionView, Task, TaskId,
};
pub use store::Store;

/// Application ID of the GTK window and the desktop entry.
pub const APPLICATION_ID: &str = "org.argvus.Todo";

/// i18n domain: the catalogs are `<locale>/todo.json`.
pub const I18N_DOMAIN: &str = "todo";

/// Version of this build, shown by `--version` and written into JSON exports.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
