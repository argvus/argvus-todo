//! JSON export and import.
//!
//! The export holds the whole project → section → task tree, with stable
//! identifiers, positions, completion states and timestamps, and nothing that
//! depends on the machine (no file paths). It can be read without ARGVUS TODO
//! and without SQLite. `format` and `version` identify it, so later releases
//! can still read version 1 files.
//!
//! ```json
//! {
//!   "format": "argvus-todo",
//!   "version": 1,
//!   "exported_at": "2026-12-15T22:30:00.000Z",
//!   "generator": "argvus-todo 0.1.0",
//!   "projects": [{
//!     "id": "…", "name": "ARGVUS", "position": 0, "created_at": "…", "updated_at": "…",
//!     "sections": [{
//!       "id": "…", "name": "Development", "position": 0, "collapsed": false,
//!       "created_at": "…", "updated_at": "…",
//!       "tasks": [{
//!         "id": "…", "title": "Implement new interface", "description": null,
//!         "completed": false, "completed_at": null, "position": 0,
//!         "created_at": "…", "updated_at": "…"
//!       }]
//!     }]
//!   }]
//! }
//! ```
//!
//! `collapsed` was added after the first release; a file without it imports
//! with every section expanded, and older releases ignore it.
//!
//! An import replaces every project, section and task with the file's, after a
//! `before-import` safety backup; a file that fails validation changes nothing.

use crate::backup::{BackupKind, FILE_TIMESTAMP, unique_path};
use crate::error::ImportProblem;
use crate::model::{ProjectId, SectionId, TaskId};
use crate::validate::{self, Field};
use crate::{Error, Result, Store, atomic, time};
use chrono::{DateTime, Local, Utc};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use uuid::Uuid;

/// Value of `format` in every export.
pub const FORMAT: &str = "argvus-todo";

/// The export version this build writes, and the newest it reads.
pub const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportDocument {
  pub format: String,
  pub version: u32,
  pub exported_at: DateTime<Utc>,
  pub generator: String,
  pub projects: Vec<ExportProject>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportProject {
  pub id: ProjectId,
  pub name: String,
  pub position: u32,
  pub created_at: DateTime<Utc>,
  pub updated_at: DateTime<Utc>,
  pub sections: Vec<ExportSection>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportSection {
  pub id: SectionId,
  pub name: String,
  pub position: u32,
  /// Whether the section shows only its header; absent in older files.
  #[serde(default)]
  pub collapsed: bool,
  pub created_at: DateTime<Utc>,
  pub updated_at: DateTime<Utc>,
  pub tasks: Vec<ExportTask>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportTask {
  pub id: TaskId,
  pub title: String,
  pub description: Option<String>,
  /// Mirrors `completed_at`, for readers that only want the state.
  pub completed: bool,
  pub completed_at: Option<DateTime<Utc>>,
  pub position: u32,
  pub created_at: DateTime<Utc>,
  pub updated_at: DateTime<Utc>,
}

impl ExportDocument {
  pub fn section_count(&self) -> usize {
    self
      .projects
      .iter()
      .map(|project| project.sections.len())
      .sum()
  }

  pub fn task_count(&self) -> usize {
    self
      .projects
      .iter()
      .flat_map(|project| &project.sections)
      .map(|section| section.tasks.len())
      .sum()
  }
}

/// The result of an import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportOutcome {
  /// The data as it was before the import.
  pub safety_backup: PathBuf,
  pub projects: usize,
  pub sections: usize,
  pub tasks: usize,
}

impl Store {
  /// Everything in the database, read from one consistent snapshot.
  pub fn export_document(&self) -> Result<ExportDocument> {
    // A read transaction pins one snapshot of the WAL: a write by the other
    // interface lands either wholly before or wholly after the export.
    let snapshot = self.connection.unchecked_transaction()?;
    let mut projects = Vec::new();
    for summary in self.projects()? {
      let project = summary.project;
      let mut sections = Vec::new();
      for section in self.sections(project.id)? {
        let tasks = self
          .section_tasks(section.id)?
          .into_iter()
          .map(|task| ExportTask {
            id: task.id,
            completed: task.is_completed(),
            title: task.title,
            description: task.description,
            completed_at: task.completed_at,
            position: task.position,
            created_at: task.created_at,
            updated_at: task.updated_at,
          })
          .collect();
        sections.push(ExportSection {
          id: section.id,
          name: section.name,
          position: section.position,
          collapsed: section.collapsed,
          created_at: section.created_at,
          updated_at: section.updated_at,
          tasks,
        });
      }
      projects.push(ExportProject {
        id: project.id,
        name: project.name,
        position: project.position,
        created_at: project.created_at,
        updated_at: project.updated_at,
        sections,
      });
    }
    snapshot.commit()?;
    Ok(ExportDocument {
      format: FORMAT.to_owned(),
      version: FORMAT_VERSION,
      exported_at: time::now(),
      generator: format!("argvus-todo {}", crate::VERSION),
      projects,
    })
  }

  /// Writes the export to `path`, replacing the file atomically.
  pub fn export_json(&self, path: &Path) -> Result<ExportDocument> {
    let document = self.export_document()?;
    let mut text = serde_json::to_string_pretty(&document)
      .map_err(|error| Error::io("encode", path, std::io::Error::other(error)))?;
    text.push('\n');
    atomic::write(path, text.as_bytes()).map_err(|error| Error::io("write", path, error))?;
    Ok(document)
  }

  /// Replaces all data with the export at `path`. The file is validated
  /// first and the current data is saved as a `before-import` backup in
  /// `backups_directory`.
  pub fn import_json(&mut self, path: &Path, backups_directory: &Path) -> Result<ImportOutcome> {
    let document = read_export(path)?;
    let safety_backup = self.create_backup(backups_directory, BackupKind::BeforeImport)?;
    self.replace_all(&document)?;
    Ok(ImportOutcome {
      safety_backup,
      projects: document.projects.len(),
      sections: document.section_count(),
      tasks: document.task_count(),
    })
  }

  /// Deletes everything and inserts a validated document, in one transaction.
  fn replace_all(&mut self, document: &ExportDocument) -> Result<()> {
    let transaction = self.write()?;
    // Sections and tasks go with their projects (ON DELETE CASCADE).
    transaction.execute("DELETE FROM projects", [])?;
    for (project_position, project) in in_order(&document.projects, |project| project.position) {
      transaction.execute(
        "INSERT INTO projects (id, name, position, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
          project.id.to_string(),
          project.name.trim(),
          project_position,
          time::to_text(project.created_at),
          time::to_text(project.updated_at)
        ],
      )?;
      for (section_position, section) in in_order(&project.sections, |section| section.position) {
        transaction.execute(
          "INSERT INTO sections (id, project_id, name, position, collapsed, created_at,
             updated_at)
           VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
          params![
            section.id.to_string(),
            project.id.to_string(),
            section.name.trim(),
            section_position,
            section.collapsed,
            time::to_text(section.created_at),
            time::to_text(section.updated_at)
          ],
        )?;
        for (task_position, task) in in_order(&section.tasks, |task| task.position) {
          transaction.execute(
            "INSERT INTO tasks (id, section_id, title, description, completed_at, position,
               created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
              task.id.to_string(),
              section.id.to_string(),
              task.title.trim(),
              validate::description(task.description.as_deref())?,
              task.completed_at.map(time::to_text),
              task_position,
              time::to_text(task.created_at),
              time::to_text(task.updated_at)
            ],
          )?;
        }
      }
    }
    transaction.commit()?;
    Ok(())
  }
}

/// Reads and validates an export file.
pub fn read_export(path: &Path) -> Result<ExportDocument> {
  let text = std::fs::read_to_string(path).map_err(|error| Error::io("read", path, error))?;
  parse_export(&text).map_err(|problem| Error::InvalidExport {
    path: path.to_owned(),
    problem,
  })
}

/// Parses and validates the text of an export.
pub fn parse_export(text: &str) -> Result<ExportDocument, ImportProblem> {
  let value: serde_json::Value =
    serde_json::from_str(text).map_err(|error| ImportProblem::NotJson(error.to_string()))?;
  // The identity is checked before the structure, so a JSON file of another
  // program is reported as such instead of as a missing field.
  let format = value.get("format").and_then(serde_json::Value::as_str);
  if format != Some(FORMAT) {
    return Err(ImportProblem::WrongFormat(
      format.unwrap_or_default().to_owned(),
    ));
  }
  let version = value
    .get("version")
    .and_then(serde_json::Value::as_u64)
    .and_then(|version| u32::try_from(version).ok())
    .unwrap_or(0);
  if version == 0 || version > FORMAT_VERSION {
    return Err(ImportProblem::UnsupportedVersion {
      found: version,
      supported: FORMAT_VERSION,
    });
  }
  let document: ExportDocument =
    serde_json::from_value(value).map_err(|error| ImportProblem::NotJson(error.to_string()))?;
  validate_document(&document)?;
  Ok(document)
}

fn validate_document(document: &ExportDocument) -> Result<(), ImportProblem> {
  let mut identifiers = HashSet::new();
  let mut register = |id: Uuid| {
    if identifiers.insert(id) {
      Ok(())
    } else {
      Err(ImportProblem::DuplicateId(id.to_string()))
    }
  };
  let text = |id: String, field: Field, value: &str| {
    validate::line(field, value)
      .map(drop)
      .map_err(|problem| ImportProblem::InvalidText { id, problem })
  };
  for project in &document.projects {
    register(project.id.as_uuid())?;
    text(project.id.to_string(), Field::ProjectName, &project.name)?;
    for section in &project.sections {
      register(section.id.as_uuid())?;
      text(section.id.to_string(), Field::SectionName, &section.name)?;
      for task in &section.tasks {
        register(task.id.as_uuid())?;
        text(task.id.to_string(), Field::TaskTitle, &task.title)?;
        validate::description(task.description.as_deref()).map_err(|problem| {
          ImportProblem::InvalidText {
            id: task.id.to_string(),
            problem,
          }
        })?;
        if task.completed != task.completed_at.is_some() {
          return Err(ImportProblem::CompletionMismatch(task.id.to_string()));
        }
      }
    }
  }
  Ok(())
}

/// The items sorted by their stored position, numbered again from 0, so
/// gaps or duplicates in a hand-edited file still give a valid order.
fn in_order<T>(items: &[T], position: impl Fn(&T) -> u32) -> impl Iterator<Item = (u32, &T)> {
  let mut sorted: Vec<&T> = items.iter().collect();
  sorted.sort_by_key(|item| position(item));
  (0..).zip(sorted)
}

/// A new file name in `directory` for an export made now, such as
/// `argvus-todo-2026-12-15_22-30-00.json`.
pub fn default_export_path(directory: &Path) -> PathBuf {
  let stamp = Local::now().format(FILE_TIMESTAMP);
  unique_path(directory, &format!("argvus-todo-{stamp}"), "json")
}
