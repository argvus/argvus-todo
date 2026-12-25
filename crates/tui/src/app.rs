//! State and key handling of the TUI. Every change goes through the shared
//! `Store`; this module only decides which operation a key asks for and keeps
//! the selection on the same item, by its ID, when the data is reloaded.

use crate::clipboard::{Clipboard, ClipboardError, SystemClipboard};
use crate::field::{Field, FieldOutcome};
use crate::markdown::{self, Palette};
use crate::mouse::{Drag, PreviewSelection};
use crate::task_page::FormattedPreview;
use argvus_todo_core::backup::{self, BackupEntry, BackupKind};
pub use argvus_todo_core::board::{self, BoardRow};
use argvus_todo_core::config::Config;
use argvus_todo_core::export;
use argvus_todo_core::paths::{self, Paths};
use argvus_todo_core::prompts::{self, Prompt};
use argvus_todo_core::search::Query;
use argvus_todo_core::texts::Texts;
use argvus_todo_core::{
  Counts, Direction, Error, ProjectId, ProjectSummary, ProjectView, SectionId, Store, TaskId,
};
use argvus_tui::confirm::{ConfirmOutcome, ConfirmState};
use argvus_tui::text_editor::{EditorOutcome, TextEditor};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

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
  /// The task editor: title and description, like the window's editor.
  Task,
}

/// What a one-line editor popup saves into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditTarget {
  NewProject,
  RenameProject(ProjectId),
  NewSection(ProjectId),
  RenameSection(SectionId),
  ExportPath,
  ImportPath,
  RestorePath,
}

/// The task the task editor saves into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskTarget {
  New(SectionId),
  Edit(TaskId),
}

/// The field of the task editor that has the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskField {
  Title,
  Description,
}

/// The tabs of the description: its text, or its formatted preview.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DescriptionTab {
  Write,
  Preview,
}

/// The task editor page: a title, a Markdown description shown as text or
/// formatted, and the field and tab in use.
#[derive(Debug)]
pub struct TaskForm {
  pub target: TaskTarget,
  pub title: Field,
  pub description: Field,
  pub field: TaskField,
  pub tab: DescriptionTab,
  /// First row of the description shown, in the tab in use. The frame moves
  /// it: to the cursor, or back to the end of a text that got shorter.
  pub scroll: Cell<usize>,
  /// Whether the fields scroll to show their cursors. Keys turn it on; the
  /// mouse turns it off, so the text does not move under the pointer.
  pub follow_cursor: bool,
  /// The drag with the left button in progress.
  pub(crate) drag: Option<Drag>,
  /// What the mouse selected in the preview. The Write tab and the title
  /// keep their selection in the field.
  pub(crate) preview_selection: Option<PreviewSelection>,
  /// The preview as last drawn. The text changes only in the Write tab, so
  /// changing tabs drops it.
  pub(crate) formatted_preview: RefCell<Option<FormattedPreview>>,
  /// Where the page was last drawn.
  pub layout: Cell<FormLayout>,
  /// Where the text of each row of the fields ends, on the last frame. The
  /// rest of those rows is erased by the terminal instead of drawn as
  /// spaces, so the terminal's own selection (Shift and the mouse) copies
  /// no trailing spaces.
  pub tails: RefCell<Vec<(u16, u16)>>,
}

/// Where the task editor drew its fields: Up and Down move through the rows
/// the description breaks into at its width, and the mouse points at cells.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FormLayout {
  /// Inside the title's frame.
  pub title: Rect,
  /// The first character of the title shown.
  pub title_start: usize,
  /// Inside the description's frame.
  pub description: Rect,
  /// The furthest first row of the description: from it the last row is at
  /// the bottom of the box.
  pub description_end: usize,
}

impl FormLayout {
  /// Where the rows of the description break; unbounded before the first
  /// frame.
  pub fn description_width(&self) -> usize {
    match self.description.width {
      0 => usize::MAX,
      width => usize::from(width),
    }
  }
}

impl TaskForm {
  fn new(target: TaskTarget, title: &str, description: &str) -> Self {
    Self {
      target,
      title: Field::single_line(title),
      description: Field::multi_line(description),
      field: TaskField::Title,
      tab: DescriptionTab::Write,
      scroll: Cell::new(0),
      follow_cursor: true,
      drag: None,
      preview_selection: None,
      formatted_preview: RefCell::new(None),
      layout: Cell::new(FormLayout::default()),
      tails: RefCell::new(Vec::new()),
    }
  }

  /// The field under the keyboard, for copying.
  fn focused(&self) -> &Field {
    match self.field {
      TaskField::Title => &self.title,
      TaskField::Description => &self.description,
    }
  }

  /// Whether a key typed now goes into a text field.
  pub fn is_typing(&self) -> bool {
    self.field == TaskField::Title || self.tab == DescriptionTab::Write
  }

  fn toggle_tab(&mut self) {
    self.show_tab(match self.tab {
      DescriptionTab::Write => DescriptionTab::Preview,
      DescriptionTab::Preview => DescriptionTab::Write,
    });
  }

  fn show_tab(&mut self, tab: DescriptionTab) {
    if self.tab != tab {
      self.tab = tab;
      self.scroll.set(0);
      self.preview_selection = None;
      self.formatted_preview.take();
    }
    self.field = TaskField::Description;
  }

  fn next_field(&mut self) {
    self.field = match self.field {
      TaskField::Title => TaskField::Description,
      TaskField::Description => TaskField::Title,
    };
  }

  /// Scrolls the preview by a key; other keys do nothing there.
  fn scroll_preview(&mut self, code: KeyCode) {
    let rows = match code {
      KeyCode::Up | KeyCode::Char('k') => -1,
      KeyCode::Down | KeyCode::Char('j') => 1,
      KeyCode::PageUp => -10,
      KeyCode::PageDown => 10,
      KeyCode::Home => isize::MIN,
      KeyCode::End => isize::MAX,
      _ => return,
    };
    self.scroll_by(rows);
  }

  /// Moves the description by `rows`, down when positive, as far as the
  /// last frame says the text goes; false when it stays where it was.
  pub(crate) fn scroll_by(&self, rows: isize) -> bool {
    let scroll = self.scroll.get();
    let moved = scroll
      .saturating_add_signed(rows)
      .min(self.layout.get().description_end);
    self.scroll.set(moved);
    moved != scroll
  }
}

/// Ctrl+V. Ctrl+Shift+V is the terminal's own paste, which arrives as a
/// bracketed paste instead.
fn is_paste_chord(key: KeyEvent) -> bool {
  matches!(key.code, KeyCode::Char('v' | 'V'))
    && key.modifiers.difference(KeyModifiers::SHIFT) == KeyModifiers::CONTROL
}

/// The letter of a key, in lower case, and whether Shift was held. A letter
/// that arrives in upper case counts as Shift: in the legacy terminal
/// encoding Caps Lock also sends upper case, which no program can tell
/// apart; with the kitty keyboard protocol (see `lib.rs`) Caps Lock alone
/// sends lower case, so only Shift picks the upper-case keys.
fn letter(key: KeyEvent) -> Option<(char, bool)> {
  match key.code {
    KeyCode::Char(character) if character.is_alphabetic() => Some((
      character.to_lowercase().next().unwrap_or(character),
      character.is_uppercase() || key.modifiers.contains(KeyModifiers::SHIFT),
    )),
    _ => None,
  }
}

/// The search bar over the sections of the open project.
#[derive(Debug)]
pub struct SearchBar {
  pub field: Field,
  /// What `field` asks for, kept so the board does not read it at every use.
  query: Query,
  /// Whether the bar has the keyboard, instead of the pane in use.
  focused: bool,
}

impl SearchBar {
  fn new() -> Self {
    Self {
      field: Field::single_line(""),
      query: Query::default(),
      focused: false,
    }
  }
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
  /// The task being edited while the page is [`Page::Task`].
  pub task_form: Option<TaskForm>,
  pub overlay: Option<Overlay>,
  pub focus: Pane,
  pub search: SearchBar,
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
  /// Where Ctrl+C writes and Ctrl+V reads.
  clipboard: Box<dyn Clipboard>,
}

impl App {
  pub fn new(texts: Texts, store: Store, paths: Paths, config: Config) -> Self {
    let mut app = Self {
      texts,
      store,
      paths,
      config,
      page: Page::Main,
      task_form: None,
      overlay: None,
      focus: Pane::Projects,
      search: SearchBar::new(),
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
      clipboard: Box::new(SystemClipboard),
    };
    app.reload();
    app
  }

  /// Replaces the clipboard, so tests leave the real one alone.
  pub fn set_clipboard(&mut self, clipboard: impl Clipboard + 'static) {
    self.clipboard = Box::new(clipboard);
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

  /// Whether the Completed area of a section is open; a search opens them all.
  pub fn is_completed_shown(&self, section: SectionId) -> bool {
    self.is_searching()
      || self
        .completed_shown
        .get(&section)
        .copied()
        .unwrap_or(self.config.show_completed)
  }

  pub fn board_rows(&self) -> Vec<BoardRow> {
    self.view.as_ref().map_or_else(Vec::new, |view| {
      if self.is_searching() {
        return board::search_rows(view, &self.search.query);
      }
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
      // The last row found went away: only the bar is left to use.
      self.search.focused |= self.is_searching() && self.focus == Pane::Board;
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

  // Search

  /// Whether the open project has something to search, and so a search bar.
  pub fn can_search(&self) -> bool {
    self
      .view
      .as_ref()
      .is_some_and(|view| !view.sections.is_empty())
  }

  /// Whether the board shows only what the search bar asks for.
  pub fn is_searching(&self) -> bool {
    self.can_search() && !self.search.query.is_empty()
  }

  /// Whether keys go into the search bar now.
  pub fn is_search_focused(&self) -> bool {
    self.search.focused && self.can_search() && self.page == Page::Main && self.overlay.is_none()
  }

  /// Whether `pane` has the keyboard.
  pub fn is_pane_focused(&self, pane: Pane) -> bool {
    self.focus == pane && !self.is_search_focused()
  }

  fn focus_search(&mut self) {
    if self.can_search() {
      self.search.field.select_all();
      self.search.focused = true;
    }
  }

  /// Gives the keyboard to the board, or to the search bar when it found
  /// nothing.
  fn focus_board(&mut self) {
    self.focus = Pane::Board;
    self.search.focused = self.is_searching() && self.board_rows().is_empty();
  }

  /// Keys of the search bar: Enter, Down and Tab go to what was found, Esc
  /// ends the search and the others edit the text.
  fn search_key(&mut self, key: KeyEvent) {
    match key.code {
      KeyCode::Esc => {
        self.clear_search();
        self.focus_board();
      }
      KeyCode::Enter | KeyCode::Down | KeyCode::Tab => self.focus_board(),
      _ if is_paste_chord(key) => self.paste_from_clipboard(),
      _ => {
        // One line: it scrolls sideways instead of breaking into rows.
        self.search.field.handle(key, usize::MAX);
        self.apply_search();
      }
    }
  }

  /// Shows what the text of the bar finds, with the cursor on the first item
  /// found; without a text, the whole board, with the cursor where it was.
  fn apply_search(&mut self) {
    let query = Query::new(&self.search.field.text());
    if query == self.search.query {
      return;
    }
    self.search.query = query;
    let rows = self.board_rows();
    if let Some(view) = &self.view {
      let selection = if self.is_searching() {
        board::first_match(view, &rows, &self.search.query)
      } else {
        self
          .board_selection
          .and_then(|row| board::visible_or_parent(view, &rows, row))
      };
      self.board_selection = selection;
    }
    self.normalize_board_selection();
  }

  fn clear_search(&mut self) {
    self.search.field = Field::single_line("");
    self.search.focused = false;
    self.apply_search();
  }

  // Keys

  /// Whether keys go into a text field now: an editor popup, the search bar,
  /// or a field of the task editor. Caps Lock must then work as usual.
  pub fn is_typing(&self) -> bool {
    self.is_search_focused()
      || matches!(self.overlay, Some(Overlay::Edit { .. }))
      || (self.page == Page::Task
        && self.overlay.is_none()
        && self.task_form.as_ref().is_some_and(TaskForm::is_typing))
  }

  /// Whether the TUI handles the mouse now: only in the task editor. On the
  /// other pages the terminal keeps it.
  pub fn takes_mouse(&self) -> bool {
    self.page == Page::Task && self.overlay.is_none() && self.task_form.is_some()
  }

  /// Handles the mouse in the task editor: a drag selects in the title or
  /// the description and copies on release, the wheel scrolls the
  /// description and the right button pastes. False when nothing on screen
  /// changes.
  pub fn mouse(&mut self, event: MouseEvent, now: Instant) -> bool {
    if !self.takes_mouse() {
      return false;
    }
    let Some(form) = self.task_form.as_mut() else {
      return false;
    };
    let at = Position::new(event.column, event.row);
    match event.kind {
      MouseEventKind::Down(MouseButton::Left) => form.press(at, now),
      MouseEventKind::Drag(MouseButton::Left) => form.drag_to(at),
      MouseEventKind::Up(MouseButton::Left) => {
        // Without a move before it, this is a click: it selects nothing.
        let has_changed = form.is_dragging() && form.drag_to(at);
        let has_selected = form.release();
        if has_selected {
          self.copy_from_task_form();
        }
        has_changed || has_selected
      }
      MouseEventKind::ScrollUp => form.wheel(at, true),
      MouseEventKind::ScrollDown => form.wheel(at, false),
      // The ARGVUS terminal pastes with the right button; while the TUI has
      // the mouse, it does so itself.
      MouseEventKind::Down(MouseButton::Right) => {
        self.paste_from_clipboard();
        true
      }
      _ => false,
    }
  }

  /// How long until [`App::autoscroll`] has a row to scroll; none unless a
  /// drag is held at an edge of the description with text beyond it.
  pub fn next_autoscroll(&self, now: Instant) -> Option<Duration> {
    self.task_form.as_ref()?.next_autoscroll(now)
  }

  /// Scrolls the description one row under a drag held at its edge, when
  /// it is time; false when nothing moved.
  pub fn autoscroll(&mut self, now: Instant) -> bool {
    self
      .task_form
      .as_mut()
      .is_some_and(|form| form.autoscroll(now))
  }

  /// Ctrl+V: pastes the clipboard where a bracketed paste would go.
  fn paste_from_clipboard(&mut self) {
    match self.clipboard.paste() {
      Ok(text) => self.paste(&text),
      Err(ClipboardError) => {
        self.status = Some(Status {
          text: self.texts.tr("error.clipboard_paste"),
          is_error: true,
        });
      }
    }
  }

  pub fn paste(&mut self, text: &str) {
    if let Some(Overlay::Edit { editor, .. }) = &mut self.overlay {
      editor.paste(text);
    } else if let (Page::Task, Some(form)) = (self.page, &mut self.task_form) {
      form.follow_cursor = true;
      form.drag = None;
      match (form.field, form.tab) {
        (TaskField::Title, _) => form.title.paste(text),
        (TaskField::Description, DescriptionTab::Write) => form.description.paste(text),
        (TaskField::Description, DescriptionTab::Preview) => {}
      }
    } else if self.is_search_focused() {
      self.search.field.paste(text);
      self.apply_search();
    }
  }

  pub fn key(&mut self, key: KeyEvent) -> Flow {
    if let Some(overlay) = self.overlay.take() {
      self.overlay_key(overlay, key);
      return Flow::Continue;
    }
    if self.page == Page::Task {
      // The fields take every key, Ctrl+C included, so typed text is not
      // lost by a stray chord; Esc leaves the page.
      self.task_key(key);
      return Flow::Continue;
    }
    if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
      return Flow::Quit;
    }
    match self.page {
      Page::Main | Page::Task => self.main_key(key),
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
      Overlay::Edit { target, editor } if is_paste_chord(key) => {
        self.overlay = Some(Overlay::Edit { target, editor });
        self.paste_from_clipboard();
      }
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
    let modifiers = key.modifiers;
    // Chords with Super and the like belong to the desktop, not to the app.
    if modifiers.intersects(KeyModifiers::SUPER | KeyModifiers::HYPER | KeyModifiers::META) {
      return Flow::Continue;
    }
    if self.is_search_focused() {
      self.search_key(key);
      return Flow::Continue;
    }
    let alt = modifiers.contains(KeyModifiers::ALT);
    if let Some((letter, shift)) = letter(key) {
      return self.letter_key(letter, shift);
    }
    match key.code {
      KeyCode::Esc if self.is_searching() => self.clear_search(),
      KeyCode::Esc if self.focus == Pane::Board => self.focus = Pane::Projects,
      KeyCode::Esc => return Flow::Quit,
      KeyCode::Char('/') => self.focus_search(),
      KeyCode::Char('?') => self.overlay = Some(Overlay::Help),
      KeyCode::Char(',') => self.page = Page::Settings,
      KeyCode::Char(' ') => self.toggle_selected(),
      KeyCode::Tab | KeyCode::BackTab => self.switch_pane(),
      KeyCode::Left => self.focus = Pane::Projects,
      KeyCode::Right if self.view.is_some() => self.focus_board(),
      KeyCode::Up if alt => self.move_selected(Direction::Up),
      KeyCode::Down if alt => self.move_selected(Direction::Down),
      KeyCode::Up => self.step(-1),
      KeyCode::Down => self.step(1),
      KeyCode::Home => self.step(isize::MIN / 2),
      KeyCode::End => self.step(isize::MAX / 2),
      KeyCode::F(2) => self.edit_selected(),
      KeyCode::Delete => self.ask_delete(),
      KeyCode::Enter => self.activate(),
      _ => {}
    }
    Flow::Continue
  }

  /// The letter keys. Shift picks `J`, `K` (move) and `C` (every section);
  /// the other letters do the same with or without it.
  fn letter_key(&mut self, letter: char, shift: bool) -> Flow {
    match letter {
      'q' => return Flow::Quit,
      'k' if shift => self.move_selected(Direction::Up),
      'j' if shift => self.move_selected(Direction::Down),
      'k' => self.step(-1),
      'j' => self.step(1),
      'c' if shift => self.toggle_all_sections(),
      'c' => self.toggle_selected_section(),
      'b' => self.open_backups(),
      'p' => self.edit(EditTarget::NewProject, ""),
      'n' if self.focus == Pane::Projects => self.edit(EditTarget::NewProject, ""),
      'n' => self.new_task(),
      's' => self.new_section(),
      'e' => self.edit_selected(),
      'd' => self.ask_delete(),
      'v' => self.view_description(),
      _ => {}
    }
    Flow::Continue
  }

  fn switch_pane(&mut self) {
    match self.focus {
      Pane::Projects if self.view.is_some() => self.focus_board(),
      _ => self.focus = Pane::Projects,
    }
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
        ProjectRow::Project(_) => self.focus_board(),
        ProjectRow::New => self.edit(EditTarget::NewProject, ""),
      },
      // Enter folds a section and opens a task in the task editor; `e`
      // renames a section.
      Pane::Board => match self.board_selection {
        Some(BoardRow::AddTask(section)) => self.open_task_form(TaskTarget::New(section)),
        Some(BoardRow::AddSection) => self.new_section(),
        Some(BoardRow::Completed(section)) => self.toggle_completed_area(section),
        Some(BoardRow::Section(_)) => self.toggle_selected_section(),
        Some(BoardRow::Task(id) | BoardRow::CompletedTask(id)) => {
          self.open_task_form(TaskTarget::Edit(id));
        }
        Some(BoardRow::NoPending(_)) | None => {}
      },
    }
  }

  /// Collapses or expands the section of the selected board row; the cursor
  /// stays on its header. Not while searching: every section found is open.
  fn toggle_selected_section(&mut self) {
    if self.focus != Pane::Board || self.is_searching() {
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
  /// all once every one is collapsed. Not while searching.
  fn toggle_all_sections(&mut self) {
    if self.is_searching() {
      return;
    }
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
      // As on the board, Enter opens the task in the task editor.
      KeyCode::Enter => return self.open_task_form(TaskTarget::Edit(task)),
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
    if self.is_searching() {
      return;
    }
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
      Some(section) => self.open_task_form(TaskTarget::New(section)),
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

  /// Renames the selected project or section. A task opens with Enter, so
  /// `e` does nothing on it.
  fn edit_selected(&mut self) {
    match self.focus {
      Pane::Projects => {
        if let Some(view) = &self.view {
          let (id, name) = (view.project.id, view.project.name.clone());
          self.edit(EditTarget::RenameProject(id), &name);
        }
      }
      Pane::Board => {
        let Some(BoardRow::Section(id)) = self.board_selection else {
          return;
        };
        if let Some(section) = self.view.as_ref().and_then(|view| view.section(id)) {
          let name = section.section.name.clone();
          self.edit(EditTarget::RenameSection(id), &name);
        }
      }
    }
  }

  fn edit(&mut self, target: EditTarget, value: &str) {
    let title = self.texts.tr(match target {
      EditTarget::NewProject => "project.new_title",
      EditTarget::RenameProject(_) => "project.rename_title",
      EditTarget::NewSection(_) => "section.new_title",
      EditTarget::RenameSection(_) => "section.rename_title",
      EditTarget::ExportPath => "export.path_prompt",
      EditTarget::ImportPath => "import.path_prompt",
      EditTarget::RestorePath => "restore.path_prompt",
    });
    let editor = TextEditor::single_line(title, value);
    self.overlay = Some(Overlay::Edit { target, editor });
  }

  // Task editor page

  /// Opens the task editor on a new task of a section, or on a task with its
  /// title and description.
  fn open_task_form(&mut self, target: TaskTarget) {
    let form = match target {
      TaskTarget::New(_) => TaskForm::new(target, "", ""),
      TaskTarget::Edit(id) => {
        let Some(task) = self.view.as_ref().and_then(|view| view.task(id)) else {
          return;
        };
        TaskForm::new(
          target,
          &task.title,
          task.description.as_deref().unwrap_or_default(),
        )
      }
    };
    self.task_form = Some(form);
    self.page = Page::Task;
    self.status = None;
  }

  fn close_task_form(&mut self) {
    self.task_form = None;
    self.page = Page::Main;
  }

  /// Keys of the task editor: Tab moves between the fields, Ctrl+P switches
  /// the description between Write and Preview, Ctrl+C copies, Ctrl+V
  /// pastes, Ctrl+S (or Enter in the title) saves and Esc cancels. Other
  /// keys edit the field (Ctrl+Z undoes), or scroll the preview.
  fn task_key(&mut self, key: KeyEvent) {
    let Some(form) = self.task_form.as_mut() else {
      self.page = Page::Main;
      return;
    };
    let control = key.modifiers.difference(KeyModifiers::SHIFT) == KeyModifiers::CONTROL;
    form.drag = None;
    // Copying moves nothing, so what the mouse scrolled to stays in view.
    let is_copy = control && matches!(key.code, KeyCode::Char('c' | 'C'));
    form.follow_cursor |= !is_copy;
    match key.code {
      KeyCode::Esc => self.close_task_form(),
      KeyCode::Char('s' | 'S') if control => self.save_task_form(),
      KeyCode::Char('p' | 'P') if control => form.toggle_tab(),
      KeyCode::Char('c' | 'C') if control => self.copy_from_task_form(),
      _ if is_paste_chord(key) => self.paste_from_clipboard(),
      KeyCode::Tab | KeyCode::BackTab => form.next_field(),
      _ => match (form.field, form.tab) {
        (TaskField::Title, _) => {
          // One line: it scrolls sideways instead of breaking into rows.
          if form.title.handle(key, usize::MAX) == FieldOutcome::Submit {
            self.save_task_form();
          }
        }
        (TaskField::Description, DescriptionTab::Write) => {
          let width = form.layout.get().description_width();
          form.description.handle(key, width);
        }
        (TaskField::Description, DescriptionTab::Preview) => form.scroll_preview(key.code),
      },
    }
  }

  /// Copies the selection of the field in use, or all of it. In the preview
  /// the selection is copied as shown, and all of it is the description as
  /// written, with its Markdown.
  fn copy_from_task_form(&mut self) {
    let Some(form) = &self.task_form else { return };
    let field = form.focused();
    let text = form.selected_text().unwrap_or_else(|| field.text());
    if text.is_empty() {
      return;
    }
    self.status = Some(match self.clipboard.copy(&text) {
      Ok(()) => Status {
        text: self.texts.tr("tui.copied"),
        is_error: false,
      },
      Err(ClipboardError) => Status {
        text: self.texts.tr("error.clipboard"),
        is_error: true,
      },
    });
  }

  /// Saves the task editor; after an error the page stays open with the text.
  fn save_task_form(&mut self) {
    let Some(form) = &self.task_form else { return };
    let (title, description) = (form.title.text(), form.description.text());
    let result = match form.target {
      TaskTarget::New(section) => self
        .store
        .create_task(section, &title, Some(&description))
        .map(|task| task.id),
      TaskTarget::Edit(id) => self
        .store
        .edit_task(id, &title, Some(&description))
        .map(|()| id),
    };
    match result {
      Ok(id) => {
        if matches!(form.target, TaskTarget::New(_)) {
          // The search could hide the new task.
          self.clear_search();
        }
        self.close_task_form();
        self.focus = Pane::Board;
        if self.board_selection != Some(BoardRow::CompletedTask(id)) {
          self.board_selection = Some(BoardRow::Task(id));
        }
        self.status = None;
        self.reload();
      }
      Err(error) => self.fail(&error),
    }
  }

  /// Saves an editor's text; `false` keeps the editor open after an error.
  fn save_edit(&mut self, target: EditTarget, text: &str) -> bool {
    let result = match target {
      EditTarget::NewProject => self.store.create_project(text).map(|project| {
        self.clear_search();
        self.project_selection = ProjectRow::Project(project.id);
        self.focus = Pane::Board;
      }),
      EditTarget::RenameProject(id) => self.store.rename_project(id, text),
      EditTarget::NewSection(project) => self.store.create_section(project, text).map(|section| {
        self.clear_search();
        self.board_selection = Some(BoardRow::AddTask(section.id));
        self.focus = Pane::Board;
      }),
      EditTarget::RenameSection(id) => self.store.rename_section(id, text),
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

  /// Moves the selected item one place. Not on the board while searching: the
  /// items around it can be hidden.
  fn move_selected(&mut self, direction: Direction) {
    if self.focus == Pane::Board && self.is_searching() {
      return;
    }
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
