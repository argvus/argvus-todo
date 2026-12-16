//! The rows of an open project, in display order. Both interfaces show the
//! same list, so a section looks the same in the window and in the terminal.

use crate::model::{ProjectView, SectionId, TaskId};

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
