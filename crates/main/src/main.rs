//! `argvus-todo`: the window, the TUI and the command line of ARGVUS TODO.

mod commands;

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
  name = "argvus-todo",
  version,
  about = "Local-first task manager: projects, sections and tasks, in a window or a terminal"
)]
struct Cli {
  /// Open the GTK window.
  #[arg(long, conflicts_with = "tui")]
  gui: bool,
  /// Open the terminal interface.
  #[arg(long)]
  tui: bool,
  #[command(subcommand)]
  command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
  /// Open the quick-add overlay to add one task.
  QuickAdd,
  /// Save a backup of the database in backups/sqlite.
  Backup,
  /// List the SQLite backups, newest first.
  Backups {
    /// Print the list as JSON.
    #[arg(long)]
    json: bool,
  },
  /// Check that a file is a readable ARGVUS TODO backup.
  Verify {
    #[arg(value_name = "FILE")]
    file: PathBuf,
  },
  /// Replace all data with a backup. A safety backup is saved first.
  Restore {
    #[arg(value_name = "FILE")]
    file: PathBuf,
    /// Do not ask for confirmation.
    #[arg(long)]
    yes: bool,
  },
  /// Export every project, section and task to a JSON file (default: backups/json).
  ExportJson {
    #[arg(value_name = "PATH")]
    path: Option<PathBuf>,
  },
  /// Replace all data with an exported JSON file. A safety backup is saved first.
  ImportJson {
    #[arg(value_name = "FILE")]
    file: PathBuf,
    /// Do not ask for confirmation.
    #[arg(long)]
    yes: bool,
  },
}

fn main() -> ExitCode {
  env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
  let cli = Cli::parse();
  match cli.command {
    Some(command) => commands::run(command),
    None if cli.tui => commands::tui(),
    None if cli.gui => commands::gui(),
    None => commands::default_interface(),
  }
}
