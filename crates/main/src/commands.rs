//! The subcommands and the choice of interface.

use crate::Command;
use argvus_todo_core::backup::{self, BackupEntry};
use argvus_todo_core::config::{Config, Interface};
use argvus_todo_core::paths::Paths;
use argvus_todo_core::prompts;
use argvus_todo_core::texts::Texts;
use argvus_todo_core::{Error, Store, desktop, export};
use std::io::{BufRead, IsTerminal, Write};
use std::process::ExitCode;

/// Window class of the terminal that hosts the TUI when it starts outside one.
/// The desktop entry's terminal action uses the same class.
const TUI_WINDOW_CLASS: &str = "argvus-todo-tui";

fn has_display() -> bool {
  ["WAYLAND_DISPLAY", "DISPLAY"]
    .iter()
    .any(|name| std::env::var_os(name).is_some_and(|value| !value.is_empty()))
}

fn paths(texts: &Texts) -> Result<Paths, ExitCode> {
  Paths::from_environment().map_err(|error| fail(texts, &Error::from(error)))
}

/// No flag given: the interface chosen in the ARGVUS Control Center, or in
/// `config.toml` without ARGVUS; the window when there is a display, the TUI
/// otherwise (SSH, text console). Like the other ARGVUS applications, the
/// floating window mode of ARGVUS opens the window instead of the TUI.
pub fn default_interface() -> ExitCode {
  let texts = Texts::load();
  let paths = match paths(&texts) {
    Ok(paths) => paths,
    Err(code) => return code,
  };
  let config = Config::load_with_desktop(&paths.config_file());
  let interface = match config.interface {
    Interface::Tui if config.shares_interface() && !desktop::allows_terminal_applications() => {
      Interface::Gui
    }
    interface => interface,
  };
  match interface {
    Interface::Gui if has_display() => {
      // Same single window as `--gui`: focus an open one instead of opening another.
      if argvus_single_instance::focus_existing(argvus_single_instance::Target::Class(
        argvus_todo_core::APPLICATION_ID,
      )) {
        return ExitCode::SUCCESS;
      }
      argvus_todo_gtk::run(paths)
    }
    Interface::Gui | Interface::Tui => tui(),
  }
}

pub fn gui() -> ExitCode {
  // One window: an open one is focused, and Hyprland switches to its workspace.
  if argvus_single_instance::focus_existing(argvus_single_instance::Target::Class(
    argvus_todo_core::APPLICATION_ID,
  )) {
    return ExitCode::SUCCESS;
  }
  let texts = Texts::load();
  match paths(&texts) {
    Ok(paths) => argvus_todo_gtk::run(paths),
    Err(code) => code,
  }
}

pub fn tui() -> ExitCode {
  let texts = Texts::load();
  if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
    let paths = match paths(&texts) {
      Ok(paths) => paths,
      Err(code) => return code,
    };
    let app = match argvus_todo_tui::open(paths.clone()) {
      Ok(app) => app,
      Err(error) => return fail_to_open(&texts, &paths, &error),
    };
    return match argvus_todo_tui::run(app) {
      Ok(()) => ExitCode::SUCCESS,
      Err(error) => fail_text(&texts.tr("error.terminal"), &error.to_string()),
    };
  }
  // Started from a menu or a key binding: open a terminal window through the
  // ARGVUS terminal wrapper, which picks the configured terminal backend.
  let Ok(executable) = std::env::current_exe() else {
    return fail_text(&texts.tr("error.tui_needs_terminal"), "");
  };
  // One terminal window: an open one is focused instead of starting another.
  let mut command = std::process::Command::new("argvus");
  command
    .args([
      "tui-terminal",
      "--class",
      TUI_WINDOW_CLASS,
      "--title",
      "ARGVUS TODO",
      "--profile",
      "tui-app",
      "--",
    ])
    .arg(executable)
    .arg("--tui");
  match argvus_single_instance::spawn_once(
    "todo-tui",
    argvus_single_instance::Target::Class(TUI_WINDOW_CLASS),
    &mut command,
  ) {
    Ok(argvus_single_instance::Spawned::Started(Some(status))) if !status.success() => {
      ExitCode::FAILURE
    }
    Ok(_) => ExitCode::SUCCESS,
    Err(error) => fail_text(&texts.tr("error.tui_needs_terminal"), &error.to_string()),
  }
}

pub fn run(command: Command) -> ExitCode {
  let texts = Texts::load();
  let paths = match paths(&texts) {
    Ok(paths) => paths,
    Err(code) => return code,
  };
  if matches!(command, Command::QuickAdd) {
    return argvus_todo_gtk::run_quick_add(paths);
  }
  match execute(command, &texts, &paths) {
    Ok(code) => code,
    Err(error) => fail_to_open(&texts, &paths, &error),
  }
}

fn execute(command: Command, texts: &Texts, paths: &Paths) -> Result<ExitCode, Error> {
  let backups_dir = paths.sqlite_backups_dir();
  match command {
    Command::QuickAdd => unreachable!("handled before the store opens"),
    Command::Backup => {
      let store = Store::open(&paths.database())?;
      let path = store.create_backup(&backups_dir, backup::BackupKind::Manual)?;
      println!(
        "{}",
        texts.tr_args("cli.backup_created", [("file", path.display().to_string())])
      );
    }
    Command::Backups { json } => print_backups(texts, &backup::list_backups(&backups_dir)?, json),
    Command::Verify { file } => {
      let report = backup::verify_backup(&file)?;
      println!(
        "{}",
        texts.tr_args(
          "cli.verify_ok",
          [
            ("file", file.display().to_string()),
            ("projects", report.projects.to_string()),
            ("sections", report.sections.to_string()),
            ("tasks", report.tasks.to_string()),
            ("schema", report.schema_version.to_string()),
          ],
        )
      );
    }
    Command::Restore { file, yes } => {
      let report = backup::verify_backup(&file)?;
      let question = texts.tr_args(
        "cli.restore_confirm",
        [
          ("file", prompts::file_name(&file)),
          ("projects", report.projects.to_string()),
          ("tasks", report.tasks.to_string()),
        ],
      );
      if let Some(code) = confirm(texts, &question, yes) {
        return Ok(code);
      }
      let outcome = match Store::open(&paths.database()) {
        Ok(mut store) => store.restore_backup(&file, &backups_dir)?,
        // The way back from a damaged database: it is set aside, not deleted.
        Err(error) if backup::is_unreadable(&error) => {
          backup::recover_database(&paths.database(), &file)?
        }
        Err(error) => return Err(error),
      };
      println!(
        "{}",
        texts.tr_args(
          "cli.restored",
          [
            ("file", file.display().to_string()),
            ("safety", outcome.safety_backup.display().to_string()),
          ],
        )
      );
    }
    Command::ExportJson { path } => {
      let store = Store::open(&paths.database())?;
      let path = path.unwrap_or_else(|| export::default_export_path(&paths.json_backups_dir()));
      let document = store.export_json(&path)?;
      println!(
        "{}",
        texts.tr_args(
          "cli.exported",
          [
            ("projects", document.projects.len().to_string()),
            ("sections", document.section_count().to_string()),
            ("tasks", document.task_count().to_string()),
            ("file", path.display().to_string()),
          ],
        )
      );
    }
    Command::ImportJson { file, yes } => {
      let document = export::read_export(&file)?;
      let question = texts.tr_args(
        "cli.import_confirm",
        [
          ("file", prompts::file_name(&file)),
          ("projects", document.projects.len().to_string()),
          ("sections", document.section_count().to_string()),
          ("tasks", document.task_count().to_string()),
        ],
      );
      if let Some(code) = confirm(texts, &question, yes) {
        return Ok(code);
      }
      let mut store = Store::open(&paths.database())?;
      let outcome = store.import_json(&file, &backups_dir)?;
      println!(
        "{}",
        texts.tr_args(
          "cli.imported",
          [
            ("file", file.display().to_string()),
            ("safety", outcome.safety_backup.display().to_string()),
          ],
        )
      );
    }
  }
  Ok(ExitCode::SUCCESS)
}

fn print_backups(texts: &Texts, entries: &[BackupEntry], json: bool) {
  if json {
    let list: Vec<serde_json::Value> = entries
      .iter()
      .map(|entry| {
        serde_json::json!({
          "file": entry.file_name,
          "path": entry.path,
          "kind": kind_name(entry),
          "created": entry.created.to_rfc3339(),
          "size": entry.size,
        })
      })
      .collect();
    // Plain strings and integers always serialize.
    println!(
      "{}",
      serde_json::to_string_pretty(&list).unwrap_or_default()
    );
    return;
  }
  if entries.is_empty() {
    println!("{}", texts.tr("cli.backups_empty"));
    return;
  }
  for entry in entries {
    println!(
      "{}  {}",
      entry.file_name,
      prompts::backup_detail(texts, entry)
    );
  }
}

/// Stable, untranslated name of a backup kind for scripts.
fn kind_name(entry: &BackupEntry) -> &'static str {
  match entry.kind {
    backup::BackupKind::Manual => "manual",
    backup::BackupKind::BeforeRestore => "before-restore",
    backup::BackupKind::BeforeImport => "before-import",
  }
}

/// Asks `question` on the terminal. `None` means go on; `Some(code)` means
/// stop with that exit code.
fn confirm(texts: &Texts, question: &str, yes: bool) -> Option<ExitCode> {
  if yes {
    return None;
  }
  if !std::io::stdin().is_terminal() {
    return Some(fail_text(&texts.tr("cli.needs_yes"), ""));
  }
  print!("{question} {} ", texts.tr("cli.answer_prompt"));
  // A prompt that cannot be shown is answered "no" below.
  let _ = std::io::stdout().flush();
  let mut answer = String::new();
  if std::io::stdin().lock().read_line(&mut answer).is_err() {
    answer.clear();
  }
  let answer = answer.trim().to_lowercase();
  let accepted = !answer.is_empty()
    && texts
      .tr("cli.yes_answers")
      .split(',')
      .any(|word| word.trim() == answer);
  if accepted {
    None
  } else {
    println!("{}", texts.tr("cli.cancelled"));
    Some(ExitCode::FAILURE)
  }
}

fn fail(texts: &Texts, error: &Error) -> ExitCode {
  log::debug!("{error:?}");
  let message = texts.error(error);
  let (message, detail) = message.split_once('\n').unwrap_or((&message, ""));
  fail_text(message, detail)
}

/// [`fail`], telling how to recover when the database file itself is
/// unreadable (a damaged backup being checked is not).
fn fail_to_open(texts: &Texts, paths: &Paths, error: &Error) -> ExitCode {
  let code = fail(texts, error);
  if let Error::Corrupted { path, .. } | Error::ForeignDatabase { path } = error
    && *path == paths.database()
  {
    eprintln!("{}", texts.recovery_hint(&paths.sqlite_backups_dir()));
  }
  code
}

fn fail_text(message: &str, detail: &str) -> ExitCode {
  eprintln!("argvus-todo: {message}");
  if !detail.is_empty() {
    eprintln!("  {detail}");
  }
  ExitCode::FAILURE
}
