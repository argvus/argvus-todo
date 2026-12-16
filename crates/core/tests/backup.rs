//! SQLite backups: creation, listing, verification and restoration.

use argvus_todo_core::backup::{self, BackupKind};
use argvus_todo_core::paths::Paths;
use argvus_todo_core::{Error, Store};

struct Fixture {
  _directory: tempfile::TempDir,
  paths: Paths,
}

fn fixture() -> Fixture {
  let directory = tempfile::tempdir().expect("temporary directory");
  let paths = Paths::at(directory.path().join("todo"));
  paths.create_directories().expect("directories");
  Fixture {
    _directory: directory,
    paths,
  }
}

fn store_with_one_task(paths: &Paths, title: &str) -> Store {
  let mut store = Store::open(&paths.database()).expect("open");
  let project = store.create_project("ARGVUS").expect("project");
  let section = store
    .create_section(project.id, "Development")
    .expect("section");
  store.create_task(section.id, title, None).expect("task");
  store
}

fn task_titles(store: &Store) -> Vec<String> {
  store
    .export_document()
    .expect("export")
    .projects
    .iter()
    .flat_map(|project| &project.sections)
    .flat_map(|section| &section.tasks)
    .map(|task| task.title.clone())
    .collect()
}

#[test]
fn a_backup_is_a_complete_verified_copy() {
  let fixture = fixture();
  let store = store_with_one_task(&fixture.paths, "before");
  let backup_path = store
    .create_backup(&fixture.paths.sqlite_backups_dir(), BackupKind::Manual)
    .expect("backup");

  let file_name = backup_path
    .file_name()
    .and_then(|name| name.to_str())
    .expect("file name");
  assert!(file_name.starts_with("argvus-todo-"), "{file_name}");
  assert!(file_name.ends_with(".db"), "{file_name}");
  let report = backup::verify_backup(&backup_path).expect("valid backup");
  assert_eq!((report.projects, report.sections, report.tasks), (1, 1, 1));

  // A single file: no WAL or shared-memory file next to it.
  let names: Vec<_> = std::fs::read_dir(fixture.paths.sqlite_backups_dir())
    .expect("list")
    .map(|entry| entry.expect("entry").file_name())
    .collect();
  assert_eq!(names.len(), 1, "{names:?}");
}

#[test]
fn lists_backups_newest_first_with_their_kind() {
  let fixture = fixture();
  let store = store_with_one_task(&fixture.paths, "task");
  let directory = fixture.paths.sqlite_backups_dir();
  let manual = store
    .create_backup(&directory, BackupKind::Manual)
    .expect("first");
  let second = store
    .create_backup(&directory, BackupKind::Manual)
    .expect("second");
  assert_ne!(
    manual, second,
    "two backups in the same second get different names"
  );
  std::fs::write(directory.join("notes.txt"), "not a backup").expect("unrelated file");

  let backups = backup::list_backups(&directory).expect("list");
  assert_eq!(backups.len(), 2);
  assert!(backups.iter().all(|entry| entry.kind == BackupKind::Manual));
  assert!(backups[0].created >= backups[1].created);
  assert!(backups.iter().all(|entry| entry.size > 0));
  assert!(
    backup::list_backups(&fixture.paths.root().join("missing"))
      .expect("missing directory")
      .is_empty()
  );
}

#[test]
fn restoring_replaces_the_data_and_keeps_a_safety_backup() {
  let fixture = fixture();
  let mut store = store_with_one_task(&fixture.paths, "saved");
  let directory = fixture.paths.sqlite_backups_dir();
  let saved = store
    .create_backup(&directory, BackupKind::Manual)
    .expect("backup");

  let project = store.projects().expect("projects")[0].project.id;
  let section = store.sections(project).expect("sections")[0].id;
  store
    .create_task(section, "added later", None)
    .expect("task");
  let other_interface = Store::open(&fixture.paths.database()).expect("second connection");

  let outcome = store.restore_backup(&saved, &directory).expect("restore");
  assert_eq!(outcome.report.tasks, 1);
  assert_eq!(task_titles(&store), ["saved"]);
  assert!(
    other_interface.has_changed().expect("poll"),
    "the other interface notices"
  );
  assert_eq!(task_titles(&other_interface), ["saved"]);

  let safety = backup::list_backups(&directory)
    .expect("list")
    .into_iter()
    .find(|entry| entry.kind == BackupKind::BeforeRestore)
    .expect("safety backup");
  assert_eq!(safety.path, outcome.safety_backup);
  assert_eq!(backup::verify_backup(&safety.path).expect("valid").tasks, 2);

  // The restored database still accepts changes and survives a restart.
  store
    .create_task(section, "after restore", None)
    .expect("task");
  drop(store);
  let reopened = Store::open(&fixture.paths.database()).expect("reopen");
  assert_eq!(task_titles(&reopened), ["saved", "after restore"]);
}

#[test]
fn an_invalid_backup_changes_nothing() {
  let fixture = fixture();
  let mut store = store_with_one_task(&fixture.paths, "current");
  let directory = fixture.paths.sqlite_backups_dir();

  let damaged = directory.join("argvus-todo-damaged.db");
  let mut bytes = std::fs::read(
    store
      .create_backup(&fixture.paths.root().join("scratch"), BackupKind::Manual)
      .expect("backup"),
  )
  .expect("read");
  bytes.truncate(bytes.len() / 2);
  bytes[100..200].fill(0xA5);
  std::fs::write(&damaged, bytes).expect("write damaged copy");
  let text = directory.join("argvus-todo-text.db");
  std::fs::write(
    &text,
    "plain text, not a database at all, padded beyond the header size ..........",
  )
  .expect("write");
  let foreign = directory.join("argvus-todo-foreign.db");
  rusqlite::Connection::open(&foreign)
    .expect("foreign database")
    .execute_batch("CREATE TABLE notes (body TEXT);")
    .expect("foreign table");
  let future = directory.join("argvus-todo-future.db");
  let future_copy = store
    .create_backup(&fixture.paths.root().join("scratch"), BackupKind::Manual)
    .expect("backup");
  std::fs::copy(&future_copy, &future).expect("copy");
  rusqlite::Connection::open(&future)
    .expect("future database")
    .pragma_update(None, "user_version", 99)
    .expect("future version");

  for (path, expected) in [
    (&damaged, "corrupted"),
    (&text, "corrupted"),
    (&foreign, "foreign"),
    (&future, "newer"),
  ] {
    let error = store.restore_backup(path, &directory).expect_err("refused");
    let kind = match error {
      Error::Corrupted { .. } => "corrupted",
      Error::ForeignDatabase { .. } => "foreign",
      Error::NewerSchema { .. } => "newer",
      other => panic!("{}: unexpected {other}", path.display()),
    };
    assert_eq!(kind, expected, "{}", path.display());
  }
  assert!(matches!(
    store.restore_backup(&directory.join("missing.db"), &directory),
    Err(Error::Io { .. })
  ));
  assert_eq!(task_titles(&store), ["current"]);
  assert!(
    backup::list_backups(&directory)
      .expect("list")
      .iter()
      .all(|entry| entry.kind == BackupKind::Manual),
    "no safety backup for a refused restore"
  );
}

#[test]
fn a_damaged_database_is_set_aside_and_replaced_by_a_backup() {
  let fixture = fixture();
  let backups = fixture.paths.sqlite_backups_dir();
  let saved = {
    let store = store_with_one_task(&fixture.paths, "Keep me");
    store
      .create_backup(&backups, BackupKind::Manual)
      .expect("backup")
  };
  let database = fixture.paths.database();
  std::fs::write(&database, "not a database ".repeat(400)).expect("damage");
  let Err(error) = Store::open(&database) else {
    panic!("a damaged database must not open");
  };
  assert!(backup::is_unreadable(&error), "{error:?}");

  let damaged_backup = backups.join("argvus-todo-damaged.db");
  std::fs::write(&damaged_backup, "also not a database").expect("bad backup");
  backup::recover_database(&database, &damaged_backup).expect_err("bad backup");
  assert!(database.exists(), "an invalid backup changes nothing");

  let outcome = backup::recover_database(&database, &saved).expect("recover");
  assert_eq!(outcome.report.tasks, 1);
  let kept = std::fs::read(&outcome.safety_backup).expect("set aside");
  assert!(kept.starts_with(b"not a database"));
  let store = Store::open(&database).expect("reopen");
  assert_eq!(task_titles(&store), ["Keep me"]);
  assert_eq!(backup::list_backups(&backups).expect("list").len(), 2);
}

#[test]
fn a_backup_of_the_first_schema_is_brought_up_to_date() {
  let fixture = fixture();
  let backups = fixture.paths.sqlite_backups_dir();
  let mut store = store_with_one_task(&fixture.paths, "From version 1");
  let old = store
    .create_backup(&fixture.paths.root().join("scratch"), BackupKind::Manual)
    .expect("backup");
  // Turn the copy into a database of the first release.
  rusqlite::Connection::open(&old)
    .expect("old database")
    .execute_batch("ALTER TABLE sections DROP COLUMN collapsed; PRAGMA user_version = 1;")
    .expect("first schema");
  assert_eq!(backup::verify_backup(&old).expect("still valid").tasks, 1);

  let project = store.projects().expect("projects")[0].project.id;
  store.delete_project(project).expect("delete");
  store.restore_backup(&old, &backups).expect("restore");
  assert_eq!(task_titles(&store), ["From version 1"]);
  let section = store.export_document().expect("export").projects[0].sections[0].clone();
  assert!(!section.collapsed, "migrated with every section expanded");
}
