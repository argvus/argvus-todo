//! The rows of an open project, in display order. Both interfaces show the
//! same list, so a section looks the same in the window and in the terminal.

use crate::model::{ProjectView, SectionId, Task, TaskId};
use crate::search::Query;

/// A row of the open project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoardRow {
  Section(SectionId),
  Task(TaskId),
  /// "No pending tasks": information only, never selected.
  NoPending(SectionId),
  AddTask(SectionId),
  /// The "Completed (n)" toggle of a section; only when it has completed tasks.
  Completed(SectionId),
  CompletedTask(TaskId),
  AddSection,
}

impl BoardRow {
  pub fn is_selectable(self) -> bool {
    !matches!(self, Self::NoPending(_))
  }

  /// The section this row belongs to, when it names one directly.
  pub fn section(self) -> Option<SectionId> {
    match self {
      Self::Section(id) | Self::NoPending(id) | Self::AddTask(id) | Self::Completed(id) => Some(id),
      Self::Task(_) | Self::CompletedTask(_) | Self::AddSection => None,
    }
  }

  /// The task of a task row, pending or completed.
  pub fn task(self) -> Option<TaskId> {
    match self {
      Self::Task(id) | Self::CompletedTask(id) => Some(id),
      _ => None,
    }
  }
}

/// Every row of `view`; `completed_shown` says whether a section's Completed
/// area is open. A collapsed section shows only its header.
pub fn rows(view: &ProjectView, completed_shown: impl Fn(SectionId) -> bool) -> Vec<BoardRow> {
  let mut rows = Vec::new();
  for section in &view.sections {
    let id = section.section.id;
    rows.push(BoardRow::Section(id));
    if section.section.collapsed {
      continue;
    }
    if section.active.is_empty() {
      rows.push(BoardRow::NoPending(id));
    }
    rows.extend(section.active.iter().map(|task| BoardRow::Task(task.id)));
    rows.push(BoardRow::AddTask(id));
    if !section.completed.is_empty() {
      rows.push(BoardRow::Completed(id));
      if completed_shown(id) {
        rows.extend(
          section
            .completed
            .iter()
            .map(|task| BoardRow::CompletedTask(task.id)),
        );
      }
    }
  }
  rows.push(BoardRow::AddSection);
  rows
}

/// The rows of `view` that `query` finds, under their sections. A section
/// found by its name keeps all its tasks. Collapsed sections and Completed
/// areas show what was found in them, and the rows that add items are left out.
pub fn search_rows(view: &ProjectView, query: &Query) -> Vec<BoardRow> {
  let mut rows = Vec::new();
  for section in &view.sections {
    let id = section.section.id;
    // A task also counts the words of its section, so a section found by its
    // name finds all of its tasks here.
    let found = |tasks: &[Task], row: fn(TaskId) -> BoardRow| -> Vec<BoardRow> {
      tasks
        .iter()
        .filter(|task| query.matches_task(&section.section, task))
        .map(|task| row(task.id))
        .collect()
    };
    let active = found(&section.active, BoardRow::Task);
    let completed = found(&section.completed, BoardRow::CompletedTask);
    if active.is_empty() && completed.is_empty() && !query.matches_section(&section.section) {
      continue;
    }
    rows.push(BoardRow::Section(id));
    rows.extend(active);
    if !completed.is_empty() {
      rows.push(BoardRow::Completed(id));
      rows.extend(completed);
    }
  }
  rows
}

/// The first of `rows`, from [`search_rows`], that `query` itself finds: not
/// a section shown only because of its tasks.
pub fn first_match(view: &ProjectView, rows: &[BoardRow], query: &Query) -> Option<BoardRow> {
  rows
    .iter()
    .find(|row| match row {
      BoardRow::Section(id) => view
        .section(*id)
        .is_some_and(|section| query.matches_section(&section.section)),
      _ => row.task().is_some(),
    })
    .copied()
}

/// `row` when it is in `rows`; else the row that hides it: the Completed area
/// or the header of its section.
pub fn visible_or_parent(view: &ProjectView, rows: &[BoardRow], row: BoardRow) -> Option<BoardRow> {
  let section = section_of(view, row)?;
  [
    row,
    BoardRow::Completed(section),
    BoardRow::Section(section),
  ]
  .into_iter()
  // A pending task is never in the Completed area.
  .filter(|candidate| {
    !matches!(
      (row, candidate),
      (BoardRow::Task(_), BoardRow::Completed(_))
    )
  })
  .find(|candidate| rows.contains(candidate))
}

/// Whether every section of `view` is collapsed; `false` without sections.
pub fn all_collapsed(view: &ProjectView) -> bool {
  !view.sections.is_empty()
    && view
      .sections
      .iter()
      .all(|section| section.section.collapsed)
}

/// What the "collapse or expand all" toggle sets: it collapses every section
/// while any is open, and expands them all once every one is collapsed.
pub fn collapse_all_target(view: &ProjectView) -> bool {
  !all_collapsed(view)
}

/// The section of `row` inside `view`, also for task rows.
pub fn section_of(view: &ProjectView, row: BoardRow) -> Option<SectionId> {
  row
    .section()
    .or_else(|| {
      row
        .task()
        .and_then(|id| view.task(id))
        .map(|task| task.section_id)
    })
    .or_else(|| view.sections.last().map(|section| section.section.id))
}

/// Where the cursor goes when `previous` is no longer in `rows` (the task was
/// completed or deleted): the row now at `index`, else the nearest above.
pub fn nearest(rows: &[BoardRow], index: usize) -> Option<BoardRow> {
  if rows.is_empty() {
    return None;
  }
  let start = index.min(rows.len() - 1);
  rows[start..]
    .iter()
    .chain(rows[..start].iter().rev())
    .find(|row| row.is_selectable())
    .copied()
}
