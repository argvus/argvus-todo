//! Translated texts built from data, shared by both interfaces so they say
//! the same thing: confirmations, counters and backup descriptions.

use crate::backup::{BackupEntry, BackupReport, human_size};
use crate::export::ExportDocument;
use crate::model::{Counts, DeletionImpact, Project, Section, Task};
use crate::texts::Texts;
use std::path::Path;

/// Shown when a date is displayed.
pub const DATE_FORMAT: &str = "%Y-%m-%d %H:%M";

/// The texts of a confirmation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
  pub title: String,
  pub message: String,
  /// Label of the button that goes ahead.
  pub confirm: String,
  /// Whether going ahead removes data permanently.
  pub danger: bool,
}

pub fn delete_project(texts: &Texts, project: &Project, impact: DeletionImpact) -> Prompt {
  Prompt {
    title: texts.tr("project.delete_title"),
    message: texts.tr_args(
      "project.delete_message",
      [
        ("name", project.name.clone()),
        ("sections", impact.sections.to_string()),
        ("tasks", impact.tasks.to_string()),
      ],
    ),
    confirm: texts.tr("confirm.delete"),
    danger: true,
  }
}

pub fn delete_section(texts: &Texts, section: &Section, impact: DeletionImpact) -> Prompt {
  Prompt {
    title: texts.tr("section.delete_title"),
    message: texts.tr_args(
      "section.delete_message",
      [
        ("name", section.name.clone()),
        ("tasks", impact.tasks.to_string()),
      ],
    ),
    confirm: texts.tr("confirm.delete"),
    danger: true,
  }
}

pub fn delete_task(texts: &Texts, task: &Task) -> Prompt {
  Prompt {
    title: texts.tr("task.delete_title"),
    message: texts.tr_args("task.delete_message", [("name", task.title.clone())]),
    confirm: texts.tr("confirm.delete"),
    danger: true,
  }
}

pub fn restore(texts: &Texts, backup: &Path, report: BackupReport) -> Prompt {
  Prompt {
    title: texts.tr("backup.restore_title"),
    message: texts.tr_args(
      "backup.restore_message",
      [
        ("file", file_name(backup)),
        ("projects", report.projects.to_string()),
        ("sections", report.sections.to_string()),
        ("tasks", report.tasks.to_string()),
      ],
    ),
    confirm: texts.tr("confirm.restore"),
    danger: false,
  }
}

pub fn import(texts: &Texts, file: &Path, document: &ExportDocument) -> Prompt {
  Prompt {
    title: texts.tr("import.title"),
    message: texts.tr_args(
      "import.message",
      [
        ("file", file_name(file)),
        ("projects", document.projects.len().to_string()),
        ("sections", document.section_count().to_string()),
        ("tasks", document.task_count().to_string()),
      ],
    ),
    confirm: texts.tr("confirm.import"),
    danger: false,
  }
}

/// `3 pending · 2 completed · 5 total`.
pub fn counts(texts: &Texts, counts: Counts) -> String {
  texts.tr_args(
    "counts.summary",
    [
      ("pending", counts.pending.to_string()),
      ("completed", counts.completed.to_string()),
      ("total", counts.total().to_string()),
    ],
  )
}

/// `Backup · 2026-12-15 22:30 · 4.0 KiB`.
pub fn backup_detail(texts: &Texts, entry: &BackupEntry) -> String {
  texts.tr_args(
    "backup.row_detail",
    [
      ("kind", texts.tr(entry.kind.label_key())),
      ("date", entry.created.format(DATE_FORMAT).to_string()),
      ("size", human_size(entry.size)),
    ],
  )
}

/// The last component of a path, for messages: full paths are long and may
/// hold the user's name.
pub fn file_name(path: &Path) -> String {
  path.file_name().map_or_else(
    || path.display().to_string(),
    |name| name.to_string_lossy().into_owned(),
  )
}
