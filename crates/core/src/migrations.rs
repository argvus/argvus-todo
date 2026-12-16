//! Schema versions of the database.
//!
//! `PRAGMA application_id` marks a file as an ARGVUS TODO database, and
//! `PRAGMA user_version` holds the number of migrations applied. Migrations
//! only move forward: version N runs `MIGRATIONS[N..]` in one transaction, so a
//! backup made by an older release is brought up to date before it is used.
//! A database written by a newer release is refused rather than guessed at.

use crate::{Error, Result};
use rusqlite::{Connection, TransactionBehavior};
use std::path::Path;

/// "ATOD" in ASCII.
pub(crate) const APPLICATION_ID: i32 = 0x4154_4F44;

/// The schema version this build writes: one per migration.
pub(crate) const SCHEMA_VERSION: i32 = MIGRATIONS.len() as i32;

/// The tables read by every schema version, checked when a backup is verified.
pub(crate) const TABLES: [&str; 3] = ["projects", "sections", "tasks"];

const MIGRATIONS: &[&str] = &[SCHEMA_V1, SCHEMA_V2];

/// Projects, sections and tasks. Timestamps are RFC 3339 UTC text; a task is
/// completed exactly when `completed_at` is set. Deleting a parent deletes its
/// children.
const SCHEMA_V1: &str = "
CREATE TABLE projects (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL CHECK (length(trim(name)) > 0),
  position INTEGER NOT NULL CHECK (position >= 0),
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
) STRICT;

CREATE TABLE sections (
  id TEXT PRIMARY KEY NOT NULL,
  project_id TEXT NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
  name TEXT NOT NULL CHECK (length(trim(name)) > 0),
  position INTEGER NOT NULL CHECK (position >= 0),
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
) STRICT;

CREATE TABLE tasks (
  id TEXT PRIMARY KEY NOT NULL,
  section_id TEXT NOT NULL REFERENCES sections (id) ON DELETE CASCADE,
  title TEXT NOT NULL CHECK (length(trim(title)) > 0),
  description TEXT,
  completed_at TEXT,
  position INTEGER NOT NULL CHECK (position >= 0),
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
) STRICT;

CREATE INDEX sections_by_project ON sections (project_id, position);
CREATE INDEX tasks_by_section ON tasks (section_id, position);
";

/// Whether a section shows only its header. It is how the section is shown,
/// not what it holds, so changing it leaves `updated_at` alone.
const SCHEMA_V2: &str = "
ALTER TABLE sections
  ADD COLUMN collapsed INTEGER NOT NULL DEFAULT 0 CHECK (collapsed IN (0, 1));
";

/// Brings the database at `path` up to [`SCHEMA_VERSION`].
pub(crate) fn migrate(connection: &mut Connection, path: &Path) -> Result<()> {
  let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
  let version = check_identity(&transaction, path)?;
  if version == SCHEMA_VERSION {
    // Nothing to write: a commit here would tell every other open
    // connection that the data changed.
    return Ok(());
  }
  let applied = usize::try_from(version).unwrap_or_default();
  for migration in &MIGRATIONS[applied..] {
    transaction.execute_batch(migration)?;
  }
  transaction.pragma_update(None, "application_id", APPLICATION_ID)?;
  transaction.pragma_update(None, "user_version", SCHEMA_VERSION)?;
  transaction.commit()?;
  Ok(())
}

/// Returns the schema version of an ARGVUS TODO database, 0 for an empty one.
/// Refuses a file of another application and one from a newer release.
pub(crate) fn check_identity(connection: &Connection, path: &Path) -> Result<i32> {
  let application_id: i32 =
    connection.pragma_query_value(None, "application_id", |row| row.get(0))?;
  let version: i32 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
  if version > SCHEMA_VERSION {
    return Err(Error::NewerSchema {
      found: version,
      supported: SCHEMA_VERSION,
    });
  }
  let is_ours = application_id == APPLICATION_ID && version >= 1;
  let is_empty = application_id == 0 && version == 0 && !has_tables(connection)?;
  if is_ours || is_empty {
    Ok(version)
  } else {
    Err(Error::ForeignDatabase {
      path: path.to_owned(),
    })
  }
}

fn has_tables(connection: &Connection) -> Result<bool> {
  let tables: i64 = connection.query_row(
    "SELECT count(*) FROM sqlite_schema WHERE type = 'table'",
    [],
    |row| row.get(0),
  )?;
  Ok(tables > 0)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn an_empty_database_reaches_the_current_version() {
    let mut connection = Connection::open_in_memory().expect("database");
    migrate(&mut connection, Path::new(":memory:")).expect("migrate");
    assert_eq!(
      check_identity(&connection, Path::new(":memory:")).expect("identity"),
      SCHEMA_VERSION
    );
    for table in TABLES {
      let exists: i64 = connection
        .query_row(
          "SELECT count(*) FROM sqlite_schema WHERE type = 'table' AND name = ?1",
          [table],
          |row| row.get(0),
        )
        .expect("query");
      assert_eq!(exists, 1, "{table}");
    }
  }

  #[test]
  fn a_first_release_database_keeps_its_data() {
    let mut connection = Connection::open_in_memory().expect("database");
    connection.execute_batch(SCHEMA_V1).expect("first schema");
    connection
      .execute_batch(
        "INSERT INTO projects VALUES ('p', 'ARGVUS', 0, 't', 't');
         INSERT INTO sections VALUES ('s', 'p', 'Development', 0, 't', 't');",
      )
      .expect("data");
    connection
      .pragma_update(None, "application_id", APPLICATION_ID)
      .expect("id");
    connection
      .pragma_update(None, "user_version", 1)
      .expect("version");
    migrate(&mut connection, Path::new(":memory:")).expect("migrate");
    let (name, collapsed): (String, bool) = connection
      .query_row("SELECT name, collapsed FROM sections", [], |row| {
        Ok((row.get(0)?, row.get(1)?))
      })
      .expect("section");
    assert_eq!((name.as_str(), collapsed), ("Development", false));
    assert!(
      connection
        .execute("UPDATE sections SET collapsed = 2", [])
        .is_err(),
      "only 0 or 1"
    );
  }

  #[test]
  fn migrating_twice_changes_nothing() {
    let mut connection = Connection::open_in_memory().expect("database");
    migrate(&mut connection, Path::new(":memory:")).expect("first");
    migrate(&mut connection, Path::new(":memory:")).expect("second");
    let version: i32 = connection
      .pragma_query_value(None, "user_version", |row| row.get(0))
      .expect("version");
    assert_eq!(version, SCHEMA_VERSION);
  }

  #[test]
  fn refuses_a_database_of_another_application() {
    let mut connection = Connection::open_in_memory().expect("database");
    connection
      .execute_batch("CREATE TABLE notes (body TEXT);")
      .expect("foreign table");
    assert!(matches!(
      migrate(&mut connection, Path::new("notes.db")),
      Err(Error::ForeignDatabase { .. })
    ));
  }

  #[test]
  fn refuses_a_database_from_a_newer_release() {
    let mut connection = Connection::open_in_memory().expect("database");
    migrate(&mut connection, Path::new(":memory:")).expect("migrate");
    connection
      .pragma_update(None, "user_version", SCHEMA_VERSION + 1)
      .expect("future version");
    assert!(matches!(
      migrate(&mut connection, Path::new(":memory:")),
      Err(Error::NewerSchema { .. })
    ));
  }
}
