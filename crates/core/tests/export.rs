//! JSON export and import.

use argvus_todo_core::backup::{self, BackupKind};
use argvus_todo_core::error::ImportProblem;
use argvus_todo_core::export::{self, FORMAT, FORMAT_VERSION};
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

/// The example tree of the specification, with one completed task.
fn sample(store: &mut Store) {
  let argvus = store.create_project("ARGVUS").expect("project");
  let development = store
    .create_section(argvus.id, "Development")
    .expect("section");
  store
    .create_task(development.id, "Implement new interface", None)
    .expect("task");
  let done = store
    .create_task(
      development.id,
      "Organize shared crates",
      Some("crates/ layout"),
    )
    .expect("task");
  store.complete_task(done.id).expect("complete");
  let documentation = store
    .create_section(argvus.id, "Documentation")
    .expect("section");
  store
    .create_task(documentation.id, "Update README", None)
    .expect("task");
  store
    .set_section_collapsed(documentation.id, true)
    .expect("collapse");
  let website = store.create_project("Website").expect("project");
  store
    .create_section(website.id, "Development")
    .expect("section");
}

#[test]
fn export_holds_the_whole_tree() {
  let fixture = fixture();
  let mut store = Store::open(&fixture.paths.database()).expect("open");
  sample(&mut store);
  let path = export::default_export_path(&fixture.paths.json_backups_dir());
  let document = store.export_json(&path).expect("export");

  let text = std::fs::read_to_string(&path).expect("read");
  let value: serde_json::Value = serde_json::from_str(&text).expect("valid JSON");
  assert_eq!(value["format"], FORMAT);
  assert_eq!(value["version"], FORMAT_VERSION);
  assert_eq!(value["projects"][0]["name"], "ARGVUS");
  assert_eq!(
    value["projects"][0]["sections"][0]["tasks"][1]["completed"],
    true
  );
  assert!(value["projects"][0]["sections"][0]["tasks"][1]["completed_at"].is_string());
  assert_eq!(
    value["projects"][0]["sections"][0]["tasks"][0]["description"],
    serde_json::Value::Null
  );
  assert_eq!(value["projects"][1]["position"], 1);
  assert_eq!(value["projects"][0]["sections"][0]["collapsed"], false);
  assert_eq!(value["projects"][0]["sections"][1]["collapsed"], true);
  assert!(
    !text.contains(fixture.paths.root().to_str().expect("UTF-8")),
    "no machine-specific path"
  );
  assert_eq!(
    (
      document.projects.len(),
      document.section_count(),
      document.task_count()
    ),
    (2, 3, 3)
  );
}

#[test]
fn import_restores_exactly_what_was_exported() {
  let fixture = fixture();
  let mut store = Store::open(&fixture.paths.database()).expect("open");
  sample(&mut store);
  let path = fixture.paths.exports_dir().join("everything.json");
  let exported = store.export_json(&path).expect("export");

  // Change everything, then import the export back.
  let first = store.projects().expect("projects")[0].project.id;
  store.delete_project(first).expect("delete");
  store.create_project("Scratch").expect("project");

  let outcome = store
    .import_json(&path, &fixture.paths.sqlite_backups_dir())
    .expect("import");
  assert_eq!(
    (outcome.projects, outcome.sections, outcome.tasks),
    (2, 3, 3)
  );
  let imported = store.export_document().expect("export again");
  assert_eq!(
    imported.projects, exported.projects,
    "IDs, order, states and times survive"
  );

  let safety = backup::verify_backup(&outcome.safety_backup).expect("safety backup");
  assert_eq!(safety.projects, 2, "the replaced data was saved first");
  assert!(
    backup::list_backups(&fixture.paths.sqlite_backups_dir())
      .expect("list")
      .iter()
      .any(|entry| entry.kind == BackupKind::BeforeImport)
  );
}

#[test]
fn import_renumbers_positions_of_a_hand_edited_file() {
  let fixture = fixture();
  let mut store = Store::open(&fixture.paths.database()).expect("open");
  let text = r#"{
    "format": "argvus-todo", "version": 1, "exported_at": "2026-12-15T22:30:00Z",
    "generator": "hand", "future_field": true,
    "projects": [
      { "id": "7f1f3b5e-0000-4000-8000-000000000002", "name": "Second", "position": 9,
        "created_at": "2026-12-15T20:00:00Z", "updated_at": "2026-12-15T20:00:00Z", "sections": [] },
      { "id": "7f1f3b5e-0000-4000-8000-000000000001", "name": "First", "position": 3,
        "created_at": "2026-12-15T20:00:00Z", "updated_at": "2026-12-15T20:00:00Z", "sections": [] }
    ]
  }"#;
  let path = fixture.paths.exports_dir().join("hand.json");
  std::fs::write(&path, text).expect("write");
  store
    .import_json(&path, &fixture.paths.sqlite_backups_dir())
    .expect("import");
  let projects = store.projects().expect("projects");
  let order: Vec<_> = projects
    .iter()
    .map(|summary| (summary.project.name.as_str(), summary.project.position))
    .collect();
  assert_eq!(order, [("First", 0), ("Second", 1)]);
}

#[test]
fn refuses_invalid_exports_without_changing_anything() {
  let fixture = fixture();
  let mut store = Store::open(&fixture.paths.database()).expect("open");
  sample(&mut store);
  let before = store.export_document().expect("export").projects;
  let id = "7f1f3b5e-0000-4000-8000-000000000001";
  let project = |id: &str, sections: &str| {
    format!(
      r#"{{"id":"{id}","name":"P","position":0,"created_at":"2026-12-15T20:00:00Z","updated_at":"2026-12-15T20:00:00Z","sections":[{sections}]}}"#
    )
  };
  let document = |version: u32, projects: String| {
    format!(
      r#"{{"format":"argvus-todo","version":{version},"exported_at":"2026-12-15T22:30:00Z","generator":"test","projects":[{projects}]}}"#
    )
  };
  let task = r#"{"id":"7f1f3b5e-0000-4000-8000-000000000003","title":"T","description":null,"completed":true,"completed_at":null,"position":0,"created_at":"2026-12-15T20:00:00Z","updated_at":"2026-12-15T20:00:00Z"}"#;
  let section = format!(
    r#"{{"id":"7f1f3b5e-0000-4000-8000-000000000002","name":"S","position":0,"created_at":"2026-12-15T20:00:00Z","updated_at":"2026-12-15T20:00:00Z","tasks":[{task}]}}"#
  );
  let cases = [
    ("not json", "error.export_not_json"),
    (
      r#"{"format":"other-app","version":1}"#,
      "error.export_format",
    ),
    (&document(2, String::new()), "error.export_version"),
    (
      &document(1, format!("{},{}", project(id, ""), project(id, ""))),
      "error.export_duplicate_id",
    ),
    (
      &document(1, project(id, &section)),
      "error.export_inconsistent",
    ),
    (
      &document(1, project(id, "").replace("\"P\"", "\"  \"")),
      "error.export_inconsistent",
    ),
  ];
  for (text, expected_key) in cases {
    let path = fixture.paths.exports_dir().join("bad.json");
    std::fs::write(&path, text).expect("write");
    let error = store
      .import_json(&path, &fixture.paths.sqlite_backups_dir())
      .expect_err(text);
    assert!(
      matches!(error, Error::InvalidExport { .. }),
      "{text}: {error}"
    );
    assert_eq!(error.message_key(), expected_key, "{text}");
  }
  assert_eq!(store.export_document().expect("export").projects, before);
  assert!(
    backup::list_backups(&fixture.paths.sqlite_backups_dir())
      .expect("list")
      .is_empty(),
    "a refused import makes no safety backup"
  );
}

#[test]
fn parse_reports_the_problem() {
  assert!(matches!(
    export::parse_export(r#"{"format":"argvus-todo","version":0,"projects":[]}"#),
    Err(ImportProblem::UnsupportedVersion { found: 0, .. })
  ));
  assert!(matches!(
    export::parse_export("[]"),
    Err(ImportProblem::WrongFormat(_))
  ));
}
