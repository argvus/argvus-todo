//! Locations of ARGVUS TODO.
//!
//! Everything lives in one directory under the `argvus` XDG configuration
//! directory, so a dotfiles or rice backup that copies `~/.config/argvus`
//! carries the tasks along:
//!
//! ```text
//! $XDG_CONFIG_HOME/argvus/todo/
//! ├── config.toml
//! ├── data/argvus-todo.db
//! ├── backups/sqlite/
//! ├── backups/json/
//! └── exports/
//! ```

use std::env;
use std::fs::DirBuilder;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

/// Directory name of ARGVUS TODO inside the `argvus` XDG directory.
const APPLICATION_DIRECTORY: &str = "todo";

/// File name of the database inside `data/`.
pub const DATABASE_FILE: &str = "argvus-todo.db";

/// Permission bits of the directories created for the user's data.
const PRIVATE_DIRECTORY_MODE: u32 = 0o700;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PathsError {
  #[error("HOME is not set to an absolute path")]
  MissingHome,
}

/// Resolved locations for the current user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
  root: PathBuf,
}

impl Paths {
  /// Reads `HOME` and `XDG_CONFIG_HOME`.
  pub fn from_environment() -> Result<Self, PathsError> {
    Self::from_values(
      env::var_os("HOME").map(PathBuf::from),
      env::var_os("XDG_CONFIG_HOME").map(PathBuf::from),
    )
  }

  /// Resolves the locations from explicit values. A relative
  /// `XDG_CONFIG_HOME` is ignored, as the XDG Base Directory specification
  /// requires.
  pub fn from_values(
    home: Option<PathBuf>,
    config_home: Option<PathBuf>,
  ) -> Result<Self, PathsError> {
    let config_home = match config_home.filter(|path| path.is_absolute()) {
      Some(path) => path,
      None => home
        .filter(|home| home.is_absolute())
        .ok_or(PathsError::MissingHome)?
        .join(".config"),
    };
    Ok(Self::at(
      config_home.join("argvus").join(APPLICATION_DIRECTORY),
    ))
  }

  /// Locations under an explicit root directory.
  pub fn at(root: impl Into<PathBuf>) -> Self {
    Self { root: root.into() }
  }

  /// `…/argvus/todo`.
  pub fn root(&self) -> &Path {
    &self.root
  }

  pub fn config_file(&self) -> PathBuf {
    self.root.join("config.toml")
  }

  pub fn data_dir(&self) -> PathBuf {
    self.root.join("data")
  }

  pub fn database(&self) -> PathBuf {
    self.data_dir().join(DATABASE_FILE)
  }

  pub fn sqlite_backups_dir(&self) -> PathBuf {
    self.root.join("backups").join("sqlite")
  }

  pub fn json_backups_dir(&self) -> PathBuf {
    self.root.join("backups").join("json")
  }

  /// Suggested folder for JSON exports to a place the user picks.
  pub fn exports_dir(&self) -> PathBuf {
    self.root.join("exports")
  }

  /// Creates every directory, readable by the user alone.
  pub fn create_directories(&self) -> io::Result<()> {
    for directory in [
      self.data_dir(),
      self.sqlite_backups_dir(),
      self.json_backups_dir(),
      self.exports_dir(),
    ] {
      create_private_dir(&directory)?;
    }
    Ok(())
  }
}

/// A path typed by the user: trimmed, with a leading `~/` replaced by the
/// home directory. `None` for an empty text.
pub fn expand_user_path(text: &str, home: Option<&Path>) -> Option<PathBuf> {
  let text = text.trim();
  if text.is_empty() {
    return None;
  }
  match (text.strip_prefix("~/"), home) {
    (Some(rest), Some(home)) => Some(home.join(rest)),
    _ if text == "~" => home.map(Path::to_path_buf),
    _ => Some(PathBuf::from(text)),
  }
}

/// The home directory from `HOME`, when it is absolute.
pub fn home_dir() -> Option<PathBuf> {
  env::var_os("HOME")
    .map(PathBuf::from)
    .filter(|home| home.is_absolute())
}

/// Creates `directory` and its missing parents with mode 0700.
pub(crate) fn create_private_dir(directory: &Path) -> io::Result<()> {
  DirBuilder::new()
    .recursive(true)
    .mode(PRIVATE_DIRECTORY_MODE)
    .create(directory)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn follows_an_absolute_xdg_config_home() {
    let paths =
      Paths::from_values(Some("/home/user".into()), Some("/xdg/config".into())).expect("paths");
    assert_eq!(paths.root(), Path::new("/xdg/config/argvus/todo"));
    assert_eq!(
      paths.database(),
      PathBuf::from("/xdg/config/argvus/todo/data/argvus-todo.db")
    );
    assert_eq!(
      paths.sqlite_backups_dir(),
      PathBuf::from("/xdg/config/argvus/todo/backups/sqlite")
    );
    assert_eq!(
      paths.json_backups_dir(),
      PathBuf::from("/xdg/config/argvus/todo/backups/json")
    );
    assert_eq!(
      paths.config_file(),
      PathBuf::from("/xdg/config/argvus/todo/config.toml")
    );
  }

  #[test]
  fn falls_back_to_home_when_xdg_config_home_is_relative() {
    let paths =
      Paths::from_values(Some("/home/user".into()), Some("relative".into())).expect("paths");
    assert_eq!(paths.root(), Path::new("/home/user/.config/argvus/todo"));
  }

  #[test]
  fn needs_an_absolute_home_without_xdg_config_home() {
    assert_eq!(Paths::from_values(None, None), Err(PathsError::MissingHome));
    assert_eq!(
      Paths::from_values(Some("home".into()), None),
      Err(PathsError::MissingHome)
    );
  }

  #[test]
  fn expands_the_home_directory_in_typed_paths() {
    let home = Path::new("/home/user");
    assert_eq!(
      expand_user_path(" ~/exports/todo.json ", Some(home)),
      Some(PathBuf::from("/home/user/exports/todo.json"))
    );
    assert_eq!(
      expand_user_path("/srv/todo.json", Some(home)),
      Some(PathBuf::from("/srv/todo.json"))
    );
    assert_eq!(expand_user_path("   ", Some(home)), None);
  }

  #[test]
  fn creates_private_directories() {
    use std::os::unix::fs::PermissionsExt;
    let directory = tempfile::tempdir().expect("temporary directory");
    let paths = Paths::at(directory.path().join("todo"));
    paths.create_directories().expect("directories");
    for created in [
      paths.data_dir(),
      paths.sqlite_backups_dir(),
      paths.exports_dir(),
    ] {
      let mode = std::fs::metadata(&created)
        .expect("metadata")
        .permissions()
        .mode();
      assert_eq!(mode & 0o777, 0o700, "{}", created.display());
    }
  }
}
