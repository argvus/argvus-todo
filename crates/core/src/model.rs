//! The project → section → task model.
//!
//! Identifiers are random UUIDs: they stay the same across restarts, backups,
//! exports and machines, so a JSON export keeps every parent-child relation
//! without depending on SQLite row numbers.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
use uuid::Uuid;

macro_rules! identifier {
  ($(#[$meta:meta])* $name:ident) => {
    $(#[$meta])*
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
    #[serde(transparent)]
    pub struct $name(Uuid);

    impl $name {
      /// A new, random identifier.
      pub fn new() -> Self {
        Self(Uuid::new_v4())
      }

      pub fn as_uuid(&self) -> Uuid {
        self.0
      }
    }

    impl Default for $name {
      fn default() -> Self {
        Self::new()
      }
    }

    impl From<Uuid> for $name {
      fn from(value: Uuid) -> Self {
        Self(value)
      }
    }

    impl fmt::Display for $name {
      fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.hyphenated().fmt(formatter)
      }
    }

    impl FromStr for $name {
      type Err = uuid::Error;

      fn from_str(text: &str) -> Result<Self, Self::Err> {
        Uuid::parse_str(text).map(Self)
      }
    }
  };
}

identifier!(
  /// Identifier of a [`Project`].
  ProjectId
);
identifier!(
  /// Identifier of a [`Section`].
  SectionId
);
identifier!(
  /// Identifier of a [`Task`].
  TaskId
);

/// An independent collection of work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
  pub id: ProjectId,
  pub name: String,
  /// Order among the projects, from 0.
  pub position: u32,
  pub created_at: DateTime<Utc>,
  pub updated_at: DateTime<Utc>,
}

/// A group of related tasks inside a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
  pub id: SectionId,
  pub project_id: ProjectId,
  pub name: String,
  /// Order among the sections of the project, from 0.
  pub position: u32,
  /// Whether the section shows only its header, hiding its tasks.
  pub collapsed: bool,
  pub created_at: DateTime<Utc>,
  pub updated_at: DateTime<Utc>,
}

/// A unit of work inside a section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
  pub id: TaskId,
  pub section_id: SectionId,
  pub title: String,
  pub description: Option<String>,
  /// When the task was completed; `None` while it is pending. This is the
  /// only record of completion, so the two can never disagree.
  pub completed_at: Option<DateTime<Utc>>,
  /// Order among all the tasks of the section, from 0. A completed task keeps
  /// its position, so restoring it puts it back where it was.
  pub position: u32,
  pub created_at: DateTime<Utc>,
  pub updated_at: DateTime<Utc>,
}

impl Task {
  pub fn is_completed(&self) -> bool {
    self.completed_at.is_some()
  }
}

/// Pending and completed tasks of a project, a section or the whole database.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
  pub pending: usize,
  pub completed: usize,
}

impl Counts {
  pub fn total(&self) -> usize {
    self.pending + self.completed
  }

  /// How much is completed, rounded. 100 only when nothing is pending, and 0
  /// only when nothing is completed.
  pub fn percent_complete(&self) -> usize {
    self.progress(100)
  }

  /// The completed part on a scale of `length` steps. A bar drawn with it is
  /// full only when nothing is pending, and empty only when nothing is
  /// completed.
  pub fn progress(&self, length: usize) -> usize {
    let total = self.total();
    if self.completed == 0 {
      return 0;
    }
    if self.pending == 0 {
      return length;
    }
    let steps = (self.completed * length + total / 2) / total;
    steps.clamp(1, length.saturating_sub(1).max(1))
  }
}

/// A project with its task counts, as the project list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectSummary {
  pub project: Project,
  pub counts: Counts,
}

/// A section with its tasks split into pending and completed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionView {
  pub section: Section,
  /// Pending tasks, in their order.
  pub active: Vec<Task>,
  /// Completed tasks, the most recently completed first.
  pub completed: Vec<Task>,
}

impl SectionView {
  pub fn counts(&self) -> Counts {
    Counts {
      pending: self.active.len(),
      completed: self.completed.len(),
    }
  }
}

/// Everything an interface shows for the selected project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectView {
  pub project: Project,
  pub sections: Vec<SectionView>,
}

impl ProjectView {
  pub fn counts(&self) -> Counts {
    self
      .sections
      .iter()
      .map(SectionView::counts)
      .fold(Counts::default(), |total, counts| Counts {
        pending: total.pending + counts.pending,
        completed: total.completed + counts.completed,
      })
  }

  /// The task with this ID, pending or completed.
  pub fn task(&self, id: TaskId) -> Option<&Task> {
    self
      .sections
      .iter()
      .flat_map(|section| section.active.iter().chain(&section.completed))
      .find(|task| task.id == id)
  }

  pub fn section(&self, id: SectionId) -> Option<&SectionView> {
    self
      .sections
      .iter()
      .find(|section| section.section.id == id)
  }
}

/// What a permanent deletion removes, shown in the confirmation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DeletionImpact {
  pub sections: usize,
  pub tasks: usize,
}

/// A section that a new task can be added to, with its project's name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Destination {
  pub project_name: String,
  pub section: Section,
}

/// Where a reordered item moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
  Up,
  Down,
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn identifiers_round_trip_through_text() {
    let project_id = ProjectId::new();
    let parsed: ProjectId = project_id.to_string().parse().expect("valid UUID");
    assert_eq!(parsed, project_id);
    assert!("not-a-uuid".parse::<TaskId>().is_err());
  }

  #[test]
  fn counts_add_up_across_sections() {
    let counts = Counts {
      pending: 2,
      completed: 3,
    };
    assert_eq!(counts.total(), 5);
  }

  #[test]
  fn progress_is_whole_only_when_nothing_is_pending() {
    for (pending, completed, percent) in [
      (0, 0, 0),
      (5, 0, 0),
      (2, 25, 93),
      (1, 999, 99),
      (999, 1, 1),
      (0, 3, 100),
    ] {
      assert_eq!(
        Counts { pending, completed }.percent_complete(),
        percent,
        "{pending} pending, {completed} completed"
      );
    }
  }

  #[test]
  fn a_progress_bar_always_shows_what_is_left() {
    for (pending, completed, steps) in [(1, 999, 9), (999, 1, 1), (0, 1, 10), (0, 0, 0)] {
      assert_eq!(
        Counts { pending, completed }.progress(10),
        steps,
        "{pending} pending, {completed} completed"
      );
    }
  }
}
