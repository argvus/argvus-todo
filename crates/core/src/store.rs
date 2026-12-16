//! The SQLite store: every operation on projects, sections and tasks.
//!
//! Both interfaces call these methods and nothing else, so they share every
//! rule. Each change runs in its own `IMMEDIATE` transaction; the database uses
//! WAL, so the GTK window and the TUI can keep it open at the same time, and
//! [`Store::has_changed`] tells each one when the other wrote.

use crate::error::Entity;
use crate::model::{
  Counts, DeletionImpact, Destination, Direction, Project, ProjectId, ProjectSummary, ProjectView,
  Section, SectionId, SectionView, Task, TaskId,
};
use crate::paths::create_private_dir;
use crate::validate::{self, Field};
use crate::{Error, Result, migrations, time};
use chrono::{DateTime, Utc};
use rusqlite::types::Type;
use rusqlite::{
  Connection, ErrorCode, OptionalExtension, Row, Transaction, TransactionBehavior, params,
};
use std::cell::Cell;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::Duration;

/// How long a write waits for the other interface to finish its own.
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

const PROJECT_COLUMNS: &str = "id, name, position, created_at, updated_at";
const SECTION_COLUMNS: &str = "id, project_id, name, position, created_at, updated_at, collapsed";
const TASK_COLUMNS: &str =
  "id, section_id, title, description, completed_at, position, created_at, updated_at";

pub struct Store {
  pub(crate) connection: Connection,
  path: PathBuf,
  /// Last `PRAGMA data_version` seen; it changes when another connection commits.
  data_version: Cell<i64>,
}

impl Store {
  /// Opens the database at `path`, creating it and its directory when missing,
  /// and brings its schema up to date.
  pub fn open(path: &Path) -> Result<Self> {
    if let Some(parent) = path
      .parent()
      .filter(|parent| !parent.as_os_str().is_empty())
    {
      create_private_dir(parent).map_err(|error| Error::io("create", parent, error))?;
    }
    let mut connection = Connection::open(path)?;
    configure(&connection).map_err(|error| storage_error(error, path))?;
    migrations::migrate(&mut connection, path).map_err(|error| match error {
      Error::Database(error) => storage_error(error, path),
      other => other,
    })?;
    restrict_permissions(path);
    let data_version = read_data_version(&connection)?;
    Ok(Self {
      connection,
      path: path.to_owned(),
      data_version: Cell::new(data_version),
    })
  }

  /// The database file.
  pub fn path(&self) -> &Path {
    &self.path
  }

  /// Whether another connection (the other interface, the CLI, a restore)
  /// changed the database since the last call.
  pub fn has_changed(&self) -> Result<bool> {
    let current = read_data_version(&self.connection)?;
    Ok(self.data_version.replace(current) != current)
  }

  // Projects

  /// Every project in order, with its task counts.
  pub fn projects(&self) -> Result<Vec<ProjectSummary>> {
    let mut statement = self.connection.prepare(
      "SELECT p.id, p.name, p.position, p.created_at, p.updated_at,
         COALESCE(SUM(CASE WHEN t.id IS NOT NULL AND t.completed_at IS NULL THEN 1 ELSE 0 END), 0),
         COALESCE(SUM(CASE WHEN t.completed_at IS NOT NULL THEN 1 ELSE 0 END), 0)
       FROM projects p
       LEFT JOIN sections s ON s.project_id = p.id
       LEFT JOIN tasks t ON t.section_id = s.id
       GROUP BY p.id
       ORDER BY p.position",
    )?;
    let rows = statement.query_map([], |row| {
      Ok(ProjectSummary {
        project: project_from_row(row)?,
        counts: Counts {
          pending: count(row, 5)?,
          completed: count(row, 6)?,
        },
      })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
  }

  pub fn project(&self, id: ProjectId) -> Result<Project> {
    self
      .connection
      .query_row(
        &format!("SELECT {PROJECT_COLUMNS} FROM projects WHERE id = ?1"),
        [id.to_string()],
        project_from_row,
      )
      .optional()?
      .ok_or(Error::NotFound(Entity::Project))
  }

  /// Adds a project after the last one.
  pub fn create_project(&mut self, name: &str) -> Result<Project> {
    let name = validate::line(Field::ProjectName, name)?;
    let now = time::now();
    let transaction = self.write()?;
    let project = Project {
      id: ProjectId::new(),
      name,
      position: next_position(&transaction, Ordered::Projects, None)?,
      created_at: now,
      updated_at: now,
    };
    transaction.execute(
      &format!("INSERT INTO projects ({PROJECT_COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5)"),
      params![
        project.id.to_string(),
        project.name,
        project.position,
        time::to_text(now),
        time::to_text(now)
      ],
    )?;
    transaction.commit()?;
    Ok(project)
  }

  pub fn rename_project(&mut self, id: ProjectId, name: &str) -> Result<()> {
    let name = validate::line(Field::ProjectName, name)?;
    self.rename(Ordered::Projects, &id.to_string(), &name)
  }

  /// Deletes the project with all its sections and tasks, permanently.
  pub fn delete_project(&mut self, id: ProjectId) -> Result<()> {
    self.delete(Ordered::Projects, &id.to_string())
  }

  /// What deleting the project would remove.
  pub fn project_deletion(&self, id: ProjectId) -> Result<DeletionImpact> {
    self.project(id)?;
    let (sections, tasks) = self.connection.query_row(
      "SELECT
         (SELECT count(*) FROM sections WHERE project_id = ?1),
         (SELECT count(*) FROM tasks t JOIN sections s ON s.id = t.section_id
           WHERE s.project_id = ?1)",
      [id.to_string()],
      |row| Ok((count(row, 0)?, count(row, 1)?)),
    )?;
    Ok(DeletionImpact { sections, tasks })
  }

  /// Moves the project one place; `false` when it is already at that end.
  pub fn move_project(&mut self, id: ProjectId, direction: Direction) -> Result<bool> {
    self.move_item(Ordered::Projects, &id.to_string(), direction)
  }

  // Sections

  /// The sections of a project, in order.
  pub fn sections(&self, project: ProjectId) -> Result<Vec<Section>> {
    let mut statement = self.connection.prepare(&format!(
      "SELECT {SECTION_COLUMNS} FROM sections WHERE project_id = ?1 ORDER BY position"
    ))?;
    let rows = statement.query_map([project.to_string()], section_from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
  }

  pub fn section(&self, id: SectionId) -> Result<Section> {
    self
      .connection
      .query_row(
        &format!("SELECT {SECTION_COLUMNS} FROM sections WHERE id = ?1"),
        [id.to_string()],
        section_from_row,
      )
      .optional()?
      .ok_or(Error::NotFound(Entity::Section))
  }

  /// Adds a section after the last one of the project.
  pub fn create_section(&mut self, project: ProjectId, name: &str) -> Result<Section> {
    let name = validate::line(Field::SectionName, name)?;
    let now = time::now();
    let transaction = self.write()?;
    if !exists(&transaction, Ordered::Projects, &project.to_string())? {
      return Err(Error::NotFound(Entity::Project));
    }
    let section = Section {
      id: SectionId::new(),
      project_id: project,
      name,
      position: next_position(&transaction, Ordered::Sections, Some(&project.to_string()))?,
      collapsed: false,
      created_at: now,
      updated_at: now,
    };
    transaction.execute(
      &format!("INSERT INTO sections ({SECTION_COLUMNS}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)"),
      params![
        section.id.to_string(),
        project.to_string(),
        section.name,
        section.position,
        time::to_text(now),
        time::to_text(now),
        section.collapsed
      ],
    )?;
    transaction.commit()?;
    Ok(section)
  }

  pub fn rename_section(&mut self, id: SectionId, name: &str) -> Result<()> {
    let name = validate::line(Field::SectionName, name)?;
    self.rename(Ordered::Sections, &id.to_string(), &name)
  }

  /// Deletes the section with all its tasks, permanently.
  pub fn delete_section(&mut self, id: SectionId) -> Result<()> {
    self.delete(Ordered::Sections, &id.to_string())
  }

  /// What deleting the section would remove.
  pub fn section_deletion(&self, id: SectionId) -> Result<DeletionImpact> {
    self.section(id)?;
    let tasks = self.connection.query_row(
      "SELECT count(*) FROM tasks WHERE section_id = ?1",
      [id.to_string()],
      |row| count(row, 0),
    )?;
    Ok(DeletionImpact { sections: 1, tasks })
  }

  pub fn move_section(&mut self, id: SectionId, direction: Direction) -> Result<bool> {
    self.move_item(Ordered::Sections, &id.to_string(), direction)
  }

  /// Shows only the header of the section (`true`) or its tasks too. This is
  /// display state: `updated_at` keeps the last change to the content.
  pub fn set_section_collapsed(&mut self, id: SectionId, collapsed: bool) -> Result<()> {
    let transaction = self.write()?;
    let changed = transaction.execute(
      "UPDATE sections SET collapsed = ?2 WHERE id = ?1",
      params![id.to_string(), collapsed],
    )?;
    found(changed, Entity::Section)?;
    transaction.commit()?;
    Ok(())
  }

  /// Collapses or expands every section of the project at once.
  pub fn set_sections_collapsed(&mut self, project: ProjectId, collapsed: bool) -> Result<()> {
    let transaction = self.write()?;
    if !exists(&transaction, Ordered::Projects, &project.to_string())? {
      return Err(Error::NotFound(Entity::Project));
    }
    transaction.execute(
      "UPDATE sections SET collapsed = ?2 WHERE project_id = ?1 AND collapsed != ?2",
      params![project.to_string(), collapsed],
    )?;
    transaction.commit()?;
    Ok(())
  }

  // Tasks

  pub fn task(&self, id: TaskId) -> Result<Task> {
    self
      .connection
      .query_row(
        &format!("SELECT {TASK_COLUMNS} FROM tasks WHERE id = ?1"),
        [id.to_string()],
        task_from_row,
      )
      .optional()?
      .ok_or(Error::NotFound(Entity::Task))
  }

  /// Every task of a section, pending and completed, in position order.
  pub fn section_tasks(&self, section: SectionId) -> Result<Vec<Task>> {
    let mut statement = self.connection.prepare(&format!(
      "SELECT {TASK_COLUMNS} FROM tasks WHERE section_id = ?1 ORDER BY position"
    ))?;
    let rows = statement.query_map([section.to_string()], task_from_row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
  }

  /// Adds a pending task after the last one of the section.
  pub fn create_task(
    &mut self,
    section: SectionId,
    title: &str,
    description: Option<&str>,
  ) -> Result<Task> {
    let title = validate::line(Field::TaskTitle, title)?;
    let description = validate::description(description)?;
    let now = time::now();
    let transaction = self.write()?;
    if !exists(&transaction, Ordered::Sections, &section.to_string())? {
      return Err(Error::NotFound(Entity::Section));
    }
    let task = Task {
      id: TaskId::new(),
      section_id: section,
      title,
      description,
      completed_at: None,
      position: next_position(&transaction, Ordered::Tasks, Some(&section.to_string()))?,
      created_at: now,
      updated_at: now,
    };
    transaction.execute(
      &format!("INSERT INTO tasks ({TASK_COLUMNS}) VALUES (?1, ?2, ?3, ?4, NULL, ?5, ?6, ?7)"),
      params![
        task.id.to_string(),
        section.to_string(),
        task.title,
        task.description,
        task.position,
        time::to_text(now),
        time::to_text(now)
      ],
    )?;
    transaction.commit()?;
    Ok(task)
  }

  /// Replaces the title and the description of a task.
  pub fn edit_task(&mut self, id: TaskId, title: &str, description: Option<&str>) -> Result<()> {
    let title = validate::line(Field::TaskTitle, title)?;
    let description = validate::description(description)?;
    let changed = self.connection.execute(
      "UPDATE tasks SET title = ?1, description = ?2, updated_at = ?3 WHERE id = ?4",
      params![
        title,
        description,
        time::to_text(time::now()),
        id.to_string()
      ],
    )?;
    found(changed, Entity::Task)
  }

  /// Marks a pending task completed and records when. A completed task is
  /// left as it is.
  pub fn complete_task(&mut self, id: TaskId) -> Result<()> {
    let now = time::to_text(time::now());
    self.set_completion(
      id,
      "UPDATE tasks SET completed_at = ?1, updated_at = ?1 WHERE id = ?2 AND completed_at IS NULL",
      &now,
    )
  }

  /// Returns a completed task to the pending list, at its original place.
  pub fn restore_task(&mut self, id: TaskId) -> Result<()> {
    let now = time::to_text(time::now());
    self.set_completion(
      id,
      "UPDATE tasks SET completed_at = NULL, updated_at = ?1 WHERE id = ?2 AND completed_at IS NOT NULL",
      &now,
    )
  }

  /// Completes a pending task or restores a completed one; returns whether
  /// the task is completed afterwards.
  pub fn toggle_task(&mut self, id: TaskId) -> Result<bool> {
    if self.task(id)?.is_completed() {
      self.restore_task(id)?;
      Ok(false)
    } else {
      self.complete_task(id)?;
      Ok(true)
    }
  }

  /// Deletes the task permanently.
  pub fn delete_task(&mut self, id: TaskId) -> Result<()> {
    self.delete(Ordered::Tasks, &id.to_string())
  }

  /// Moves a pending task past its pending neighbor; completed tasks are not
  /// reordered.
  pub fn move_task(&mut self, id: TaskId, direction: Direction) -> Result<bool> {
    self.move_item(Ordered::Tasks, &id.to_string(), direction)
  }

  // Views

  /// The project with its sections and their pending and completed tasks.
  pub fn project_view(&self, id: ProjectId) -> Result<ProjectView> {
    let project = self.project(id)?;
    let mut sections: Vec<SectionView> = self
      .sections(id)?
      .into_iter()
      .map(|section| SectionView {
        section,
        active: Vec::new(),
        completed: Vec::new(),
      })
      .collect();
    let mut statement = self.connection.prepare(
      "SELECT t.id, t.section_id, t.title, t.description, t.completed_at, t.position,
         t.created_at, t.updated_at
       FROM tasks t JOIN sections s ON s.id = t.section_id
       WHERE s.project_id = ?1 ORDER BY t.position",
    )?;
    let tasks = statement.query_map([id.to_string()], task_from_row)?;
    for task in tasks {
      let task = task?;
      if let Some(view) = sections
        .iter_mut()
        .find(|view| view.section.id == task.section_id)
      {
        if task.is_completed() {
          view.completed.push(task);
        } else {
          view.active.push(task);
        }
      }
    }
    for view in &mut sections {
      view
        .completed
        .sort_by_key(|task| std::cmp::Reverse(task.completed_at));
    }
    Ok(ProjectView { project, sections })
  }

  /// Pending and completed tasks of every project.
  pub fn totals(&self) -> Result<Counts> {
    Ok(self.connection.query_row(
      "SELECT
         COALESCE(SUM(CASE WHEN completed_at IS NULL THEN 1 ELSE 0 END), 0),
         COALESCE(SUM(CASE WHEN completed_at IS NOT NULL THEN 1 ELSE 0 END), 0)
       FROM tasks",
      [],
      |row| {
        Ok(Counts {
          pending: count(row, 0)?,
          completed: count(row, 1)?,
        })
      },
    )?)
  }

  /// Every section a task can be added to, in project then section order.
  pub fn destinations(&self) -> Result<Vec<Destination>> {
    let mut statement = self.connection.prepare(
      "SELECT s.id, s.project_id, s.name, s.position, s.created_at, s.updated_at, s.collapsed,
         p.name
       FROM sections s JOIN projects p ON p.id = s.project_id
       ORDER BY p.position, s.position",
    )?;
    let rows = statement.query_map([], |row| {
      Ok(Destination {
        section: section_from_row(row)?,
        project_name: row.get(7)?,
      })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
  }

  // Shared operations

  pub(crate) fn write(&mut self) -> Result<Transaction<'_>> {
    Ok(
      self
        .connection
        .transaction_with_behavior(TransactionBehavior::Immediate)?,
    )
  }

  fn rename(&mut self, table: Ordered, id: &str, name: &str) -> Result<()> {
    let changed = self.connection.execute(
      &format!(
        "UPDATE {} SET name = ?1, updated_at = ?2 WHERE id = ?3",
        table.name()
      ),
      params![name, time::to_text(time::now()), id],
    )?;
    found(changed, table.entity())
  }

  fn delete(&mut self, table: Ordered, id: &str) -> Result<()> {
    let transaction = self.write()?;
    let (parent, position) = parent_and_position(&transaction, table, id)?;
    transaction.execute(&format!("DELETE FROM {} WHERE id = ?1", table.name()), [id])?;
    // Close the gap, so positions stay 0..n.
    transaction.execute(
      &format!(
        "UPDATE {} SET position = position - 1 WHERE {} IS ?1 AND position > ?2",
        table.name(),
        table.parent()
      ),
      params![parent, position],
    )?;
    transaction.commit()?;
    Ok(())
  }

  fn move_item(&mut self, table: Ordered, id: &str, direction: Direction) -> Result<bool> {
    let transaction = self.write()?;
    let (parent, position) = parent_and_position(&transaction, table, id)?;
    let movable = table.movable_filter();
    let is_movable: bool = transaction.query_row(
      &format!(
        "SELECT count(*) > 0 FROM {} WHERE id = ?1 {movable}",
        table.name()
      ),
      [id],
      |row| row.get(0),
    )?;
    if !is_movable {
      return Ok(false);
    }
    let (comparison, order) = match direction {
      Direction::Up => ("<", "DESC"),
      Direction::Down => (">", "ASC"),
    };
    let neighbor: Option<(String, u32)> = transaction
      .query_row(
        &format!(
          "SELECT id, position FROM {} WHERE {} IS ?1 AND position {comparison} ?2 {movable}
           ORDER BY position {order} LIMIT 1",
          table.name(),
          table.parent()
        ),
        params![parent, position],
        |row| Ok((row.get(0)?, row.get(1)?)),
      )
      .optional()?;
    let Some((neighbor_id, neighbor_position)) = neighbor else {
      return Ok(false);
    };
    let swap = format!("UPDATE {} SET position = ?1 WHERE id = ?2", table.name());
    transaction.execute(&swap, params![neighbor_position, id])?;
    transaction.execute(&swap, params![position, neighbor_id])?;
    transaction.commit()?;
    Ok(true)
  }

  fn set_completion(&mut self, id: TaskId, statement: &str, now: &str) -> Result<()> {
    let changed = self
      .connection
      .execute(statement, params![now, id.to_string()])?;
    if changed == 0 {
      // Already in that state, or gone.
      self.task(id)?;
    }
    Ok(())
  }
}

/// The ordered tables and how their rows are grouped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ordered {
  Projects,
  Sections,
  Tasks,
}

impl Ordered {
  fn name(self) -> &'static str {
    match self {
      Self::Projects => "projects",
      Self::Sections => "sections",
      Self::Tasks => "tasks",
    }
  }

  /// The column that groups the rows whose positions run 0..n. Projects form
  /// one group, so theirs is the constant `NULL` (`NULL IS NULL` holds).
  fn parent(self) -> &'static str {
    match self {
      Self::Projects => "NULL",
      Self::Sections => "project_id",
      Self::Tasks => "section_id",
    }
  }

  /// Extra condition on the rows that take part in reordering.
  fn movable_filter(self) -> &'static str {
    match self {
      Self::Projects | Self::Sections => "",
      Self::Tasks => "AND completed_at IS NULL",
    }
  }

  fn entity(self) -> Entity {
    match self {
      Self::Projects => Entity::Project,
      Self::Sections => Entity::Section,
      Self::Tasks => Entity::Task,
    }
  }
}

fn configure(connection: &Connection) -> rusqlite::Result<()> {
  connection.busy_timeout(BUSY_TIMEOUT)?;
  connection.pragma_update(None, "foreign_keys", true)?;
  let mode: String =
    connection.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
  if !mode.eq_ignore_ascii_case("wal") {
    log::warn!("SQLite kept the {mode} journal mode instead of WAL");
  }
  Ok(())
}

/// Maps "this is not a database" and "the database is damaged" to a
/// [`Error::Corrupted`] that names the file.
pub(crate) fn storage_error(error: rusqlite::Error, path: &Path) -> Error {
  match error.sqlite_error_code() {
    Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => Error::Corrupted {
      path: path.to_owned(),
      detail: error.to_string(),
    },
    _ => Error::Database(error),
  }
}

/// The database holds the user's tasks: readable by the user alone. SQLite
/// creates the file with the process umask, so the mode is set after opening.
fn restrict_permissions(path: &Path) {
  for suffix in ["", "-wal", "-shm"] {
    let mut file = path.as_os_str().to_owned();
    file.push(suffix);
    let file = PathBuf::from(file);
    if file.exists()
      && let Err(error) = fs::set_permissions(&file, fs::Permissions::from_mode(0o600))
    {
      log::warn!("cannot make {} private: {error}", file.display());
    }
  }
}

fn read_data_version(connection: &Connection) -> Result<i64> {
  Ok(connection.pragma_query_value(None, "data_version", |row| row.get(0))?)
}

fn found(changed: usize, entity: Entity) -> Result<()> {
  if changed == 0 {
    Err(Error::NotFound(entity))
  } else {
    Ok(())
  }
}

fn exists(transaction: &Transaction<'_>, table: Ordered, id: &str) -> Result<bool> {
  Ok(transaction.query_row(
    &format!("SELECT count(*) > 0 FROM {} WHERE id = ?1", table.name()),
    [id],
    |row| row.get(0),
  )?)
}

fn next_position(
  transaction: &Transaction<'_>,
  table: Ordered,
  parent: Option<&str>,
) -> Result<u32> {
  Ok(transaction.query_row(
    &format!(
      "SELECT COALESCE(MAX(position) + 1, 0) FROM {} WHERE {} IS ?1",
      table.name(),
      table.parent()
    ),
    [parent],
    |row| row.get(0),
  )?)
}

fn parent_and_position(
  transaction: &Transaction<'_>,
  table: Ordered,
  id: &str,
) -> Result<(Option<String>, u32)> {
  transaction
    .query_row(
      &format!(
        "SELECT {}, position FROM {} WHERE id = ?1",
        table.parent(),
        table.name()
      ),
      [id],
      |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()?
    .ok_or(Error::NotFound(table.entity()))
}

/// A `count(*)` or `SUM` column; SQLite returns them as signed integers.
pub(crate) fn count(row: &Row<'_>, index: usize) -> rusqlite::Result<usize> {
  let value: i64 = row.get(index)?;
  usize::try_from(value).map_err(|error| {
    rusqlite::Error::FromSqlConversionFailure(index, Type::Integer, Box::new(error))
  })
}

fn parsed<T: FromStr>(row: &Row<'_>, index: usize) -> rusqlite::Result<T> {
  let text: String = row.get(index)?;
  text.parse().map_err(|_| conversion_error(index, &text))
}

fn timestamp(row: &Row<'_>, index: usize) -> rusqlite::Result<DateTime<Utc>> {
  let text: String = row.get(index)?;
  time::from_text(&text).ok_or_else(|| conversion_error(index, &text))
}

fn optional_timestamp(row: &Row<'_>, index: usize) -> rusqlite::Result<Option<DateTime<Utc>>> {
  let text: Option<String> = row.get(index)?;
  text
    .map(|text| time::from_text(&text).ok_or_else(|| conversion_error(index, &text)))
    .transpose()
}

fn conversion_error(index: usize, text: &str) -> rusqlite::Error {
  rusqlite::Error::FromSqlConversionFailure(
    index,
    Type::Text,
    format!("invalid value {text:?}").into(),
  )
}

fn project_from_row(row: &Row<'_>) -> rusqlite::Result<Project> {
  Ok(Project {
    id: parsed(row, 0)?,
    name: row.get(1)?,
    position: row.get(2)?,
    created_at: timestamp(row, 3)?,
    updated_at: timestamp(row, 4)?,
  })
}

fn section_from_row(row: &Row<'_>) -> rusqlite::Result<Section> {
  Ok(Section {
    id: parsed(row, 0)?,
    project_id: parsed(row, 1)?,
    name: row.get(2)?,
    position: row.get(3)?,
    created_at: timestamp(row, 4)?,
    updated_at: timestamp(row, 5)?,
    collapsed: row.get(6)?,
  })
}

fn task_from_row(row: &Row<'_>) -> rusqlite::Result<Task> {
  Ok(Task {
    id: parsed(row, 0)?,
    section_id: parsed(row, 1)?,
    title: row.get(2)?,
    description: row.get(3)?,
    completed_at: optional_timestamp(row, 4)?,
    position: row.get(5)?,
    created_at: timestamp(row, 6)?,
    updated_at: timestamp(row, 7)?,
  })
}
