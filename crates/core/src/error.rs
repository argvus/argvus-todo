//! Errors of the core, each with the i18n key of the message users see.

use crate::paths::PathsError;
use crate::validate::ValidationError;
use std::io;
use std::path::PathBuf;

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// The record a lookup or a change did not find.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entity {
  Project,
  Section,
  Task,
}

/// Why a JSON file cannot be imported.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ImportProblem {
  #[error("the file is not valid JSON: {0}")]
  NotJson(String),
  #[error("the file is not an ARGVUS TODO export (format {0:?})")]
  WrongFormat(String),
  #[error("export version {found} is not supported (this version reads up to {supported})")]
  UnsupportedVersion { found: u32, supported: u32 },
  #[error("the identifier {0} appears more than once")]
  DuplicateId(String),
  #[error("task {0} has `completed` and `completed_at` out of step")]
  CompletionMismatch(String),
  #[error("{id}: {problem}")]
  InvalidText {
    id: String,
    problem: ValidationError,
  },
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
  #[error("database error: {0}")]
  Database(#[from] rusqlite::Error),
  #[error("cannot {operation} {}: {source}", path.display())]
  Io {
    operation: &'static str,
    path: PathBuf,
    source: io::Error,
  },
  #[error(transparent)]
  Paths(#[from] PathsError),
  #[error(transparent)]
  Invalid(#[from] ValidationError),
  #[error("{0:?} not found")]
  NotFound(Entity),
  #[error(
    "the database uses schema version {found}, newer than this version of ARGVUS TODO supports ({supported})"
  )]
  NewerSchema { found: i32, supported: i32 },
  #[error("{} is not an ARGVUS TODO database", path.display())]
  ForeignDatabase { path: PathBuf },
  #[error("{} is damaged: {detail}", path.display())]
  Corrupted { path: PathBuf, detail: String },
  #[error("{} cannot be imported: {problem}", path.display())]
  InvalidExport {
    path: PathBuf,
    problem: ImportProblem,
  },
  #[error("{} is not a valid configuration file: {detail}", path.display())]
  Config { path: PathBuf, detail: String },
  #[error("{} is not valid UTF-8, which SQLite needs for a file name", path.display())]
  PathEncoding { path: PathBuf },
  #[error("argvus config refused the interface preference: {detail}")]
  Desktop { detail: String },
}

impl Error {
  pub(crate) fn io(operation: &'static str, path: impl Into<PathBuf>, source: io::Error) -> Self {
    Self::Io {
      operation,
      path: path.into(),
      source,
    }
  }

  /// Key in the `todo` catalog of the message shown to users. The details
  /// (`Display`) go below it.
  pub fn message_key(&self) -> &'static str {
    match self {
      Self::Database(_) => "error.database",
      Self::Io { .. } => "error.io",
      Self::Paths(_) => "error.home",
      Self::Invalid(ValidationError::Empty(_)) => "error.text_empty",
      Self::Invalid(ValidationError::TooLong { .. }) => "error.text_too_long",
      Self::Invalid(ValidationError::ControlCharacter(_)) => "error.text_control",
      Self::NotFound(_) => "error.not_found",
      Self::NewerSchema { .. } => "error.newer_schema",
      Self::ForeignDatabase { .. } => "error.foreign_database",
      Self::Corrupted { .. } => "error.corrupted",
      Self::InvalidExport { problem, .. } => match problem {
        ImportProblem::NotJson(_) => "error.export_not_json",
        ImportProblem::WrongFormat(_) => "error.export_format",
        ImportProblem::UnsupportedVersion { .. } => "error.export_version",
        ImportProblem::DuplicateId(_) => "error.export_duplicate_id",
        ImportProblem::CompletionMismatch(_) | ImportProblem::InvalidText { .. } => {
          "error.export_inconsistent"
        }
      },
      Self::Config { .. } => "error.config",
      Self::PathEncoding { .. } => "error.path_encoding",
      Self::Desktop { .. } => "error.desktop_preference",
    }
  }
}
