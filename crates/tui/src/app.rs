//! State and key handling of the TUI. Every change goes through the shared
//! `Store`; this module only decides which operation a key asks for and keeps
//! the selection on the same item, by its ID, when the data is reloaded.

use crate::markdown::{self, Palette};
use argvus_todo_core::backup::{self, BackupEntry, BackupKind};
pub use argvus_todo_core::board::{self, BoardRow};
use argvus_todo_core::config::Config;
use argvus_todo_core::export;
use argvus_todo_core::paths::{self, Paths};
use argvus_todo_core::prompts::{self, Prompt};
use argvus_todo_core::texts::Texts;
use argvus_todo_core::{
  Counts, Direction, Error, ProjectId, ProjectSummary, ProjectView, SectionId, Store, TaskId,
};
use argvus_tui::confirm::{ConfirmOutcome, ConfirmState};
use argvus_tui::text_editor::{EditorOutcome, TextEditor};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flow {
  Continue,
  Quit,
}

/// The pane that has the keyboard on the main page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
  Projects,
  Board,
}

/// A row of the project list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectRow {
  Project(ProjectId),
  New,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
  Main,
  Backups,
  Settings,
}

/// What a text editor saves into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditTarget {
  NewProject,
  RenameProject(ProjectId),
  NewSection(ProjectId),
  RenameSection(SectionId),
  NewTask(SectionId),
  TaskTitle(TaskId),
  TaskDescription(TaskId),
  ExportPath,
  ImportPath,
  RestorePath,
}

/// An operation waiting for confirmation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pending {
  DeleteProject(ProjectId),
  DeleteSection(SectionId),
  DeleteTask(TaskId),
  Restore(PathBuf),
  Import(PathBuf),
}

#[derive(Debug)]
pub struct Confirmation {
  pub pending: Pending,
  pub prompt: Prompt,
  pub state: ConfirmState,
}

/// A popup over the current page.
#[derive(Debug)]
pub enum Overlay {
  Edit {
    target: EditTarget,
    editor: TextEditor,
  },
  Confirm(Confirmation),
  Help,
  /// The description of a task, formatted and read-only; `scroll` is the
  /// first line shown.
  Description {
    task: TaskId,
    scroll: u16,
  },
}

/// A row of the backups page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackupRow {
  Create,
  ExportJson,
  ExportJsonTo,
  ImportJson,
  RestoreFile,
  Backup(usize),
}

/// A row of the settings page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsRow {
  Interface,
  ShowCompleted,
}

impl SettingsRow {
  pub const ALL: [Self; 2] = [Self::Interface, Self::ShowCompleted];
}

/// A message under the page: the result of the last operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Status {
  pub text: String,
  pub is_error: bool,
}

pub struct App {
  pub texts: Texts,
  pub store: Store,
  pub paths: Paths,
  pub config: Config,
  pub page: Page,
  pub overlay: Option<Overlay>,
  pub focus: Pane,
  pub projects: Vec<ProjectSummary>,
  /// Pending and completed tasks of every project, shown in the header.
  pub totals: Counts,
  /// The project under the cursor in the project list.
  pub view: Option<ProjectView>,
  pub backups: Vec<BackupEntry>,
  pub status: Option<Status>,
  project_selection: ProjectRow,
  board_selection: Option<BoardRow>,
  /// Index the board selection had, to land nearby when its row goes away
  /// (a completed task moves to the Completed area).
  board_index: usize,
  /// Sections whose Completed area the user opened or closed.
  completed_shown: HashMap<SectionId, bool>,
  backup_cursor: usize,
  settings_cursor: usize,
}

impl App {
  pub fn new(texts: Texts, store: Store, paths: Paths, config: Config) -> Self {
    let mut app = Self {
      texts,
      store,
      paths,
      config,
      page: Page::Main,
      overlay: None,
      focus: Pane::Projects,
      projects: Vec::new(),
      totals: Counts::default(),
      view: None,
      backups: Vec::new(),
      status: None,
      project_selection: ProjectRow::New,
      board_selection: None,
      board_index: 0,
      completed_shown: HashMap::new(),
      backup_cursor: 0,
      settings_cursor: 0,
    };
    app.reload();
    app
  }

  /// Reads everything again, keeping the selection on the same items.
  pub fn reload(&mut self) {
    match self
      .store
      .projects()
      .and_then(|projects| Ok((projects, self.store.totals()?)))
    {
      Ok((projects, totals)) => {
        self.projects = projects;
        self.totals = totals;
      }
      Err(error) => return self.fail(&error),
    }
    let selection_exists = match self.project_selection {
      ProjectRow::Project(id) => self.projects.iter().any(|summary| summary.project.id == id),
      ProjectRow::New => false,
    };
    if !selection_exists {
      self.project_selection = self.projects.first().map_or(ProjectRow::New, |summary| {
        ProjectRow::Project(summary.project.id)
      });
    }
    self.load_view();
    if self.page == Page::Backups {
      self.load_backups();
    }
  }

  /// Polls the database for changes made by the other interface.
  pub fn refresh_if_changed(&mut self) -> bool {
    match self.store.has_changed() {
      Ok(true) => {
        self.reload();
        true
      }
      Ok(false) => false,
      Err(error) => {
        self.fail(&error);
        true
      }
    }
  }

  fn load_view(&mut self) {
    self.view = match self.project_selection {
      ProjectRow::Project(id) => match self.store.project_view(id) {
        Ok(view) => Some(view),
        Err(error) => {
          self.fail(&error);
          None
        }
      },
      ProjectRow::New => None,
    };
    self.normalize_board_selection();
  }

  fn load_backups(&mut self) {
    match backup::list_backups(&self.paths.sqlite_backups_dir()) {
      Ok(entries) => self.backups = entries,
      Err(error) => self.fail(&error),
    }
    self.backup_cursor = self
      .backup_cursor
      .min(self.backup_rows().len().saturating_sub(1));
  }

  // Rows

  pub fn project_rows(&self) -> Vec<ProjectRow> {
    self
      .projects
      .iter()
      .map(|summary| ProjectRow::Project(summary.project.id))
      .chain([ProjectRow::New])
      .collect()
  }

  pub fn project_index(&self) -> usize {
    self
      .project_rows()
      .iter()
      .position(|row| *row == self.project_selection)
      .unwrap_or(0)
  }

  pub fn is_completed_shown(&self, section: SectionId) -> bool {
    self
      .completed_shown
      .get(&section)
      .copied()
      .unwrap_or(self.config.show_completed)
  }

  pub fn board_rows(&self) -> Vec<BoardRow> {
    self.view.as_ref().map_or_else(Vec::new, |view| {
      board::rows(view, |id| self.is_completed_shown(id))
    })
  }

  /// Index of the selected row among [`App::board_rows`].
  pub fn board_index(&self) -> Option<usize> {
    let selection = self.board_selection?;
    self.board_rows().iter().position(|row| *row == selection)
  }

  pub fn board_selection(&self) -> Option<BoardRow> {
    self.board_selection
  }

  fn normalize_board_selection(&mut self) {
    let rows = self.board_rows();
    if rows.is_empty() {
      self.board_selection = None;
      self.board_index = 0;
      return;
    }
    if let Some(index) = self
      .board_selection
      .and_then(|selection| rows.iter().position(|row| *row == selection))
    {
      self.board_index = index;
      return;
    }
    self.board_selection = board::nearest(&rows, self.board_index);
    self.board_index = self.board_index().unwrap_or(0);
  }

  pub fn backup_rows(&self) -> Vec<BackupRow> {
    [
      BackupRow::Create,
      BackupRow::ExportJson,
      BackupRow::ExportJsonTo,
      BackupRow::ImportJson,
      BackupRow::RestoreFile,
    ]
    .into_iter()
    .chain((0..self.backups.len()).map(BackupRow::Backup))
    .collect()
  }

  pub fn backup_cursor(&self) -> usize {
    self.backup_cursor
  }

  pub fn settings_cursor(&self) -> usize {
    self.settings_cursor
  }

  /// The section the selected board row belongs to.
  fn current_section(&self) -> Option<SectionId> {
    board::section_of(self.view.as_ref()?, self.board_selection?)
  }

  fn current_project(&self) -> Option<ProjectId> {
    self.view.as_ref().map(|view| view.project.id)
  }

  // Keys

  pub fn paste(&mut self, text: &str) {
    if let Some(Overlay::Edit { editor, .. }) = &mut self.overlay {
      editor.paste(text);
    }
  }

  pub fn key(&mut self, key: KeyEvent) -> Flow {
    if let Some(overlay) = self.overlay.take() {
      self.overlay_key(overlay, key);
      return Flow::Continue;
    }
    if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
      return Flow::Quit;
    }
    match self.page {
      Page::Main => self.main_key(key),
      Page::Backups => {
        self.backups_key(key);
        Flow::Continue
      }
      Page::Settings => {
        self.settings_key(key);
        Flow::Continue
      }
    }
  }

  fn overlay_key(&mut self, overlay: Overlay, key: KeyEvent) {
    match overlay {
      Overlay::Help => {}
      Overlay::Description { task, scroll } => self.description_key(task, scroll, key),
      Overlay::Edit { target, mut editor } => match editor.handle(key) {
        EditorOutcome::Pending => self.overlay = Some(Overlay::Edit { target, editor }),
        EditorOutcome::Cancelled => {}
        EditorOutcome::Saved(text) => {
          if !self.save_edit(target, &text) {
            // Keep the text so the user can correct it.
            self.overlay = Some(Overlay::Edit { target, editor });
          }
        }
      },
      Overlay::Confirm(mut confirmation) => match confirmation.state.handle(key.code) {
        ConfirmOutcome::Pending => self.overlay = Some(Overlay::Confirm(confirmation)),
        ConfirmOutcome::Cancelled => {}
        ConfirmOutcome::Confirmed => self.run_confirmed(confirmation.pending),
      },
    }
  }

  fn main_key(&mut self, key: KeyEvent) -> Flow {
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    match key.code {
      KeyCode::Char('q') => return Flow::Quit,
      KeyCode::Esc if self.focus == Pane::Board => self.focus = Pane::Projects,
      KeyCode::Esc => return Flow::Quit,
      KeyCode::Char('?') => self.overlay = Some(Overlay::Help),
      KeyCode::Char('b') => self.open_backups(),
      KeyCode::Char(',') => self.page = Page::Settings,
      KeyCode::Tab | KeyCode::BackTab => self.switch_pane(),
      KeyCode::Left => self.focus = Pane::Projects,
      KeyCode::Right if self.view.is_some() => self.focus = Pane::Board,
      KeyCode::Up if alt => self.move_selected(Direction::Up),
      KeyCode::Down if alt => self.move_selected(Direction::Down),
      KeyCode::Char('K') => self.move_selected(Direction::Up),
      KeyCode::Char('J') => self.move_selected(Direction::Down),
      KeyCode::Up | KeyCode::Char('k') => self.step(-1),
      KeyCode::Down | KeyCode::Char('j') => self.step(1),
      KeyCode::Home => self.step(isize::MIN / 2),
      KeyCode::End => self.step(isize::MAX / 2),
      KeyCode::Char('p') => self.edit(EditTarget::NewProject, ""),
      KeyCode::Char('n') if self.focus == Pane::Projects => self.edit(EditTarget::NewProject, ""),
      KeyCode::Char('n') => self.new_task(),
      KeyCode::Char('s') => self.new_section(),
      KeyCode::Char('e') | KeyCode::F(2) => self.edit_selected(),
      KeyCode::Char('E') => self.edit_description(),
      KeyCode::Char('d') | KeyCode::Delete => self.ask_delete(),
      KeyCode::Char(' ') => self.toggle_selected(),
      KeyCode::Char('c') => self.toggle_selected_section(),
      KeyCode::Char('C') => self.toggle_all_sections(),
      KeyCode::Char('v') => self.view_description(),
      KeyCode::Enter => self.activate(),
      _ => {}
    }
    Flow::Continue
  }

  fn switch_pane(&mut self) {
    self.focus = match self.focus {
      Pane::Projects if self.view.is_some() => Pane::Board,
      _ => Pane::Projects,
    };
  }

  fn step(&mut self, delta: isize) {
    match self.focus {
      Pane::Projects => {
        let rows = self.project_rows();
        let index = shifted(self.project_index(), delta, rows.len());
        if rows[index] != self.project_selection {
          self.project_selection = rows[index];
          self.board_selection = None;
          self.board_index = 0;
          self.load_view();
        }
      }
      Pane::Board => {
        let rows = self.board_rows();
        let selectable: Vec<usize> = (0..rows.len())
          .filter(|index| rows[*index].is_selectable())
          .collect();
        if selectable.is_empty() {
          return;
        }
        let current = self
          .board_index()
          .and_then(|index| selectable.iter().position(|candidate| *candidate == index))
          .unwrap_or(0);
        let next = selectable[shifted(current, delta, selectable.len())];
        self.board_selection = Some(rows[next]);
        self.board_index = next;
      }
    }
  }

  fn activate(&mut self) {
    match self.focus {
      Pane::Projects => match self.project_selection {
        ProjectRow::Project(_) => self.focus = Pane::Board,
        ProjectRow::New => self.edit(EditTarget::NewProject, ""),
      },
      Pane::Board => match self.board_selection {
        Some(BoardRow::AddTask(section)) => self.edit(EditTarget::NewTask(section), ""),
        Some(BoardRow::AddSection) => self.new_section(),
        Some(BoardRow::Completed(section)) => self.toggle_completed_area(section),
        Some(BoardRow::Section(_) | BoardRow::Task(_) | BoardRow::CompletedTask(_)) => {
          self.edit_selected()
        }
        Some(BoardRow::NoPending(_)) | None => {}
      },
    }
  }

  /// Collapses or expands the section of the selected board row; the cursor
  /// stays on its header.
  fn toggle_selected_section(&mut self) {
    if self.focus != Pane::Board {
      return;
    }
    let Some(view) = &self.view else { return };
    let section = match self.board_selection {
      None | Some(BoardRow::AddSection) => None,
      Some(row) => board::section_of(view, row),
    };
    let Some(section) = section.and_then(|id| view.section(id)) else {
      return;
    };
    let (id, collapsed) = (section.section.id, section.section.collapsed);
    self.board_selection = Some(BoardRow::Section(id));
    let result = self.store.set_section_collapsed(id, !collapsed);
    self.after(result);
  }

  /// Collapses every section of the project while any is open; expands them
  /// all once every one is collapsed.
  fn toggle_all_sections(&mut self) {
    let Some(view) = &self.view else { return };
    let collapse = board::collapse_all_target(view);
    let project = view.project.id;
    if collapse
      && self.focus == Pane::Board
      && let Some(section) = self
        .board_selection
        .filter(|row| *row != BoardRow::AddSection)
        .and_then(|row| board::section_of(view, row))
    {
      self.board_selection = Some(BoardRow::Section(section));
    }
    let result = self.store.set_sections_collapsed(project, collapse);
    self.after(result);
  }

  fn view_description(&mut self) {
    if self.focus != Pane::Board {
      return;
    }
    let Some(BoardRow::Task(id) | BoardRow::CompletedTask(id)) = self.board_selection else {
      return;
    };
    match self.view.as_ref().and_then(|view| view.task(id)) {
      Some(task) if task.description.is_some() => {
        self.overlay = Some(Overlay::Description {
          task: id,
          scroll: 0,
        });
      }
      Some(_) => self.inform(self.texts.tr("task.no_description")),
      None => {}
    }
  }

  fn description_key(&mut self, task: TaskId, scroll: u16, key: KeyEvent) {
    let lines = self
      .view
      .as_ref()
      .and_then(|view| view.task(task))
      .and_then(|task| task.description.as_deref())
      .map_or(0, |text| markdown::lines(text, Palette::PLAIN).len());
    let last = u16::try_from(lines.saturating_sub(1)).unwrap_or(u16::MAX);
    let scroll = match key.code {
      KeyCode::Esc | KeyCode::Char('q' | 'v') => return,
      KeyCode::Char('e' | 'E') => return self.edit_description(),
      KeyCode::Up | KeyCode::Char('k') => scroll.saturating_sub(1),
      KeyCode::Down | KeyCode::Char('j') => scroll.saturating_add(1),
      KeyCode::PageUp => scroll.saturating_sub(10),
      KeyCode::PageDown => scroll.saturating_add(10),
      KeyCode::Home => 0,
      KeyCode::End => last,
      _ => scroll,
    };
    self.overlay = Some(Overlay::Description {
      task,
      scroll: scroll.min(last),
    });
  }

  fn toggle_completed_area(&mut self, section: SectionId) {
    let shown = self.is_completed_shown(section);
    self.completed_shown.insert(section, !shown);
  }

  fn new_task(&mut self) {
    match self.current_section().or_else(|| {
      self
        .view
        .as_ref()
        .and_then(|view| view.sections.first())
        .map(|section| section.section.id)
    }) {
      Some(section) => self.edit(EditTarget::NewTask(section), ""),
      None if self.view.is_some() => {
        // A task needs a section: create one first.
        self.inform(self.texts.tr("section.empty"));
        self.new_section();
      }
      None => self.edit(EditTarget::NewProject, ""),
    }
  }

  fn new_section(&mut self) {
    match self.current_project() {
      Some(project) => self.edit(EditTarget::NewSection(project), ""),
      None => self.edit(EditTarget::NewProject, ""),
    }
  }

  fn edit_selected(&mut self) {
    match self.focus {
      Pane::Projects => {
        if let Some(view) = &self.view {
          let (id, name) = (view.project.id, view.project.name.clone());
          self.edit(EditTarget::RenameProject(id), &name);
        }
      }
      Pane::Board => {
        let Some(view) = &self.view else { return };
        match self.board_selection {
          Some(BoardRow::Section(id)) => {
            if let Some(section) = view.section(id) {
              let name = section.section.name.clone();
              self.edit(EditTarget::RenameSection(id), &name);
            }
          }
          Some(BoardRow::Task(id) | BoardRow::CompletedTask(id)) => {
            if let Some(task) = view.task(id) {
              let title = task.title.clone();
              self.edit(EditTarget::TaskTitle(id), &title);
            }
          }
          _ => {}
        }
      }
    }
  }

  fn edit_description(&mut self) {
    if self.focus != Pane::Board {
      return;
    }
    let Some(BoardRow::Task(id) | BoardRow::CompletedTask(id)) = self.board_selection else {
      return;
    };
    if let Some(task) = self.view.as_ref().and_then(|view| view.task(id)) {
      let description = task.description.clone().unwrap_or_default();
      self.edit(EditTarget::TaskDescription(id), &description);
    }
  }

  fn edit(&mut self, target: EditTarget, value: &str) {
    let title = self.texts.tr(match target {
      EditTarget::NewProject => "project.new_title",
      EditTarget::RenameProject(_) => "project.rename_title",
      EditTarget::NewSection(_) => "section.new_title",
      EditTarget::RenameSection(_) => "section.rename_title",
      EditTarget::NewTask(_) => "task.new_title",
      EditTarget::TaskTitle(_) => "task.edit_title",
      EditTarget::TaskDescription(_) => "task.description_title",
      EditTarget::ExportPath => "export.path_prompt",
      EditTarget::ImportPath => "import.path_prompt",
      EditTarget::RestorePath => "restore.path_prompt",
    });
    let editor = if matches!(target, EditTarget::TaskDescription(_)) {
      // The description is Markdown; "Markdown" is the name of the format.
      TextEditor::multi_line(format!("{title} · Markdown"), value)
    } else {
      TextEditor::single_line(title, value)
    };
    self.overlay = Some(Overlay::Edit { target, editor });
  }

  /// Saves an editor's text; `false` keeps the editor open after an error.
  fn save_edit(&mut self, target: EditTarget, text: &str) -> bool {
    let result = match target {
      EditTarget::NewProject => self.store.create_project(text).map(|project| {
        self.project_selection = ProjectRow::Project(project.id);
        self.focus = Pane::Board;
      }),
      EditTarget::RenameProject(id) => self.store.rename_project(id, text),
      EditTarget::NewSection(project) => self.store.create_section(project, text).map(|section| {
        self.board_selection = Some(BoardRow::AddTask(section.id));
        self.focus = Pane::Board;
      }),
      EditTarget::RenameSection(id) => self.store.rename_section(id, text),
      EditTarget::NewTask(section) => self.store.create_task(section, text, None).map(|task| {
        self.board_selection = Some(BoardRow::Task(task.id));
      }),
      EditTarget::TaskTitle(id) => self
        .store
        .task(id)
        .and_then(|task| self.store.edit_task(id, text, task.description.as_deref())),
      EditTarget::TaskDescription(id) => self
        .store
        .task(id)
        .and_then(|task| self.store.edit_task(id, &task.title, Some(text))),
      EditTarget::ExportPath => return self.export_to(text),
      EditTarget::ImportPath => return self.ask_import(text),
      EditTarget::RestorePath => return self.ask_restore_file(text),
    };
    match result {
      Ok(()) => {
        self.status = None;
        self.reload();
        true
      }
      Err(error) => {
        self.fail(&error);
        false
      }
    }
  }

  fn toggle_selected(&mut self) {
    if self.focus != Pane::Board {
      return;
    }
    match self.board_selection {
      Some(BoardRow::Task(id) | BoardRow::CompletedTask(id)) => {
        let result = self.store.toggle_task(id);
        self.after(result.map(drop));
      }
      Some(BoardRow::Completed(section)) => self.toggle_completed_area(section),
      _ => {}
    }
  }

  fn move_selected(&mut self, direction: Direction) {
    let result = match (self.focus, self.project_selection, self.board_selection) {
      (Pane::Projects, ProjectRow::Project(id), _) => self.store.move_project(id, direction),
      (Pane::Board, _, Some(BoardRow::Section(id))) => self.store.move_section(id, direction),
      (Pane::Board, _, Some(BoardRow::Task(id))) => self.store.move_task(id, direction),
      _ => return,
    };
    self.after(result.map(drop));
  }

  fn ask_delete(&mut self) {
    let request = match (self.focus, self.board_selection) {
      (Pane::Projects, _) => self.view.as_ref().map(|view| {
        let project = view.project.clone();
        self.store.project_deletion(project.id).map(|impact| {
          (
            Pending::DeleteProject(project.id),
            prompts::delete_project(&self.texts, &project, impact),
          )
        })
      }),
      (Pane::Board, Some(BoardRow::Section(id))) => self
        .view
        .as_ref()
        .and_then(|view| view.section(id))
        .map(|section| {
          let section = section.section.clone();
          self.store.section_deletion(id).map(|impact| {
            (
              Pending::DeleteSection(id),
              prompts::delete_section(&self.texts, &section, impact),
            )
          })
        }),
      (Pane::Board, Some(BoardRow::Task(id) | BoardRow::CompletedTask(id))) => self
        .view
        .as_ref()
        .and_then(|view| view.task(id))
        .map(|task| {
          Ok((
            Pending::DeleteTask(id),
            prompts::delete_task(&self.texts, task),
          ))
        }),
      _ => None,
    };
    match request {
      Some(Ok((pending, prompt))) => self.confirm(pending, prompt),
      Some(Err(error)) => self.fail(&error),
      None => {}
    }
  }

  fn confirm(&mut self, pending: Pending, prompt: Prompt) {
    self.overlay = Some(Overlay::Confirm(Confirmation {
      pending,
      prompt,
      state: ConfirmState::new(),
    }));
  }

  fn run_confirmed(&mut self, pending: Pending) {
    let backups_directory = self.paths.sqlite_backups_dir();
    match pending {
      Pending::DeleteProject(id) => {
        let result = self.store.delete_project(id);
        self.focus = Pane::Projects;
        self.after(result);
      }
      Pending::DeleteSection(id) => {
        let result = self.store.delete_section(id);
        self.after(result);
      }
      Pending::DeleteTask(id) => {
        let result = self.store.delete_task(id);
        self.after(result);
      }
      Pending::Restore(path) => match self.store.restore_backup(&path, &backups_directory) {
        Ok(outcome) => {
          self.reload();
          self.inform(self.texts.tr_args(
            "backup.restored",
            [("file", prompts::file_name(&outcome.safety_backup))],
          ));
        }
        Err(error) => self.fail(&error),
      },
      Pending::Import(path) => match self.store.import_json(&path, &backups_directory) {
        Ok(outcome) => {
          self.reload();
          self.inform(self.texts.tr_args(
            "import.done",
            [("file", prompts::file_name(&outcome.safety_backup))],
          ));
        }
        Err(error) => self.fail(&error),
      },
    }
  }

  // Backups page

  fn open_backups(&mut self) {
    self.page = Page::Backups;
    self.load_backups();
  }

  fn backups_key(&mut self, key: KeyEvent) {
    let rows = self.backup_rows();
    match key.code {
      KeyCode::Esc | KeyCode::Char('q') | KeyCode::Left => self.page = Page::Main,
      KeyCode::Char('?') => self.overlay = Some(Overlay::Help),
      KeyCode::Up | KeyCode::Char('k') => {
        self.backup_cursor = shifted(self.backup_cursor, -1, rows.len());
      }
      KeyCode::Down | KeyCode::Char('j') => {
        self.backup_cursor = shifted(self.backup_cursor, 1, rows.len());
      }
      KeyCode::Char('c') => self.activate_backup_row(BackupRow::Create),
      KeyCode::Char('x') => self.activate_backup_row(BackupRow::ExportJson),
      KeyCode::Enter | KeyCode::Right => {
        if let Some(row) = rows.get(self.backup_cursor).copied() {
          self.activate_backup_row(row);
        }
      }
      _ => {}
    }
  }

  fn activate_backup_row(&mut self, row: BackupRow) {
    match row {
      BackupRow::Create => {
        match self
          .store
          .create_backup(&self.paths.sqlite_backups_dir(), BackupKind::Manual)
        {
          Ok(path) => {
            self.load_backups();
            self.inform(
              self
                .texts
                .tr_args("backup.created", [("file", prompts::file_name(&path))]),
            );
          }
          Err(error) => self.fail(&error),
        }
      }
      BackupRow::ExportJson => {
        let path = export::default_export_path(&self.paths.json_backups_dir());
        self.export_to_path(path);
      }
      BackupRow::ExportJsonTo => {
        let suggestion = export::default_export_path(&self.paths.exports_dir());
        self.edit(EditTarget::ExportPath, &suggestion.display().to_string());
      }
      BackupRow::ImportJson => {
        let folder = self.paths.json_backups_dir();
        self.edit(EditTarget::ImportPath, &format!("{}/", folder.display()));
      }
      BackupRow::RestoreFile => {
        let folder = self.paths.sqlite_backups_dir();
        self.edit(EditTarget::RestorePath, &format!("{}/", folder.display()));
      }
      BackupRow::Backup(index) => {
        if let Some(entry) = self.backups.get(index) {
          let path = entry.path.clone();
          self.ask_restore(path);
        }
      }
    }
  }

  fn export_to(&mut self, text: &str) -> bool {
    match paths::expand_user_path(text, paths::home_dir().as_deref()) {
      Some(path) => self.export_to_path(path),
      None => false,
    }
  }

  fn export_to_path(&mut self, path: PathBuf) -> bool {
    match self.store.export_json(&path) {
      Ok(_) => {
        self.inform(
          self
            .texts
            .tr_args("export.done", [("file", path.display().to_string())]),
        );
        true
      }
      Err(error) => {
        self.fail(&error);
        false
      }
    }
  }

  fn ask_restore_file(&mut self, text: &str) -> bool {
    match paths::expand_user_path(text, paths::home_dir().as_deref()) {
      Some(path) => self.ask_restore(path),
      None => false,
    }
  }

  /// Verifies the backup, then asks before restoring it.
  fn ask_restore(&mut self, path: PathBuf) -> bool {
    match backup::verify_backup(&path) {
      Ok(report) => {
        let prompt = prompts::restore(&self.texts, &path, report);
        self.confirm(Pending::Restore(path), prompt);
        true
      }
      Err(error) => {
        self.fail(&error);
        false
      }
    }
  }

  /// Validates the export, then asks before importing it.
  fn ask_import(&mut self, text: &str) -> bool {
    let Some(path) = paths::expand_user_path(text, paths::home_dir().as_deref()) else {
      return false;
    };
    match export::read_export(&path) {
      Ok(document) => {
        let prompt = prompts::import(&self.texts, &path, &document);
        self.confirm(Pending::Import(path), prompt);
        true
      }
      Err(error) => {
        self.fail(&error);
        false
      }
    }
  }

  // Settings page

  fn settings_key(&mut self, key: KeyEvent) {
    let count = SettingsRow::ALL.len();
    match key.code {
      KeyCode::Esc | KeyCode::Char('q') | KeyCode::Left => self.page = Page::Main,
      KeyCode::Char('?') => self.overlay = Some(Overlay::Help),
      KeyCode::Up | KeyCode::Char('k') => {
        self.settings_cursor = shifted(self.settings_cursor, -1, count)
      }
      KeyCode::Down | KeyCode::Char('j') => {
        self.settings_cursor = shifted(self.settings_cursor, 1, count)
      }
      KeyCode::Enter | KeyCode::Char(' ') | KeyCode::Right => {
        let saved = match SettingsRow::ALL[self.settings_cursor] {
          SettingsRow::Interface => self.config.toggle_interface(&self.paths.config_file()),
          SettingsRow::ShowCompleted => {
            self.config.show_completed = !self.config.show_completed;
            self.completed_shown.clear();
            self.config.save(&self.paths.config_file())
          }
        };
        match saved {
          Ok(()) => self.inform(self.texts.tr("settings.saved")),
          Err(error) => self.fail(&error),
        }
      }
      _ => {}
    }
  }

  // Results

  fn after(&mut self, result: Result<(), Error>) {
    match result {
      Ok(()) => {
        self.status = None;
        self.reload();
      }
      Err(error) => self.fail(&error),
    }
  }

  fn inform(&mut self, text: String) {
    self.status = Some(Status {
      text,
      is_error: false,
    });
  }

  fn fail(&mut self, error: &Error) {
    log::warn!("{error}");
    self.status = Some(Status {
      text: self.texts.error(error),
      is_error: true,
    });
  }
}

/// `index` moved by `delta` and kept inside `0..len`.
fn shifted(index: usize, delta: isize, len: usize) -> usize {
  if len == 0 {
    return 0;
  }
  index.saturating_add_signed(delta).min(len - 1)
}
