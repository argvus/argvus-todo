//! The keys shown in the footer, for the row under the cursor, and the full
//! list shown by `?`. They match the keys `app.rs` handles.

use crate::app::{App, BoardRow, Overlay, Page, Pane};
use argvus_todo_core::texts::Texts;

/// `(key, translated label)` pairs for the footer.
pub fn footer(app: &App) -> Vec<(&'static str, String)> {
  let texts = &app.texts;
  let hint = |key: &'static str, label: &str| (key, texts.tr(label));
  match &app.overlay {
    Some(Overlay::Help) => return vec![hint("Esc", "hint.close")],
    Some(Overlay::Description { .. }) => {
      return vec![
        hint("↑↓", "hint.scroll"),
        hint("E", "hint.description"),
        hint("Esc", "hint.close"),
      ];
    }
    Some(Overlay::Confirm(_)) => {
      return vec![
        hint("↑↓", "hint.navigate"),
        hint("Enter", "hint.select"),
        hint("Esc", "hint.cancel"),
      ];
    }
    // The editor shows its own keys on its border.
    Some(Overlay::Edit { .. }) => return Vec::new(),
    None => {}
  }
  match app.page {
    Page::Backups => vec![
      hint("↑↓", "hint.navigate"),
      hint("Enter", "hint.select"),
      hint("c", "hint.create_backup"),
      hint("x", "hint.export"),
      hint("Esc", "hint.back"),
    ],
    Page::Settings => vec![
      hint("↑↓", "hint.navigate"),
      hint("Enter", "hint.change"),
      hint("Esc", "hint.back"),
    ],
    Page::Main => main_footer(app, texts),
  }
}

fn main_footer(app: &App, texts: &Texts) -> Vec<(&'static str, String)> {
  let hint = |key: &'static str, label: &str| (key, texts.tr(label));
  let mut hints = vec![hint("↑↓", "hint.navigate")];
  match app.focus {
    Pane::Projects => {
      if app.project_index() < app.projects.len() {
        hints.extend([
          hint("Enter", "hint.open"),
          hint("n", "hint.new_project"),
          hint("e", "hint.rename"),
          hint("d", "hint.delete"),
          hint("J/K", "hint.move"),
        ]);
      } else {
        // The "New project" row.
        hints.push(hint("Enter", "hint.new_project"));
      }
    }
    Pane::Board => match app.board_selection() {
      Some(BoardRow::Task(_)) => hints.extend([
        hint("Space", "hint.complete"),
        hint("n", "hint.new_task"),
        hint("e", "hint.edit"),
        hint("E", "hint.description"),
        hint("v", "hint.view_description"),
        hint("c", "hint.collapse_section"),
        hint("d", "hint.delete"),
        hint("J/K", "hint.move"),
      ]),
      Some(BoardRow::CompletedTask(_)) => hints.extend([
        hint("Space", "hint.restore"),
        hint("e", "hint.edit"),
        hint("v", "hint.view_description"),
        hint("d", "hint.delete"),
      ]),
      Some(BoardRow::Section(_)) => hints.extend([
        hint("c", "hint.collapse_section"),
        hint("C", "hint.collapse_all"),
        hint("n", "hint.new_task"),
        hint("s", "hint.new_section"),
        hint("e", "hint.rename"),
        hint("d", "hint.delete"),
        hint("J/K", "hint.move"),
      ]),
      Some(BoardRow::Completed(_)) => hints.push(hint("Enter", "hint.expand")),
      Some(BoardRow::AddTask(_)) => hints.push(hint("Enter", "hint.new_task")),
      Some(BoardRow::AddSection) => hints.push(hint("Enter", "hint.new_section")),
      Some(BoardRow::NoPending(_)) | None => {}
    },
  }
  hints.extend([
    hint("Tab", "hint.switch_pane"),
    hint("b", "hint.backups"),
    hint(",", "hint.settings"),
    hint("?", "hint.help"),
    hint("q", "hint.quit"),
  ]);
  hints
}

/// Every key, one per line, for the help popup.
pub fn help_lines(texts: &Texts) -> Vec<String> {
  [
    ("↑ ↓  j k", "hint.navigate"),
    ("Tab  ← →", "hint.switch_pane"),
    ("Enter", "hint.open"),
    ("Space", "hint.complete_or_restore"),
    ("n", "hint.new_task"),
    ("s", "hint.new_section"),
    ("p", "hint.new_project"),
    ("e  F2", "hint.edit"),
    ("E", "hint.description"),
    ("v", "hint.view_description"),
    ("c", "hint.collapse_section"),
    ("C", "hint.collapse_all"),
    ("d  Delete", "hint.delete"),
    ("J K  Alt+↑ ↓", "hint.move"),
    ("b", "hint.backups"),
    (",", "hint.settings"),
    ("Esc", "hint.back"),
    ("q", "hint.quit"),
  ]
  .iter()
  .map(|(keys, label)| format!("{keys:<14} {}", texts.tr(label)))
  .collect()
}
