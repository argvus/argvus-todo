//! The command line against a temporary `XDG_CONFIG_HOME`.

use assert_cmd::Command;
use std::path::{Path, PathBuf};

struct Home {
  directory: tempfile::TempDir,
}

impl Home {
  fn new() -> Self {
    Self {
      directory: tempfile::tempdir().expect("temporary directory"),
    }
  }

  fn root(&self) -> PathBuf {
    self.directory.path().join("config/argvus/todo")
  }

  fn command(&self) -> Command {
    let mut command = Command::cargo_bin("argvus-todo").expect("binary");
    command
      .env("XDG_CONFIG_HOME", self.directory.path().join("config"))
      .env("HOME", self.directory.path())
      .env("LANG", "en_US.UTF-8")
      .env("LC_ALL", "en_US.UTF-8")
      .env_remove("LANGUAGE")
      .env_remove("WAYLAND_DISPLAY")
      .env_remove("DISPLAY");
    command
  }

  fn database(&self) -> PathBuf {
    self.root().join("data/argvus-todo.db")
  }

  /// Adds one project with one section and `tasks` tasks.
  fn seed(&self, tasks: usize) {
    let mut store = argvus_todo_core::Store::open(&self.database()).expect("store");
    let project = store.create_project("Home").expect("project");
    let section = store
      .create_section(project.id, "Kitchen")
      .expect("section");
    for index in 0..tasks {
      store
        .create_task(section.id, &format!("task {index}"), None)
        .expect("task");
    }
  }

  fn task_count(&self) -> usize {
    argvus_todo_core::Store::open(&self.database())
      .expect("store")
      .totals()
      .expect("totals")
      .total()
  }
}

fn output(command: &mut Command) -> (bool, String, String) {
  let output = command.output().expect("run");
  (
    output.status.success(),
    String::from_utf8_lossy(&output.stdout).into_owned(),
    String::from_utf8_lossy(&output.stderr).into_owned(),
  )
}

fn only_file(directory: &Path) -> PathBuf {
  let mut files: Vec<PathBuf> = std::fs::read_dir(directory)
    .expect("directory")
    .map(|entry| entry.expect("entry").path())
    .collect();
  assert_eq!(files.len(), 1, "{files:?}");
  files.remove(0)
}

#[test]
fn prints_help_and_version() {
  let home = Home::new();
  let (ok, help, _) = output(home.command().arg("--help"));
  assert!(ok);
  for word in [
    "backup",
    "restore",
    "export-json",
    "import-json",
    "quick-add",
    "--tui",
    "--gui",
  ] {
    assert!(help.contains(word), "{word} missing from --help");
  }
  let (ok, version, _) = output(home.command().arg("--version"));
  assert!(ok);
  assert!(version.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn backup_list_verify_and_restore() {
  let home = Home::new();
  home.seed(2);
  let (ok, stdout, stderr) = output(home.command().arg("backup"));
  assert!(ok, "{stderr}");
  assert!(stdout.contains("Backup saved"));
  let backup = only_file(&home.root().join("backups/sqlite"));

  let (ok, list, _) = output(home.command().args(["backups", "--json"]));
  assert!(ok);
  let list: serde_json::Value = serde_json::from_str(&list).expect("JSON");
  assert_eq!(list[0]["kind"], "manual");

  let (ok, verify, _) = output(home.command().arg("verify").arg(&backup));
  assert!(ok);
  assert!(verify.contains("projects: 1"), "{verify}");

  home.seed(5);
  assert_eq!(home.task_count(), 7);
  // No terminal to confirm in: refused without --yes, nothing changes.
  let (ok, _, stderr) = output(home.command().arg("restore").arg(&backup));
  assert!(!ok);
  assert!(stderr.contains("--yes"), "{stderr}");
  assert_eq!(home.task_count(), 7);

  let (ok, stdout, stderr) = output(home.command().arg("restore").arg(&backup).arg("--yes"));
  assert!(ok, "{stderr}");
  assert!(stdout.contains("Restored"));
  assert_eq!(home.task_count(), 2);
  let (_, list, _) = output(home.command().arg("backups"));
  assert!(list.contains("Before restore"), "{list}");
}

#[test]
fn export_and_import_json() {
  let home = Home::new();
  home.seed(3);
  let (ok, stdout, stderr) = output(home.command().arg("export-json"));
  assert!(ok, "{stderr}");
  assert!(stdout.contains("tasks: 3"), "{stdout}");
  let export = only_file(&home.root().join("backups/json"));
  let text = std::fs::read_to_string(&export).expect("export");
  assert!(text.contains("\"format\": \"argvus-todo\""));
  assert!(
    !text.contains(&home.directory.path().display().to_string()),
    "an export never stores machine paths"
  );

  let custom = home.directory.path().join("elsewhere.json");
  let (ok, _, _) = output(home.command().arg("export-json").arg(&custom));
  assert!(ok);
  assert!(custom.exists());

  home.seed(4);
  assert_eq!(home.task_count(), 7);
  let (ok, stdout, stderr) = output(home.command().arg("import-json").arg(&export).arg("--yes"));
  assert!(ok, "{stderr}");
  assert!(stdout.contains("Imported"));
  assert_eq!(home.task_count(), 3);
}

#[test]
fn invalid_files_are_reported_and_change_nothing() {
  let home = Home::new();
  home.seed(1);
  let bad = home.directory.path().join("bad.db");
  std::fs::write(&bad, "not a database").expect("write");
  let (ok, _, stderr) = output(home.command().arg("verify").arg(&bad));
  assert!(!ok);
  assert!(stderr.starts_with("argvus-todo: "), "{stderr}");
  let (ok, _, _) = output(home.command().arg("restore").arg(&bad).arg("--yes"));
  assert!(!ok);

  let bad_json = home.directory.path().join("bad.json");
  std::fs::write(&bad_json, "{\"format\":\"other\"}").expect("write");
  let (ok, _, stderr) = output(
    home
      .command()
      .arg("import-json")
      .arg(&bad_json)
      .arg("--yes"),
  );
  assert!(!ok);
  assert!(stderr.contains("not an ARGVUS TODO export"), "{stderr}");
  assert_eq!(home.task_count(), 1);
  let (_, list, _) = output(home.command().arg("backups"));
  assert!(
    list.contains("no backups"),
    "no safety backup for a refused file: {list}"
  );
}

#[test]
fn messages_follow_the_language() {
  let home = Home::new();
  let (ok, stdout, _) = output(
    home
      .command()
      .env("LANG", "pt_BR.UTF-8")
      .env("LC_ALL", "pt_BR.UTF-8")
      .arg("backups"),
  );
  assert!(ok);
  assert_eq!(stdout.trim(), "Ainda não há backups.");
}

#[test]
fn restore_recovers_a_damaged_database() {
  let home = Home::new();
  home.seed(2);
  let (ok, _, _) = output(home.command().arg("backup"));
  assert!(ok);
  let saved = only_file(&home.root().join("backups/sqlite"));
  std::fs::write(home.database(), "not a database ".repeat(400)).expect("damage");

  let (ok, _, stderr) = output(home.command().arg("backup"));
  assert!(!ok);
  assert!(stderr.contains("argvus-todo restore"), "{stderr}");

  let (ok, stdout, stderr) = output(home.command().arg("restore").arg(&saved).arg("--yes"));
  assert!(ok, "{stderr}");
  assert!(stdout.contains(".damaged."), "{stdout}");
  assert_eq!(home.task_count(), 2);
}
