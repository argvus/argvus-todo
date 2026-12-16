//! SQLite backups: creation, listing, verification and restoration.
//!
//! A backup is a complete, self-contained SQLite file made with `VACUUM INTO`,
//! which reads one consistent snapshot even while the other interface writes.
//! A restore never touches the live database until the backup has been
//! verified, copied, brought up to the current schema and verified again, and
//! a safety backup of the current data exists; the last step copies it in with
//! the SQLite online backup API, so connections that are open meanwhile see
//! the restored data. Backups are never deleted automatically.

use crate::paths::create_private_dir;
use crate::store::count;
use crate::store::storage_error;
use crate::{Error, Result, Store, migrations};
use chrono::{DateTime, Local, NaiveDateTime, TimeZone};
use rusqlite::{Connection, MAIN_DB, OpenFlags};
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Local time in file names: `2026-12-15_22-30-00`.
pub(crate) const FILE_TIMESTAMP: &str = "%Y-%m-%d_%H-%M-%S";

const FILE_PREFIX: &str = "argvus-todo-";
const DATABASE_EXTENSION: &str = "db";

/// Why a backup was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackupKind {
  /// Asked for by the user.
  Manual,
  /// The data as it was before a restore replaced it.
  BeforeRestore,
  /// The data as it was before a JSON import replaced it.
  BeforeImport,
}

impl BackupKind {
  /// What follows `argvus-todo-` in the file name.
  fn tag(self) -> &'static str {
    match self {
      Self::Manual => "",
      Self::BeforeRestore => "before-restore-",
      Self::BeforeImport => "before-import-",
    }
  }

  /// Whether ARGVUS TODO made it to protect data, not the user.
  pub fn is_safety(self) -> bool {
    self != Self::Manual
  }

  /// Key of the kind's label in the `todo` catalog.
  pub fn label_key(self) -> &'static str {
    match self {
      Self::Manual => "backup.kind_manual",
      Self::BeforeRestore => "backup.kind_before_restore",
      Self::BeforeImport => "backup.kind_before_import",
    }
  }
}

/// A file size for people: `812 B`, `4.0 KiB`, `1.2 MiB`.
pub fn human_size(bytes: u64) -> String {
  const UNITS: [&str; 3] = ["KiB", "MiB", "GiB"];
  if bytes < 1024 {
    return format!("{bytes} B");
  }
  // Display only: the precision lost converting to f64 does not show.
  let mut value = bytes as f64 / 1024.0;
  let mut unit = 0;
  while value >= 1024.0 && unit + 1 < UNITS.len() {
    value /= 1024.0;
    unit += 1;
  }
  format!("{value:.1} {}", UNITS[unit])
}

/// A backup file found in the backup directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupEntry {
  pub path: PathBuf,
  pub file_name: String,
  pub kind: BackupKind,
  /// From the file name, or the modification time when the name has none.
  pub created: DateTime<Local>,
  pub size: u64,
}

/// What a verified backup holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BackupReport {
  pub schema_version: i32,
  pub projects: usize,
  pub sections: usize,
  pub tasks: usize,
}

/// The result of a restore.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreOutcome {
  /// The data as it was before the restore.
  pub safety_backup: PathBuf,
  pub report: BackupReport,
}

impl Store {
  /// Writes a consistent copy of the database into `directory` and returns
  /// its path, such as `argvus-todo-2026-12-15_22-30-00.db`.
  pub fn create_backup(&self, directory: &Path, kind: BackupKind) -> Result<PathBuf> {
    create_private_dir(directory).map_err(|error| Error::io("create", directory, error))?;
    let stamp = Local::now().format(FILE_TIMESTAMP).to_string();
    let target = unique_path(
      directory,
      &format!("{FILE_PREFIX}{}{stamp}", kind.tag()),
      DATABASE_EXTENSION,
    );
    let staging = hidden_sibling(&target, "partial");
    remove_if_present(&staging)?;
    let result = (|| {
      self
        .connection
        .execute("VACUUM INTO ?1", [sqlite_file_name(&staging)?])?;
      use_rollback_journal(&staging)?;
      fs::set_permissions(&staging, fs::Permissions::from_mode(0o600))
        .map_err(|error| Error::io("protect", &staging, error))?;
      fs::rename(&staging, &target).map_err(|error| Error::io("rename", &staging, error))
    })();
    if result.is_err() {
      // Ours alone; a failed cleanup only leaves a hidden orphan.
      let _ = fs::remove_file(&staging);
    }
    result.map(|()| target)
  }

  /// Replaces every project, section and task with the contents of `backup`.
  ///
  /// The current data is saved first as a `before-restore` backup in
  /// `backups_directory`. An invalid or damaged backup changes nothing.
  pub fn restore_backup(
    &mut self,
    backup: &Path,
    backups_directory: &Path,
  ) -> Result<RestoreOutcome> {
    verify_backup(backup)?;
    let staging = self.staging_path("restore");
    remove_if_present(&staging)?;
    let result = self.restore_through(backup, &staging, backups_directory);
    if let Err(error) = remove_if_present(&staging) {
      log::warn!("{error}");
    }
    result
  }

  fn restore_through(
    &mut self,
    backup: &Path,
    staging: &Path,
    backups_directory: &Path,
  ) -> Result<RestoreOutcome> {
    let report = stage(backup, staging)?;
    let safety_backup = self.create_backup(backups_directory, BackupKind::BeforeRestore)?;
    self.load(staging)?;
    Ok(RestoreOutcome {
      safety_backup,
      report,
    })
  }

  /// Copies a staged database over this one with the SQLite online backup
  /// API.
  fn load(&mut self, staging: &Path) -> Result<()> {
    self
      .connection
      .restore(MAIN_DB, staging, None::<fn(rusqlite::backup::Progress)>)?;
    let _: String =
      self
        .connection
        .pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    Ok(())
  }

  /// A hidden working file next to the database.
  pub(crate) fn staging_path(&self, purpose: &str) -> PathBuf {
    hidden_sibling(self.path(), purpose)
  }
}

/// Whether [`Store::open`] failed because the file itself cannot be used, so
/// [`recover_database`] can replace it.
pub fn is_unreadable(error: &Error) -> bool {
  matches!(
    error,
    Error::Corrupted { .. } | Error::ForeignDatabase { .. }
  )
}

/// Restores `backup` when the database at `database` cannot be opened at all
/// (see [`is_unreadable`]), so no safety backup can be made of it.
///
/// Nothing is deleted: the unreadable file, with its `-wal` and `-shm`
/// companions, is renamed to `argvus-todo.db.damaged.<time>` next to it, and
/// the outcome's `safety_backup` names it. An invalid `backup` changes
/// nothing.
pub fn recover_database(database: &Path, backup: &Path) -> Result<RestoreOutcome> {
  verify_backup(backup)?;
  let stamp = Local::now().format(FILE_TIMESTAMP).to_string();
  let file_name = database
    .file_name()
    .map(|name| name.to_string_lossy().into_owned())
    .unwrap_or_default();
  let directory = database.parent().unwrap_or_else(|| Path::new("."));
  let set_aside = unique_path(directory, &format!("{file_name}.damaged"), &stamp);
  for suffix in ["-wal", "-shm", ""] {
    let from = with_suffix(database, suffix);
    if from.exists() {
      let to = with_suffix(&set_aside, suffix);
      fs::rename(&from, &to).map_err(|error| Error::io("rename", &from, error))?;
    }
  }
  let mut store = Store::open(database)?;
  let staging = store.staging_path("restore");
  remove_if_present(&staging)?;
  let result = stage(backup, &staging).and_then(|report| {
    store.load(&staging)?;
    Ok(report)
  });
  if let Err(error) = remove_if_present(&staging) {
    log::warn!("{error}");
  }
  Ok(RestoreOutcome {
    safety_backup: set_aside,
    report: result?,
  })
}

/// Copies `backup` to `staging`, brings it up to the current schema and
/// verifies the result.
fn stage(backup: &Path, staging: &Path) -> Result<BackupReport> {
  open_read_only(backup)?
    .execute("VACUUM INTO ?1", [sqlite_file_name(staging)?])
    .map_err(|error| storage_error(error, backup))?;
  {
    // Older backups gain the tables and columns of the current schema.
    let mut staged = Connection::open(staging)?;
    staged.pragma_update(None, "journal_mode", "DELETE")?;
    migrations::migrate(&mut staged, staging)?;
  }
  verify_backup(staging)
}

/// `path` with `suffix` appended to its file name.
fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
  let mut file = path.as_os_str().to_owned();
  file.push(suffix);
  PathBuf::from(file)
}

/// The backups in `directory`, newest first. A missing directory has none.
pub fn list_backups(directory: &Path) -> Result<Vec<BackupEntry>> {
  let entries = match fs::read_dir(directory) {
    Ok(entries) => entries,
    Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
    Err(error) => return Err(Error::io("read", directory, error)),
  };
  let mut backups = Vec::new();
  for entry in entries {
    let entry = entry.map_err(|error| Error::io("read", directory, error))?;
    let file_name = entry.file_name().to_string_lossy().into_owned();
    let Some((kind, named_time)) = parse_file_name(&file_name) else {
      continue;
    };
    let metadata = entry
      .metadata()
      .map_err(|error| Error::io("read", entry.path(), error))?;
    if !metadata.is_file() {
      continue;
    }
    let created = named_time
      .or_else(|| metadata.modified().ok().map(DateTime::<Local>::from))
      .unwrap_or_else(Local::now);
    backups.push(BackupEntry {
      path: entry.path(),
      file_name,
      kind,
      created,
      size: metadata.len(),
    });
  }
  backups.sort_by(|first, second| {
    second
      .created
      .cmp(&first.created)
      .then_with(|| second.file_name.cmp(&first.file_name))
  });
  Ok(backups)
}

/// Checks that `path` is a complete, undamaged ARGVUS TODO database this
/// release can read, and counts what it holds.
pub fn verify_backup(path: &Path) -> Result<BackupReport> {
  let metadata = fs::metadata(path).map_err(|error| Error::io("read", path, error))?;
  if !metadata.is_file() {
    return Err(Error::io(
      "read",
      path,
      io::Error::new(io::ErrorKind::InvalidInput, "not a file"),
    ));
  }
  let connection = open_read_only(path)?;
  inspect(&connection, path).map_err(|error| match error {
    Error::Database(error) => storage_error(error, path),
    other => other,
  })
}

fn inspect(connection: &Connection, path: &Path) -> Result<BackupReport> {
  let schema_version = migrations::check_identity(connection, path)?;
  if schema_version == 0 {
    // An empty SQLite file is not a backup of anything.
    return Err(Error::ForeignDatabase {
      path: path.to_owned(),
    });
  }
  let integrity: String = connection.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
  if integrity != "ok" {
    return Err(Error::Corrupted {
      path: path.to_owned(),
      detail: integrity,
    });
  }
  let broken_references = connection
    .prepare("PRAGMA foreign_key_check")?
    .query_map([], |_| Ok(()))?
    .count();
  if broken_references > 0 {
    return Err(Error::Corrupted {
      path: path.to_owned(),
      detail: format!("{broken_references} rows point to missing parents"),
    });
  }
  let mut counts = [0; migrations::TABLES.len()];
  for (rows, table) in counts.iter_mut().zip(migrations::TABLES) {
    *rows = connection
      .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
        count(row, 0)
      })
      .map_err(|error| Error::Corrupted {
        path: path.to_owned(),
        detail: error.to_string(),
      })?;
  }
  let [projects, sections, tasks] = counts;
  Ok(BackupReport {
    schema_version,
    projects,
    sections,
    tasks,
  })
}

/// Opens a file for reading without writing anything next to it: the
/// `immutable` URI parameter keeps SQLite from creating `-wal` or `-shm`
/// files, so a backup on read-only media or in someone else's folder can be
/// checked.
fn open_read_only(path: &Path) -> Result<Connection> {
  let flags =
    OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_URI | OpenFlags::SQLITE_OPEN_NO_MUTEX;
  Connection::open_with_flags(format!("{}?mode=ro&immutable=1", file_uri(path)), flags)
    .map_err(|error| storage_error(error, path))
}

/// `file:` URI of an absolute or relative path, with every byte outside the
/// unreserved set percent-encoded.
fn file_uri(path: &Path) -> String {
  let mut uri = String::from("file:");
  for &byte in path.as_os_str().as_bytes() {
    if byte.is_ascii_alphanumeric() || b"-._~/".contains(&byte) {
      uri.push(char::from(byte));
    } else {
      uri.push_str(&format!("%{byte:02X}"));
    }
  }
  uri
}

/// `VACUUM INTO` keeps the WAL journal mode of the source; a backup is a
/// single file, so it is switched to the rollback journal.
fn use_rollback_journal(path: &Path) -> Result<()> {
  let connection = Connection::open(path)?;
  let _: String =
    connection.pragma_update_and_check(None, "journal_mode", "DELETE", |row| row.get(0))?;
  Ok(())
}

/// SQLite takes file names as text.
fn sqlite_file_name(path: &Path) -> Result<&str> {
  path.to_str().ok_or_else(|| Error::PathEncoding {
    path: path.to_owned(),
  })
}

/// `<directory>/<stem>.<extension>`, or `<stem>-2.<extension>` and so on when
/// that file exists (two backups in the same second).
pub(crate) fn unique_path(directory: &Path, stem: &str, extension: &str) -> PathBuf {
  let mut candidate = directory.join(format!("{stem}.{extension}"));
  let mut counter = 2;
  while candidate.exists() {
    candidate = directory.join(format!("{stem}-{counter}.{extension}"));
    counter += 1;
  }
  candidate
}

/// `.<file name>.<purpose>-<pid>` in the same directory.
fn hidden_sibling(path: &Path, purpose: &str) -> PathBuf {
  let file_name = path
    .file_name()
    .map(|name| name.to_string_lossy().into_owned())
    .unwrap_or_default();
  path.with_file_name(format!(".{file_name}.{purpose}-{}", std::process::id()))
}

fn remove_if_present(path: &Path) -> Result<()> {
  match fs::remove_file(path) {
    Ok(()) => Ok(()),
    Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
    Err(error) => Err(Error::io("remove", path, error)),
  }
}

/// The kind and the time of a backup file name, or `None` when the file is
/// not an ARGVUS TODO backup. The time is `None` when the name was changed.
fn parse_file_name(file_name: &str) -> Option<(BackupKind, Option<DateTime<Local>>)> {
  let stem = file_name
    .strip_prefix(FILE_PREFIX)?
    .strip_suffix(&format!(".{DATABASE_EXTENSION}"))?;
  let (kind, rest) = [BackupKind::BeforeRestore, BackupKind::BeforeImport]
    .into_iter()
    .find_map(|kind| stem.strip_prefix(kind.tag()).map(|rest| (kind, rest)))
    .unwrap_or((BackupKind::Manual, stem));
  let time = rest
    .get(..19)
    .and_then(|stamp| NaiveDateTime::parse_from_str(stamp, FILE_TIMESTAMP).ok())
    .and_then(|stamp| Local.from_local_datetime(&stamp).earliest());
  Some((kind, time))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_the_kind_and_time_of_backup_names() {
    let (kind, time) = parse_file_name("argvus-todo-2026-12-15_22-30-00.db").expect("backup");
    assert_eq!(kind, BackupKind::Manual);
    assert_eq!(
      time.map(|time| time.format(FILE_TIMESTAMP).to_string()),
      Some("2026-12-15_22-30-00".to_owned())
    );
    let (kind, _) =
      parse_file_name("argvus-todo-before-restore-2026-12-15_22-30-00-2.db").expect("backup");
    assert_eq!(kind, BackupKind::BeforeRestore);
    let (kind, time) = parse_file_name("argvus-todo-renamed.db").expect("backup");
    assert_eq!((kind, time), (BackupKind::Manual, None));
    assert_eq!(parse_file_name("notes.db"), None);
    assert_eq!(
      parse_file_name("argvus-todo-2026-12-15_22-30-00.json"),
      None
    );
  }

  #[test]
  fn sizes_read_in_binary_units() {
    assert_eq!(human_size(812), "812 B");
    assert_eq!(human_size(4096), "4.0 KiB");
    assert_eq!(human_size(5 * 1024 * 1024 + 300 * 1024), "5.3 MiB");
  }

  #[test]
  fn encodes_unsafe_bytes_in_file_uris() {
    assert_eq!(
      file_uri(Path::new("/tmp/my backup?#%.db")),
      "file:/tmp/my%20backup%3F%23%25.db"
    );
  }

  #[test]
  fn a_second_name_in_the_same_second_gets_a_counter() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let first = unique_path(directory.path(), "argvus-todo-x", "db");
    fs::write(&first, b"").expect("write");
    let second = unique_path(directory.path(), "argvus-todo-x", "db");
    assert_eq!(
      second.file_name().and_then(|name| name.to_str()),
      Some("argvus-todo-x-2.db")
    );
  }
}
