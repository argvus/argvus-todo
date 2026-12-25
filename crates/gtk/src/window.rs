//! The main window: project list, the open project, and the pages for
//! editing, confirming, backups and settings. All data goes through the
//! shared `Store`; this module builds widgets and maps keys and clicks.

use crate::board_header::{self, BoardHeader};
use crate::markdown;
use crate::pages::{self, BACKUPS, CONFIRM, ConfirmPage, EDIT, EditPage, ListPage, MAIN, SETTINGS};
use crate::widgets::{self, MenuItem};
use argvus_theme_selector::picker;
use argvus_todo_core::backup::{self, BackupEntry, BackupKind};
use argvus_todo_core::board::{self, BoardRow};
use argvus_todo_core::config::{Config, Interface};
use argvus_todo_core::paths::Paths;
use argvus_todo_core::prompts::{self, Prompt};
use argvus_todo_core::search::Query;
use argvus_todo_core::texts::Texts;
use argvus_todo_core::{
  Counts, Direction, Error, ProjectId, ProjectSummary, ProjectView, SectionId, SectionView, Store,
  TaskId, export,
};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

const WINDOW_TITLE: &str = "ARGVUS TODO";
/// How often the window looks for changes made by the TUI or the CLI.
const POLL: Duration = Duration::from_secs(1);
/// Indent of the rows inside a section, so their checkbox lines up with the
/// section name after its icon.
const TASK_INDENT: i32 = 28;

/// Indents the content of a row that belongs to a section.
fn indent(row: &gtk::ListBoxRow) {
  if let Some(content) = row.child() {
    content.set_margin_start(TASK_INDENT);
  }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SidebarRow {
  Project(ProjectId),
  NewProject,
  Backups,
  Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditTarget {
  NewProject,
  RenameProject(ProjectId),
  NewSection(ProjectId),
  RenameSection(SectionId),
  NewTask(SectionId),
  EditTask(TaskId),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Pending {
  DeleteProject(ProjectId),
  DeleteSection(SectionId),
  DeleteTask(TaskId),
  Restore(PathBuf),
  Import(PathBuf),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BackupAction {
  Create,
  ExportJson,
  ExportJsonTo,
  ImportJson,
  RestoreFile,
  Restore(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsAction {
  Interface,
  ShowCompleted,
  OpenFolder,
}

/// Which list should get the keyboard after the next render.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
  Keep,
  Sidebar,
  Board,
}

#[derive(Default)]
struct State {
  projects: Vec<ProjectSummary>,
  sidebar_rows: Vec<SidebarRow>,
  project: Option<ProjectId>,
  view: Option<ProjectView>,
  board_rows: Vec<BoardRow>,
  /// The row to select in the board after the next render.
  board_cursor: Option<BoardRow>,
  board_index: usize,
  completed_shown: HashMap<SectionId, bool>,
  editing: Option<EditTarget>,
  pending: Option<Pending>,
  backups: Vec<BackupEntry>,
  backup_actions: Vec<BackupAction>,
}

pub struct Ui {
  window: gtk::ApplicationWindow,
  texts: Texts,
  paths: Paths,
  store: RefCell<Store>,
  config: RefCell<Config>,
  pages: gtk::Stack,
  sidebar: gtk::ListBox,
  board: gtk::ListBox,
  /// In place of the board rows when a search finds nothing.
  no_results: gtk::Label,
  header: BoardHeader,
  notice: gtk::Label,
  footer: gtk::Box,
  edit: EditPage,
  confirm: ConfirmPage,
  backups: ListPage,
  settings: ListPage,
  state: RefCell<State>,
  /// What the search bar asks for, as last applied to the board.
  query: RefCell<Query>,
  /// Set while lists are rebuilt, so selection signals are ignored.
  rendering: Cell<bool>,
  /// The page a confirmation or the editor returns to.
  return_page: Cell<&'static str>,
  /// The sections whose chevron turns when the board is drawn again. The rows
  /// are rebuilt on every change, so only the sections just collapsed or
  /// expanded play the turn; a refresh for anything else leaves them still.
  chevron_turn: RefCell<Vec<SectionId>>,
}

impl Ui {
  pub fn build(
    application: &gtk::Application,
    texts: Texts,
    paths: Paths,
  ) -> Result<Rc<Self>, Error> {
    let store = Store::open(&paths.database())?;
    let config = Config::load_with_desktop(&paths.config_file());
    let window = gtk::ApplicationWindow::builder()
      .application(application)
      .title(WINDOW_TITLE)
      .decorated(false)
      .build();
    let toplevel: &gtk::Window = window.upcast_ref();
    picker::style_toplevel(toplevel, &texts.locale());
    let (width, height) = picker::APPLICATION_WINDOW_SIZE;
    toplevel.set_default_size(width, height);
    widgets::install_css(toplevel);
    let panel = picker::panel(toplevel, &texts.tr("app.title"));

    let sidebar = gtk::ListBox::builder()
      .selection_mode(gtk::SelectionMode::Single)
      .build();
    sidebar.update_property(&[gtk::accessible::Property::Label(&texts.tr("project.list"))]);
    let sidebar_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    sidebar_box.add_css_class("todo-sidebar");
    sidebar_box.append(&widgets::label(&texts.tr("project.list"), "todo-caption"));
    sidebar_box.append(&picker::scroll(&sidebar));

    let board = gtk::ListBox::builder()
      .selection_mode(gtk::SelectionMode::Single)
      .build();
    let no_results = gtk::Label::builder()
      .xalign(0.0)
      .wrap(true)
      .css_classes(["todo-muted"])
      .valign(gtk::Align::Start)
      .margin_top(4)
      .margin_start(12)
      .build();
    let header = BoardHeader::new(&texts);
    board.set_margin_end(widgets::SCROLLBAR_ROOM);
    let board_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
    board_box.add_css_class("todo-board");
    board_box.append(&header.root);
    board_box.append(&picker::scroll(&board));

    let paned = gtk::Paned::builder()
      .orientation(gtk::Orientation::Horizontal)
      .start_child(&sidebar_box)
      .end_child(&board_box)
      .resize_start_child(false)
      .shrink_start_child(false)
      .position(300)
      .vexpand(true)
      .css_classes(["todo-main"])
      .build();

    let stack = gtk::Stack::builder()
      .vexpand(true)
      .transition_type(gtk::StackTransitionType::None)
      .build();
    let edit = pages::edit_page(&texts);
    let confirm = pages::confirm_page(&texts);
    let backups = pages::list_page(&texts.tr("backup.title"));
    let settings = pages::list_page(&texts.tr("settings.title"));
    stack.add_named(&paned, Some(MAIN));
    stack.add_named(&edit.root, Some(EDIT));
    stack.add_named(&confirm.root, Some(CONFIRM));
    stack.add_named(&backups.root, Some(BACKUPS));
    stack.add_named(&settings.root, Some(SETTINGS));
    stack.set_visible_child_name(MAIN);
    panel.append(&stack);

    let notice = widgets::notice();
    panel.append(&notice);
    let footer = gtk::Box::new(gtk::Orientation::Vertical, 0);
    panel.append(&footer);

    let ui = Rc::new(Self {
      window,
      texts,
      paths,
      store: RefCell::new(store),
      config: RefCell::new(config),
      pages: stack,
      sidebar,
      board,
      no_results,
      header,
      notice,
      footer,
      edit,
      confirm,
      backups,
      settings,
      state: RefCell::new(State::default()),
      query: RefCell::new(Query::default()),
      rendering: Cell::new(false),
      return_page: Cell::new(MAIN),
      chevron_turn: RefCell::new(Vec::new()),
    });
    ui.connect_signals();
    ui.reload(Focus::Sidebar);
    ui.update_footer();
    ui.start_polling();
    Ok(ui)
  }

  pub fn present(&self) {
    self.window.present();
    self.focus_list(&self.sidebar);
  }

  // Signals -------------------------------------------------------------------

  fn connect_signals(self: &Rc<Self>) {
    let ui = Rc::downgrade(self);
    self.sidebar.connect_row_selected(move |_, row| {
      let Some(ui) = ui.upgrade() else { return };
      if ui.rendering.get() {
        return;
      }
      let selected = row
        .and_then(|row| usize::try_from(row.index()).ok())
        .and_then(|index| ui.state.borrow().sidebar_rows.get(index).copied());
      if let Some(SidebarRow::Project(id)) = selected
        && ui.state.borrow().project != Some(id)
      {
        {
          let mut state = ui.state.borrow_mut();
          state.project = Some(id);
          state.board_cursor = None;
          state.board_index = 0;
        }
        ui.reload(Focus::Keep);
      }
    });

    let ui = Rc::downgrade(self);
    self.sidebar.connect_row_activated(move |_, row| {
      let Some(ui) = ui.upgrade() else { return };
      let selected = usize::try_from(row.index())
        .ok()
        .and_then(|index| ui.state.borrow().sidebar_rows.get(index).copied());
      match selected {
        Some(SidebarRow::Project(_)) => ui.focus_board(),
        Some(SidebarRow::NewProject) => ui.open_editor(EditTarget::NewProject),
        Some(SidebarRow::Backups) => ui.show_backups(),
        Some(SidebarRow::Settings) => ui.show_settings(),
        None => {}
      }
    });

    let ui = Rc::downgrade(self);
    self.board.connect_row_activated(move |_, row| {
      let Some(ui) = ui.upgrade() else { return };
      let selected = usize::try_from(row.index())
        .ok()
        .and_then(|index| ui.state.borrow().board_rows.get(index).copied());
      match selected {
        Some(BoardRow::AddTask(section)) => ui.open_editor(EditTarget::NewTask(section)),
        Some(BoardRow::AddSection) => ui.new_section(),
        Some(BoardRow::Completed(section)) => ui.toggle_completed_area(section),
        // The header collapses or expands; its pencil renames it.
        Some(BoardRow::Section(section)) => ui.toggle_section(section),
        Some(row @ (BoardRow::Task(_) | BoardRow::CompletedTask(_))) => ui.edit_board_row(row),
        Some(BoardRow::NoPending(_)) | None => {}
      }
    });

    let entry_ui = Rc::downgrade(self);
    self.edit.entry.connect_activate(move |_| {
      if let Some(ui) = entry_ui.upgrade() {
        ui.save_edit();
      }
    });
    let ui = Rc::downgrade(self);
    self.edit.choices.connect_row_activated(move |_, row| {
      let Some(ui) = ui.upgrade() else { return };
      if row == &ui.edit.save {
        ui.save_edit();
      } else {
        ui.close_editor();
      }
    });

    let ui = Rc::downgrade(self);
    self.confirm.choices.connect_row_activated(move |_, row| {
      let Some(ui) = ui.upgrade() else { return };
      let pending = ui.state.borrow_mut().pending.take();
      ui.show_page(ui.return_page.get());
      if row.index() > 0
        && let Some(pending) = pending
      {
        ui.run_confirmed(pending);
      }
    });

    let ui = Rc::downgrade(self);
    self.backups.list.connect_row_activated(move |_, row| {
      let Some(ui) = ui.upgrade() else { return };
      let action = usize::try_from(row.index())
        .ok()
        .and_then(|index| ui.state.borrow().backup_actions.get(index).copied());
      if let Some(action) = action {
        ui.backup_action(action);
      }
    });

    let ui = Rc::downgrade(self);
    self.settings.list.connect_row_activated(move |_, row| {
      let Some(ui) = ui.upgrade() else { return };
      let action = match row.index() {
        0 => SettingsAction::Interface,
        1 => SettingsAction::ShowCompleted,
        _ => SettingsAction::OpenFolder,
      };
      ui.settings_action(action);
    });

    let ui = Rc::downgrade(self);
    self.header.collapse_all.connect_clicked(move |_| {
      if let Some(ui) = ui.upgrade() {
        ui.toggle_all_sections();
      }
    });
    let ui = Rc::downgrade(self);
    self.header.new_section.connect_clicked(move |_| {
      if let Some(ui) = ui.upgrade() {
        ui.new_section();
      }
    });

    let ui = Rc::downgrade(self);
    self.header.search.connect_search_changed(move |_| {
      if let Some(ui) = ui.upgrade() {
        ui.apply_search();
      }
    });

    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let ui = Rc::downgrade(self);
    keys.connect_key_pressed(move |_, key, _, modifiers| {
      let Some(ui) = ui.upgrade() else {
        return glib::Propagation::Proceed;
      };
      ui.key_pressed(key, modifiers)
    });
    self.window.add_controller(keys);
  }

  fn start_polling(self: &Rc<Self>) {
    let ui = Rc::downgrade(self);
    glib::timeout_add_local(POLL, move || {
      let Some(ui) = ui.upgrade() else {
        return glib::ControlFlow::Break;
      };
      let changed = ui.store.borrow().has_changed();
      match changed {
        Ok(true) => {
          ui.reload(Focus::Keep);
          if ui.current_page() == BACKUPS {
            ui.render_backups();
          }
        }
        Ok(false) => {}
        Err(error) => ui.fail(&error),
      }
      glib::ControlFlow::Continue
    });
  }

  // Keyboard ------------------------------------------------------------------

  fn key_pressed(
    self: &Rc<Self>,
    key: gdk::Key,
    modifiers: gdk::ModifierType,
  ) -> glib::Propagation {
    let page = self.current_page();
    let control = modifiers.contains(gdk::ModifierType::CONTROL_MASK);
    let typing = GtkWindowExt::focus(&self.window)
      .is_some_and(|widget| widget.is::<gtk::Text>() || widget.is::<gtk::TextView>());
    let handled = match page {
      EDIT => match key {
        gdk::Key::Escape => {
          self.close_editor();
          true
        }
        gdk::Key::s | gdk::Key::Return | gdk::Key::KP_Enter if control => {
          self.save_edit();
          true
        }
        gdk::Key::p if control && self.edit.description_area.is_visible() => {
          self.edit.toggle_description_tab();
          true
        }
        _ => false,
      },
      CONFIRM if key == gdk::Key::Escape => {
        self.state.borrow_mut().pending = None;
        self.show_page(self.return_page.get());
        true
      }
      BACKUPS | SETTINGS => match key {
        gdk::Key::Escape | gdk::Key::BackSpace => {
          self.show_main(Focus::Sidebar);
          true
        }
        gdk::Key::c if page == BACKUPS => {
          self.backup_action(BackupAction::Create);
          true
        }
        gdk::Key::x if page == BACKUPS => {
          self.backup_action(BackupAction::ExportJson);
          true
        }
        _ => false,
      },
      MAIN if self.is_search_focused() => self.search_key(key, modifiers),
      MAIN if !typing => self.main_key(key, modifiers),
      _ => false,
    };
    if handled {
      glib::Propagation::Stop
    } else {
      glib::Propagation::Proceed
    }
  }

  fn main_key(self: &Rc<Self>, key: gdk::Key, modifiers: gdk::ModifierType) -> bool {
    // Chords with Super belong to the desktop. Its bindings miss them while
    // Caps Lock is on, so they reach the window; they must not act as the
    // plain letter (Super+C collapsed the selected section).
    // (Meta is left out: some keymaps set it together with Alt.)
    let desktop = gdk::ModifierType::SUPER_MASK | gdk::ModifierType::HYPER_MASK;
    if modifiers.intersects(desktop) {
      return false;
    }
    let in_board = self.board.focus_child().is_some();
    let alt = modifiers.contains(gdk::ModifierType::ALT_MASK);
    // The Shift key, not the case of the letter, picks between "c" and
    // "Shift+C": with Caps Lock on, "c" arrives as "C" without Shift.
    let shift = modifiers.contains(gdk::ModifierType::SHIFT_MASK);
    match key.to_lower() {
      gdk::Key::slash | gdk::Key::KP_Divide => {
        if self.can_search() {
          self.header.search.grab_focus();
          // Typing replaces the text of the last search.
          self.header.search.select_region(0, -1);
        }
      }
      gdk::Key::Escape if self.is_searching() => {
        self.clear_search();
        if in_board {
          self.focus_board();
        }
      }
      gdk::Key::Escape if in_board => self.focus_list(&self.sidebar),
      gdk::Key::Escape => self.window.close(),
      gdk::Key::Left if in_board => self.focus_list(&self.sidebar),
      gdk::Key::Right if !in_board && self.state.borrow().view.is_some() => self.focus_board(),
      gdk::Key::Up if alt => self.move_current(Direction::Up),
      gdk::Key::Down if alt => self.move_current(Direction::Down),
      gdk::Key::p => self.open_editor(EditTarget::NewProject),
      gdk::Key::n if !in_board => self.open_editor(EditTarget::NewProject),
      gdk::Key::n => self.new_task(),
      gdk::Key::s => self.new_section(),
      gdk::Key::e | gdk::Key::F2 => self.edit_current(),
      gdk::Key::d | gdk::Key::Delete => self.delete_current(),
      gdk::Key::space if in_board => self.toggle_current(),
      gdk::Key::c if shift => self.toggle_all_sections(),
      gdk::Key::c if in_board => self.toggle_current_section(),
      gdk::Key::b => self.show_backups(),
      gdk::Key::comma => self.show_settings(),
      _ => return false,
    }
    true
  }

  // Search --------------------------------------------------------------------

  /// Whether the open project has something to search, and so a search bar.
  fn can_search(&self) -> bool {
    self
      .state
      .borrow()
      .view
      .as_ref()
      .is_some_and(|view| !view.sections.is_empty())
  }

  /// Whether the board shows only what the search bar asks for.
  fn is_searching(&self) -> bool {
    self.can_search() && !self.query.borrow().is_empty()
  }

  fn is_search_focused(&self) -> bool {
    GtkWindowExt::focus(&self.window).is_some_and(|widget| widget.is_ancestor(&self.header.search))
  }

  /// Keys of the search bar that leave it; the entry handles the others.
  fn search_key(self: &Rc<Self>, key: gdk::Key, modifiers: gdk::ModifierType) -> bool {
    if modifiers.intersects(gdk::ModifierType::SUPER_MASK | gdk::ModifierType::HYPER_MASK) {
      return false;
    }
    match key {
      gdk::Key::Escape => self.clear_search(),
      // The entry reports a change after a short pause: do not wait for it.
      gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::Down | gdk::Key::KP_Down => {
        self.apply_search()
      }
      _ => return false,
    }
    self.focus_board();
    true
  }

  /// Shows what the text of the bar finds, with the cursor on the first item
  /// found; without a text, the whole board, with the cursor where it was.
  fn apply_search(self: &Rc<Self>) {
    let query = Query::new(&self.header.search.text());
    if query == *self.query.borrow() {
      return;
    }
    self.query.replace(query);
    let selected = self.current_board_row();
    let cursor = {
      let state = self.state.borrow();
      state.view.as_ref().and_then(|view| {
        let rows = self.visible_rows(view, &state);
        if self.is_searching() {
          board::first_match(view, &rows, &self.query.borrow())
        } else {
          selected.and_then(|row| board::visible_or_parent(view, &rows, row))
        }
      })
    };
    self.state.borrow_mut().board_cursor = cursor;
    self.rendering.set(true);
    self.render_board();
    self.rendering.set(false);
    self.update_footer();
  }

  fn clear_search(self: &Rc<Self>) {
    self.header.search.set_text("");
    self.apply_search();
  }

  /// Ends the search without drawing the board, for a change that draws it
  /// next with a cursor of its own.
  fn forget_search(&self) {
    // First the query: the entry can report its new text at once.
    self.query.replace(Query::default());
    self.header.search.set_text("");
    self.update_footer();
  }

  /// The rows of the board, all of them or what the search finds.
  fn visible_rows(&self, view: &ProjectView, state: &State) -> Vec<BoardRow> {
    if self.is_searching() {
      return board::search_rows(view, &self.query.borrow());
    }
    // A "+" on each section header adds a task (and `n` does), so the window
    // leaves out the per-section "Add task" rows of the shared board.
    board::rows(view, |id| self.is_completed_shown(state, id))
      .into_iter()
      .filter(|row| !matches!(row, BoardRow::AddTask(_)))
      .collect()
  }

  /// Whether the Completed area of a section is open; a search opens them all.
  fn is_completed_shown(&self, state: &State, section: SectionId) -> bool {
    self.is_searching()
      || state
        .completed_shown
        .get(&section)
        .copied()
        .unwrap_or(self.config.borrow().show_completed)
  }

  // Data ----------------------------------------------------------------------

  /// Reads the data again and redraws the lists, keeping the selection on the
  /// same items.
  fn reload(self: &Rc<Self>, focus: Focus) {
    let loaded = self.store.borrow().projects();
    let projects = match loaded {
      Ok(projects) => projects,
      Err(error) => return self.fail(&error),
    };
    let project = {
      let mut state = self.state.borrow_mut();
      let exists = state
        .project
        .is_some_and(|id| projects.iter().any(|summary| summary.project.id == id));
      if !exists {
        state.project = projects.first().map(|summary| summary.project.id);
      }
      state.projects = projects;
      state.project
    };
    let view = match project.map(|id| self.store.borrow().project_view(id)) {
      Some(Ok(view)) => Some(view),
      Some(Err(error)) => {
        self.fail(&error);
        None
      }
      None => None,
    };
    self.state.borrow_mut().view = view;
    let focus = match focus {
      Focus::Keep if self.board.focus_child().is_some() => Focus::Board,
      Focus::Keep if self.sidebar.focus_child().is_some() => Focus::Sidebar,
      other => other,
    };
    self.remember_board_cursor();
    self.rendering.set(true);
    self.render_sidebar();
    self.render_board();
    self.rendering.set(false);
    if self.current_page() == MAIN {
      match focus {
        Focus::Board if self.state.borrow().view.is_some() => self.focus_board(),
        Focus::Board | Focus::Sidebar => self.focus_list(&self.sidebar),
        Focus::Keep => {}
      }
    }
  }

  /// Saves which board row is selected, unless a new cursor was requested.
  fn remember_board_cursor(&self) {
    let selected = self
      .board
      .selected_row()
      .and_then(|row| usize::try_from(row.index()).ok());
    let mut state = self.state.borrow_mut();
    if state.board_cursor.is_none()
      && let Some(index) = selected
    {
      state.board_cursor = state.board_rows.get(index).copied();
      state.board_index = index;
    }
  }

  fn render_sidebar(self: &Rc<Self>) {
    let selected = self
      .sidebar
      .selected_row()
      .and_then(|row| usize::try_from(row.index()).ok())
      .and_then(|index| self.state.borrow().sidebar_rows.get(index).copied());
    self.sidebar.remove_all();
    let mut rows = Vec::new();
    let state = self.state.borrow();
    for summary in &state.projects {
      let id = summary.project.id;
      let row = self.project_row(summary);
      self.sidebar.append(&row);
      rows.push(SidebarRow::Project(id));
    }
    for (row, icon, label, key, class) in [
      (
        SidebarRow::NewProject,
        "list-add-symbolic",
        "project.new",
        "p",
        "todo-separated",
      ),
      (
        SidebarRow::Backups,
        "document-save-symbolic",
        "backup.title",
        "b",
        "todo-utility",
      ),
      (
        SidebarRow::Settings,
        "preferences-system-symbolic",
        "settings.title",
        ",",
        "todo-utility",
      ),
    ] {
      let widget = picker::row(icon, &self.texts.tr(label), "", key);
      widget.add_css_class(class);
      self.sidebar.append(&widget);
      rows.push(row);
    }
    let current = state.project.map(SidebarRow::Project);
    drop(state);
    let wanted = match selected {
      Some(SidebarRow::Project(_)) | None => current.or(selected),
      other => other,
    };
    let index = wanted
      .and_then(|wanted| rows.iter().position(|row| *row == wanted))
      .unwrap_or(0);
    self.state.borrow_mut().sidebar_rows = rows;
    if let Some(row) = i32::try_from(index)
      .ok()
      .and_then(|index| self.sidebar.row_at_index(index))
    {
      self.sidebar.select_row(Some(&row));
    }
  }

  fn render_board(self: &Rc<Self>) {
    self.board.remove_all();
    // Removing every child of the list removes its placeholder too.
    self.board.set_placeholder(Some(&self.no_results));
    let state = self.state.borrow();
    let Some(view) = state.view.as_ref() else {
      let hint = if state.projects.is_empty() {
        "project.empty_gui"
      } else {
        "project.none_selected"
      };
      self
        .header
        .show_hint(&self.texts.tr("app.name"), &self.texts.tr(hint));
      drop(state);
      self.no_results.set_text("");
      self.state.borrow_mut().board_rows.clear();
      return;
    };
    self.header.show_project(&self.texts, view);
    self
      .board
      .update_property(&[gtk::accessible::Property::Label(&view.project.name)]);
    let rows = self.visible_rows(view, &state);
    drop(state);
    let searching = self.is_searching();
    self.header.collapse_all.set_sensitive(!searching);
    if searching {
      self.header.show_columns(!rows.is_empty());
    }
    self.no_results.set_text(&if searching {
      let query = self.header.search.text();
      self
        .texts
        .tr_args("search.no_results", [("query", query.trim().to_owned())])
    } else {
      String::new()
    });
    for row in &rows {
      self.board.append(&self.board_widget(*row));
    }
    let cursor = {
      let state = self.state.borrow();
      state
        .board_cursor
        .filter(|cursor| rows.contains(cursor))
        .or_else(|| board::nearest(&rows, state.board_index))
    };
    let index = cursor.and_then(|cursor| rows.iter().position(|row| *row == cursor));
    {
      let mut state = self.state.borrow_mut();
      state.board_rows = rows;
      state.board_cursor = None;
      state.board_index = index.unwrap_or(0);
    }
    if let Some(row) = index
      .and_then(|index| i32::try_from(index).ok())
      .and_then(|index| self.board.row_at_index(index))
    {
      self.board.select_row(Some(&row));
    }
  }

  fn board_widget(self: &Rc<Self>, row: BoardRow) -> gtk::ListBoxRow {
    let state = self.state.borrow();
    let Some(view) = state.view.as_ref() else {
      return gtk::ListBoxRow::new();
    };
    let texts = &self.texts;
    match row {
      BoardRow::Section(id) => {
        let section = view.section(id);
        let name = section.map_or(String::new(), |section| section.section.name.clone());
        let counts = section.map_or(Counts::default(), SectionView::counts);
        // A search shows what it finds inside collapsed sections too.
        let collapsed =
          section.is_some_and(|section| section.section.collapsed) && !self.is_searching();
        // Only a sign of the state: a click anywhere on the header collapses
        // or expands it. CSS turns the arrow to the side when collapsed.
        let chevron = gtk::Image::builder()
          .icon_name("pan-down-symbolic")
          .can_target(false)
          .valign(gtk::Align::Center)
          .css_classes(["todo-chevron"])
          .build();
        if collapsed {
          chevron.add_css_class("collapsed");
        }
        if self.chevron_turn.borrow().contains(&id) {
          chevron.add_css_class("turning");
        }
        let title = widgets::label(&name, "row-title");
        title.set_hexpand(true);
        let ui = Rc::downgrade(self);
        let add = widgets::action_button("list-add-symbolic", &texts.tr("task.new"), move || {
          if let Some(ui) = ui.upgrade() {
            ui.open_editor(EditTarget::NewTask(id));
          }
        });
        let ui = Rc::downgrade(self);
        let rename = widgets::action_button(
          "document-edit-symbolic",
          &format!("{} (e)", texts.tr("section.rename")),
          move || {
            if let Some(ui) = ui.upgrade() {
              ui.edit_board_row(BoardRow::Section(id));
            }
          },
        );
        let menu = widgets::actions_menu(
          &texts.tr("section.menu"),
          self.section_actions(id, collapsed),
        );
        let actions = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        actions.append(&add);
        actions.append(&rename);
        actions.append(&menu);
        // The numbers alone do not say what they count.
        let description = texts.tr_args(
          "counts.section",
          [
            ("pending", counts.pending.to_string()),
            ("completed", counts.completed.to_string()),
          ],
        );
        let content = gtk::Box::new(gtk::Orientation::Horizontal, widgets::ROW_SPACING);
        content.append(&chevron);
        content.append(&title);
        self
          .header
          .columns
          .append_section(&content, counts, &description, &actions);
        let widget = gtk::ListBoxRow::builder().child(&content).build();
        widget.add_css_class("todo-section");
        widget.update_property(&[
          gtk::accessible::Property::Label(&name),
          gtk::accessible::Property::Description(&description),
        ]);
        widget.update_state(&[gtk::accessible::State::Expanded(Some(!collapsed))]);
        // A right click anywhere on the header collapses or expands it.
        let click = gtk::GestureClick::builder()
          .button(gdk::BUTTON_SECONDARY)
          .build();
        let ui = Rc::downgrade(self);
        click.connect_pressed(move |gesture, _, _, _| {
          gesture.set_state(gtk::EventSequenceState::Claimed);
          let ui = ui.clone();
          // The row is rebuilt by the change; let the event finish first.
          glib::idle_add_local_once(move || {
            if let Some(ui) = ui.upgrade() {
              ui.toggle_section(id);
            }
          });
        });
        widget.add_controller(click);
        widgets::contextual(&widget, vec![actions.upcast()]);
        widget
      }
      BoardRow::Task(id) | BoardRow::CompletedTask(id) => {
        let Some(task) = view.task(id) else {
          return gtk::ListBoxRow::new();
        };
        let done = task.is_completed();
        // At the top, beside the title, when a description follows it.
        let align = if task.description.is_some() {
          gtk::Align::Start
        } else {
          gtk::Align::Center
        };
        let check = gtk::CheckButton::builder()
          .active(done)
          .focusable(false)
          .valign(align)
          .tooltip_text(texts.tr(if done {
            "task.restore"
          } else {
            "task.complete"
          }))
          .build();
        let ui = Rc::downgrade(self);
        check.connect_toggled(move |_| {
          let ui = ui.clone();
          // The row is rebuilt by the toggle; let the signal finish first.
          glib::idle_add_local_once(move || {
            if let Some(ui) = ui.upgrade() {
              ui.toggle_task(id);
            }
          });
        });
        let labels = gtk::Box::new(gtk::Orientation::Vertical, 2);
        labels.set_hexpand(true);
        labels.set_valign(align);
        labels.append(&widgets::label(&task.title, "row-title"));
        if let Some(description) = &task.description {
          let detail = markdown::label("todo-markdown");
          markdown::show(&detail, description, Some(markdown::BOARD_LINES));
          labels.append(&detail);
        }
        let menu = widgets::actions_menu(&texts.tr("task.menu"), self.task_actions(id, done));
        let content = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        content.set_margin_start(TASK_INDENT);
        content.append(&check);
        content.append(&labels);
        content.append(&menu);
        let widget = gtk::ListBoxRow::builder().child(&content).build();
        widget.add_css_class("todo-task");
        widget.update_property(&[gtk::accessible::Property::Label(&task.title)]);
        if done {
          widget.add_css_class("todo-done");
        }
        widgets::contextual(&widget, vec![menu.upcast()]);
        widget
      }
      BoardRow::NoPending(_) => {
        let widget = gtk::ListBoxRow::builder()
          .child(&widgets::label(&texts.tr("section.no_tasks"), "detail"))
          .selectable(false)
          .activatable(false)
          .focusable(false)
          .build();
        indent(&widget);
        widget.add_css_class("todo-info");
        widget
      }
      BoardRow::AddTask(_) => {
        let widget = picker::row("list-add-symbolic", &texts.tr("task.new"), "", "n");
        indent(&widget);
        widget.add_css_class("todo-add");
        widget
      }
      BoardRow::Completed(id) => {
        let count = view
          .section(id)
          .map_or(0, |section| section.completed.len());
        let shown = self.is_completed_shown(&state, id);
        let icon = if shown {
          "pan-down-symbolic"
        } else {
          "pan-end-symbolic"
        };
        let label = texts.tr_args("completed.label", [("count", count.to_string())]);
        let widget = picker::row(icon, &label, "", "");
        indent(&widget);
        widget.add_css_class("todo-toggle");
        widget.update_state(&[gtk::accessible::State::Expanded(Some(shown))]);
        widget
      }
      BoardRow::AddSection => {
        let widget = picker::row("list-add-symbolic", &texts.tr("section.new"), "", "s");
        widget.add_css_class("todo-add");
        widget
      }
    }
  }

  /// A project in the sidebar: its name, the number of pending tasks and,
  /// on the selected or pointed row, its actions menu.
  fn project_row(self: &Rc<Self>, summary: &ProjectSummary) -> gtk::ListBoxRow {
    let icon = gtk::Image::from_icon_name("folder-symbolic");
    icon.add_css_class("row-icon");
    let name = widgets::label(&summary.project.name, "row-title");
    name.set_hexpand(true);
    name.set_tooltip_text(Some(&summary.project.name));
    let pending = summary.counts.pending;
    let count = widgets::label(&pending.to_string(), "todo-count");
    count.set_xalign(1.0);
    board_header::set_count_color(&count, pending, "todo-pending");
    count.set_tooltip_text(Some(
      &self
        .texts
        .tr_args("counts.pending", [("count", pending.to_string())]),
    ));
    let menu = widgets::actions_menu(
      &self.texts.tr("project.menu"),
      self.project_actions(summary.project.id),
    );
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    content.append(&icon);
    content.append(&name);
    content.append(&menu);
    content.append(&count);
    let row = gtk::ListBoxRow::builder().child(&content).build();
    row.update_property(&[gtk::accessible::Property::Label(&summary.project.name)]);
    widgets::contextual(&row, vec![menu.upcast()]);
    row
  }

  /// A menu entry labeled with `key` that runs `run` on the window, if it is
  /// still open.
  fn menu_item(self: &Rc<Self>, key: &str, run: impl Fn(&Rc<Self>) + 'static) -> MenuItem {
    let ui = Rc::downgrade(self);
    (
      self.texts.tr(key),
      Box::new(move || {
        if let Some(ui) = ui.upgrade() {
          run(&ui);
        }
      }),
    )
  }

  fn section_actions(self: &Rc<Self>, id: SectionId, collapsed: bool) -> Vec<MenuItem> {
    let row = BoardRow::Section(id);
    let collapse = if collapsed {
      "section.expand"
    } else {
      "section.collapse"
    };
    let searching = self.is_searching();
    let mut actions = vec![self.menu_item("task.new", move |ui| {
      ui.open_editor(EditTarget::NewTask(id))
    })];
    if !searching {
      actions.push(self.menu_item(collapse, move |ui| ui.toggle_section(id)));
    }
    actions.push(self.menu_item("section.rename", move |ui| ui.edit_board_row(row)));
    if !searching {
      actions.push(self.menu_item("section.move_up", move |ui| ui.move_row(row, Direction::Up)));
      actions.push(self.menu_item("section.move_down", move |ui| {
        ui.move_row(row, Direction::Down)
      }));
    }
    actions.push(self.menu_item("section.delete", move |ui| ui.delete_row(row)));
    actions
  }

  fn task_actions(self: &Rc<Self>, id: TaskId, done: bool) -> Vec<MenuItem> {
    let row = BoardRow::Task(id);
    let toggle = if done {
      "task.restore"
    } else {
      "task.complete"
    };
    let mut actions = vec![
      self.menu_item(toggle, move |ui| ui.toggle_task(id)),
      self.menu_item("task.edit", move |ui| {
        ui.open_editor(EditTarget::EditTask(id))
      }),
    ];
    if !done && !self.is_searching() {
      actions.push(self.menu_item("task.move_up", move |ui| ui.move_row(row, Direction::Up)));
      actions.push(self.menu_item("task.move_down", move |ui| {
        ui.move_row(row, Direction::Down)
      }));
    }
    actions.push(self.menu_item("task.delete", move |ui| ui.delete_row(row)));
    actions
  }

  // Current item --------------------------------------------------------------

  fn current_board_row(&self) -> Option<BoardRow> {
    let index = self
      .board
      .selected_row()
      .and_then(|row| usize::try_from(row.index()).ok())?;
    self.state.borrow().board_rows.get(index).copied()
  }

  fn current_project(&self) -> Option<ProjectId> {
    self
      .state
      .borrow()
      .view
      .as_ref()
      .map(|view| view.project.id)
  }

  fn current_section(&self) -> Option<SectionId> {
    let state = self.state.borrow();
    let view = state.view.as_ref()?;
    self
      .current_board_row()
      .and_then(|row| board::section_of(view, row))
      .or_else(|| view.sections.first().map(|section| section.section.id))
  }

  fn in_board(&self) -> bool {
    self.board.focus_child().is_some()
  }

  // Operations ----------------------------------------------------------------

  fn new_task(self: &Rc<Self>) {
    match self.current_section() {
      Some(section) => self.open_editor(EditTarget::NewTask(section)),
      None => self.new_section(),
    }
  }

  fn new_section(self: &Rc<Self>) {
    match self.current_project() {
      Some(project) => self.open_editor(EditTarget::NewSection(project)),
      None => self.open_editor(EditTarget::NewProject),
    }
  }

  fn edit_current(self: &Rc<Self>) {
    if self.in_board() {
      if let Some(row) = self.current_board_row() {
        self.edit_board_row(row);
      }
    } else if let Some(project) = self.current_project() {
      self.open_editor(EditTarget::RenameProject(project));
    }
  }

  fn edit_board_row(self: &Rc<Self>, row: BoardRow) {
    match row {
      BoardRow::Section(id) => self.open_editor(EditTarget::RenameSection(id)),
      BoardRow::Task(id) | BoardRow::CompletedTask(id) => {
        self.open_editor(EditTarget::EditTask(id))
      }
      _ => {}
    }
  }

  fn toggle_current(self: &Rc<Self>) {
    match self.current_board_row() {
      Some(BoardRow::Task(id) | BoardRow::CompletedTask(id)) => self.toggle_task(id),
      Some(BoardRow::Completed(section)) => self.toggle_completed_area(section),
      _ => {}
    }
  }

  fn toggle_task(self: &Rc<Self>, id: TaskId) {
    let result = self.store.borrow_mut().toggle_task(id).map(drop);
    self.after(result, Focus::Board);
  }

  fn toggle_completed_area(self: &Rc<Self>, section: SectionId) {
    if self.is_searching() {
      return;
    }
    {
      let mut state = self.state.borrow_mut();
      let shown = state
        .completed_shown
        .get(&section)
        .copied()
        .unwrap_or(self.config.borrow().show_completed);
      state.completed_shown.insert(section, !shown);
      state.board_cursor = Some(BoardRow::Completed(section));
    }
    self.reload(Focus::Board);
  }

  /// Collapses or expands the section of the selected board row.
  fn toggle_current_section(self: &Rc<Self>) {
    let section = {
      let state = self.state.borrow();
      let row = self.current_board_row();
      match (state.view.as_ref(), row) {
        (_, None | Some(BoardRow::AddSection)) | (None, _) => None,
        (Some(view), Some(row)) => board::section_of(view, row),
      }
    };
    if let Some(section) = section {
      self.toggle_section(section);
    }
  }

  /// Collapses or expands a section. Not while searching: every section found
  /// is open.
  fn toggle_section(self: &Rc<Self>, id: SectionId) {
    if self.is_searching() {
      return;
    }
    let collapsed = {
      let state = self.state.borrow();
      state
        .view
        .as_ref()
        .and_then(|view| view.section(id))
        .map(|section| section.section.collapsed)
    };
    let Some(collapsed) = collapsed else { return };
    // The tasks go away: the cursor stays on the header.
    self.state.borrow_mut().board_cursor = Some(BoardRow::Section(id));
    let result = self
      .store
      .borrow_mut()
      .set_section_collapsed(id, !collapsed);
    self.redraw_turning(vec![id], result);
  }

  /// Redraws the board after a collapse or expand, turning the chevrons of
  /// `sections` on the way. The rows are rebuilt during `after`, so the list
  /// is cleared once they exist.
  fn redraw_turning(self: &Rc<Self>, sections: Vec<SectionId>, result: Result<(), Error>) {
    *self.chevron_turn.borrow_mut() = sections;
    self.after(result, Focus::Keep);
    self.chevron_turn.borrow_mut().clear();
  }

  /// Collapses every section of the project while any is open; expands them
  /// all once every one is collapsed.
  fn toggle_all_sections(self: &Rc<Self>) {
    if self.is_searching() {
      return;
    }
    let request = {
      let state = self.state.borrow();
      state.view.as_ref().map(|view| {
        let collapse = board::collapse_all_target(view);
        let cursor = self
          .current_board_row()
          .and_then(|row| board::section_of(view, row).filter(|_| row != BoardRow::AddSection))
          .map(BoardRow::Section);
        // Only the sections that change turn their chevron.
        let changing = view
          .sections
          .iter()
          .filter(|section| section.section.collapsed != collapse)
          .map(|section| section.section.id)
          .collect::<Vec<_>>();
        (view.project.id, collapse, cursor, changing)
      })
    };
    let Some((project, collapse, cursor, changing)) = request else {
      return;
    };
    if collapse && cursor.is_some() {
      self.state.borrow_mut().board_cursor = cursor;
    }
    let result = self
      .store
      .borrow_mut()
      .set_sections_collapsed(project, collapse);
    self.redraw_turning(changing, result);
  }

  fn move_current(self: &Rc<Self>, direction: Direction) {
    if self.in_board() {
      if let Some(row) = self.current_board_row() {
        self.move_row(row, direction);
      }
    } else if let Some(project) = self.current_project() {
      let result = self
        .store
        .borrow_mut()
        .move_project(project, direction)
        .map(drop);
      self.after(result, Focus::Sidebar);
    }
  }

  /// Moves a board row one place. Not while searching: the items around it can
  /// be hidden.
  fn move_row(self: &Rc<Self>, row: BoardRow, direction: Direction) {
    if self.is_searching() {
      return;
    }
    let result = match row {
      BoardRow::Section(id) => self.store.borrow_mut().move_section(id, direction),
      BoardRow::Task(id) => self.store.borrow_mut().move_task(id, direction),
      _ => return,
    };
    self.state.borrow_mut().board_cursor = Some(row);
    self.after(result.map(drop), Focus::Board);
  }

  fn delete_current(self: &Rc<Self>) {
    if self.in_board() {
      if let Some(row) = self.current_board_row() {
        self.delete_row(row);
      }
    } else if let Some(project) = self.current_project() {
      self.delete_project(project);
    }
  }

  fn delete_project(&self, id: ProjectId) {
    let prompt = {
      let store = self.store.borrow();
      store.project(id).and_then(|project| {
        let impact = store.project_deletion(id)?;
        Ok(prompts::delete_project(&self.texts, &project, impact))
      })
    };
    match prompt {
      Ok(prompt) => self.ask(Pending::DeleteProject(id), &prompt),
      Err(error) => self.fail(&error),
    }
  }

  fn move_project(self: &Rc<Self>, id: ProjectId, direction: Direction) {
    let result = self
      .store
      .borrow_mut()
      .move_project(id, direction)
      .map(drop);
    self.after(result, Focus::Sidebar);
  }

  fn project_actions(self: &Rc<Self>, id: ProjectId) -> Vec<MenuItem> {
    vec![
      self.menu_item("project.rename", move |ui| {
        ui.open_editor(EditTarget::RenameProject(id))
      }),
      self.menu_item("project.move_up", move |ui| {
        ui.move_project(id, Direction::Up)
      }),
      self.menu_item("project.move_down", move |ui| {
        ui.move_project(id, Direction::Down)
      }),
      self.menu_item("project.delete", move |ui| ui.delete_project(id)),
    ]
  }

  fn delete_row(self: &Rc<Self>, row: BoardRow) {
    let request = {
      let state = self.state.borrow();
      let Some(view) = state.view.as_ref() else {
        return;
      };
      match row {
        BoardRow::Section(id) => view.section(id).map(|section| {
          self.store.borrow().section_deletion(id).map(|impact| {
            (
              Pending::DeleteSection(id),
              prompts::delete_section(&self.texts, &section.section, impact),
            )
          })
        }),
        BoardRow::Task(id) | BoardRow::CompletedTask(id) => view.task(id).map(|task| {
          Ok((
            Pending::DeleteTask(id),
            prompts::delete_task(&self.texts, task),
          ))
        }),
        _ => None,
      }
    };
    match request {
      Some(Ok((pending, prompt))) => self.ask(pending, &prompt),
      Some(Err(error)) => self.fail(&error),
      None => {}
    }
  }

  fn run_confirmed(self: &Rc<Self>, pending: Pending) {
    let backups_directory = self.paths.sqlite_backups_dir();
    match pending {
      Pending::DeleteProject(id) => {
        let result = self.store.borrow_mut().delete_project(id);
        self.after(result, Focus::Sidebar);
      }
      Pending::DeleteSection(id) => {
        let result = self.store.borrow_mut().delete_section(id);
        self.after(result, Focus::Board);
      }
      Pending::DeleteTask(id) => {
        let result = self.store.borrow_mut().delete_task(id);
        self.after(result, Focus::Board);
      }
      Pending::Restore(path) => {
        let result = self
          .store
          .borrow_mut()
          .restore_backup(&path, &backups_directory);
        match result {
          Ok(outcome) => {
            self.reload(Focus::Keep);
            self.render_backups();
            self.inform(&self.texts.tr_args(
              "backup.restored",
              [("file", prompts::file_name(&outcome.safety_backup))],
            ));
          }
          Err(error) => self.fail(&error),
        }
      }
      Pending::Import(path) => {
        let result = self
          .store
          .borrow_mut()
          .import_json(&path, &backups_directory);
        match result {
          Ok(outcome) => {
            self.reload(Focus::Keep);
            self.render_backups();
            self.inform(&self.texts.tr_args(
              "import.done",
              [("file", prompts::file_name(&outcome.safety_backup))],
            ));
          }
          Err(error) => self.fail(&error),
        }
      }
    }
  }

  fn after(self: &Rc<Self>, result: Result<(), Error>, focus: Focus) {
    match result {
      Ok(()) => {
        widgets::show_notice(&self.notice, None);
        self.reload(focus);
      }
      Err(error) => self.fail(&error),
    }
  }

  fn inform(&self, text: &str) {
    widgets::show_notice(&self.notice, Some((text, false)));
  }

  fn fail(&self, error: &Error) {
    log::warn!("{error}");
    let text = self.texts.error(error);
    if self.current_page() == EDIT {
      widgets::show_notice(&self.edit.error, Some((&text, true)));
    } else {
      widgets::show_notice(&self.notice, Some((&text, true)));
    }
  }

  // Editor --------------------------------------------------------------------

  fn open_editor(self: &Rc<Self>, target: EditTarget) {
    let texts = &self.texts;
    let (heading, caption, value, description) = {
      let store = self.store.borrow();
      let field = |heading: &str, caption: &str, value: String| {
        (texts.tr(heading), texts.tr(caption), value, None)
      };
      match target {
        EditTarget::NewProject => field("project.new_title", "project.name", String::new()),
        EditTarget::RenameProject(id) => match store.project(id) {
          Ok(project) => field("project.rename_title", "project.name", project.name),
          Err(error) => return self.fail(&error),
        },
        EditTarget::NewSection(_) => field("section.new_title", "section.name", String::new()),
        EditTarget::RenameSection(id) => match store.section(id) {
          Ok(section) => field("section.rename_title", "section.name", section.name),
          Err(error) => return self.fail(&error),
        },
        EditTarget::NewTask(_) => (
          texts.tr("task.new_title"),
          texts.tr("task.title"),
          String::new(),
          Some(String::new()),
        ),
        EditTarget::EditTask(id) => match store.task(id) {
          Ok(task) => (
            texts.tr("task.edit_title"),
            texts.tr("task.title"),
            task.title,
            Some(task.description.unwrap_or_default()),
          ),
          Err(error) => return self.fail(&error),
        },
      }
    };
    self.edit.heading.set_text(&heading);
    self.edit.caption.set_text(&caption);
    self
      .edit
      .entry
      .update_property(&[gtk::accessible::Property::Label(&caption)]);
    self.edit.entry.set_text(&value);
    let is_task = description.is_some();
    self
      .edit
      .description
      .buffer()
      .set_text(&description.unwrap_or_default());
    self.edit.description_area.set_visible(is_task);
    self.edit.show_write_tab();
    widgets::show_notice(&self.edit.error, None);
    self.state.borrow_mut().editing = Some(target);
    self.return_page.set(MAIN);
    self.show_page(EDIT);
    self.edit.entry.grab_focus();
    self.edit.entry.set_position(-1);
  }

  fn close_editor(&self) {
    self.state.borrow_mut().editing = None;
    self.show_main(Focus::Keep);
  }

  fn save_edit(self: &Rc<Self>) {
    let Some(target) = self.state.borrow().editing else {
      return;
    };
    let text = self.edit.entry.text().to_string();
    let description = self.edit.description_text();
    let result =
      {
        let mut store = self.store.borrow_mut();
        match target {
          EditTarget::NewProject => store.create_project(&text).map(|project| {
            let mut state = self.state.borrow_mut();
            state.project = Some(project.id);
            state.board_cursor = None;
            Focus::Board
          }),
          EditTarget::RenameProject(id) => store.rename_project(id, &text).map(|()| Focus::Sidebar),
          EditTarget::NewSection(project) => store.create_section(project, &text).map(|section| {
            self.state.borrow_mut().board_cursor = Some(BoardRow::Section(section.id));
            Focus::Board
          }),
          EditTarget::RenameSection(id) => store.rename_section(id, &text).map(|()| {
            self.state.borrow_mut().board_cursor = Some(BoardRow::Section(id));
            Focus::Board
          }),
          EditTarget::NewTask(section) => store
            .create_task(section, &text, Some(&description))
            .map(|task| {
              self.state.borrow_mut().board_cursor = Some(BoardRow::Task(task.id));
              Focus::Board
            }),
          EditTarget::EditTask(id) => store
            .edit_task(id, &text, Some(&description))
            .map(|()| Focus::Board),
        }
      };
    match result {
      Ok(focus) => {
        self.state.borrow_mut().editing = None;
        if matches!(
          target,
          EditTarget::NewProject | EditTarget::NewSection(_) | EditTarget::NewTask(_)
        ) {
          // The search could hide the new item.
          self.forget_search();
        }
        widgets::show_notice(&self.notice, None);
        self.show_page(MAIN);
        self.reload(focus);
      }
      Err(error) => {
        log::warn!("{error}");
        widgets::show_notice(&self.edit.error, Some((&self.texts.error(&error), true)));
        self.edit.entry.grab_focus();
      }
    }
  }

  // Confirmation --------------------------------------------------------------

  fn ask(&self, pending: Pending, prompt: &Prompt) {
    while let Some(row) = self.confirm.choices.row_at_index(1) {
      self.confirm.choices.remove(&row);
    }
    let icon = if prompt.danger {
      "edit-delete-symbolic"
    } else {
      "document-revert-symbolic"
    };
    let accept = picker::row(icon, &prompt.confirm, "", "");
    if prompt.danger {
      accept.add_css_class("todo-danger");
    }
    self.confirm.choices.append(&accept);
    self.confirm.heading.set_text(&prompt.title);
    self.confirm.message.set_text(&prompt.message);
    self.state.borrow_mut().pending = Some(pending);
    let from = self.current_page();
    self
      .return_page
      .set(if from == BACKUPS { BACKUPS } else { MAIN });
    self.show_page(CONFIRM);
    // Cancel is the safe default.
    self.confirm.choices.select_row(Some(&self.confirm.cancel));
    self.confirm.cancel.grab_focus();
  }

  // Pages ---------------------------------------------------------------------

  fn current_page(&self) -> &'static str {
    match self.pages.visible_child_name().as_deref() {
      Some(EDIT) => EDIT,
      Some(CONFIRM) => CONFIRM,
      Some(BACKUPS) => BACKUPS,
      Some(SETTINGS) => SETTINGS,
      _ => MAIN,
    }
  }

  fn show_page(&self, page: &'static str) {
    self.pages.set_visible_child_name(page);
    self.update_footer();
    match page {
      MAIN => self.focus_list(&self.sidebar),
      BACKUPS => self.focus_list(&self.backups.list),
      SETTINGS => self.focus_list(&self.settings.list),
      _ => {}
    }
  }

  fn show_main(&self, focus: Focus) {
    let board =
      focus == Focus::Board || (focus == Focus::Keep && self.state.borrow().editing.is_none());
    self.pages.set_visible_child_name(MAIN);
    self.update_footer();
    if board && self.state.borrow().view.is_some() && focus != Focus::Sidebar {
      self.focus_board();
    } else {
      self.focus_list(&self.sidebar);
    }
  }

  /// Gives the keyboard to the board, or to the search bar when it found
  /// nothing.
  fn focus_board(&self) {
    if self.is_searching() && self.state.borrow().board_rows.is_empty() {
      self.header.search.grab_focus();
    } else {
      self.focus_list(&self.board);
    }
  }

  fn focus_list(&self, list: &gtk::ListBox) {
    let row = list.selected_row().or_else(|| {
      (0..)
        .map_while(|index| list.row_at_index(index))
        .find(|row| row.is_selectable())
    });
    if let Some(row) = row {
      list.select_row(Some(&row));
      row.grab_focus();
    }
  }

  fn update_footer(&self) {
    let texts = &self.texts;
    let hint = |key: &'static str, label: &str| (key, texts.tr(label));
    let hints = match self.current_page() {
      EDIT => {
        let mut hints = vec![hint("Tab", "hint.next_field")];
        if self.edit.description_area.is_visible() {
          hints.push(hint("Ctrl+P", "hint.write_or_preview"));
        }
        hints.push(hint("Ctrl+S", "hint.save"));
        hints.push(hint("Esc", "hint.cancel"));
        hints
      }
      CONFIRM => vec![
        hint("↑ ↓", "hint.navigate"),
        hint("Enter", "hint.select"),
        hint("Esc", "hint.cancel"),
      ],
      BACKUPS => vec![
        hint("↑ ↓", "hint.navigate"),
        hint("Enter", "hint.select"),
        hint("c", "hint.create_backup"),
        hint("x", "hint.export"),
        hint("Esc", "hint.back"),
      ],
      SETTINGS => vec![
        hint("↑ ↓", "hint.navigate"),
        hint("Enter", "hint.change"),
        hint("Esc", "hint.back"),
      ],
      _ if self.is_searching() => vec![
        hint("↑ ↓", "hint.navigate"),
        hint("← →", "hint.switch_pane"),
        hint("/", "hint.search"),
        hint("Space", "hint.complete_or_restore"),
        hint("n", "hint.new_task"),
        hint("e", "hint.edit"),
        hint("d", "hint.delete"),
        hint("Esc", "hint.cancel"),
      ],
      _ => vec![
        hint("↑ ↓", "hint.navigate"),
        hint("← →", "hint.switch_pane"),
        hint("/", "hint.search"),
        hint("Space", "hint.complete_or_restore"),
        hint("c", "hint.collapse_section"),
        hint("Shift+C", "hint.collapse_all"),
        hint("n", "hint.new_task"),
        hint("s", "hint.new_section"),
        hint("p", "hint.new_project"),
        hint("e", "hint.edit"),
        hint("d", "hint.delete"),
        hint("Alt+↑ ↓", "hint.move"),
        hint("b", "hint.backups"),
        hint(",", "hint.settings"),
        hint("Esc", "hint.close"),
      ],
    };
    widgets::set_footer(&self.footer, &hints);
  }

  // Backups -------------------------------------------------------------------

  fn show_backups(&self) {
    widgets::show_notice(&self.notice, None);
    self.render_backups();
    self.show_page(BACKUPS);
  }

  fn render_backups(&self) {
    let entries = match backup::list_backups(&self.paths.sqlite_backups_dir()) {
      Ok(entries) => entries,
      Err(error) => {
        self.fail(&error);
        Vec::new()
      }
    };
    let texts = &self.texts;
    let list = &self.backups.list;
    let selected = list.selected_row().map(|row| row.index());
    list.remove_all();
    let mut actions = Vec::new();
    for (action, icon, label, detail, key) in [
      (
        BackupAction::Create,
        "document-save-symbolic",
        "backup.create",
        "backup.create_detail",
        "c",
      ),
      (
        BackupAction::ExportJson,
        "document-send-symbolic",
        "export.json",
        "export.json_detail",
        "x",
      ),
      (
        BackupAction::ExportJsonTo,
        "document-save-as-symbolic",
        "export.json_to",
        "export.json_to_detail",
        "",
      ),
      (
        BackupAction::ImportJson,
        "document-open-symbolic",
        "import.json",
        "import.json_detail",
        "",
      ),
      (
        BackupAction::RestoreFile,
        "document-open-recent-symbolic",
        "backup.restore_file",
        "backup.restore_file_detail",
        "",
      ),
    ] {
      list.append(&picker::row(icon, &texts.tr(label), &texts.tr(detail), key));
      actions.push(action);
    }
    for (index, entry) in entries.iter().enumerate() {
      let icon = if entry.kind == BackupKind::Manual {
        "drive-harddisk-symbolic"
      } else {
        "security-high-symbolic"
      };
      list.append(&picker::row(
        icon,
        &entry.file_name,
        &prompts::backup_detail(texts, entry),
        "",
      ));
      actions.push(BackupAction::Restore(index));
    }
    let info = if entries.is_empty() {
      texts.tr("backup.empty")
    } else {
      texts.tr("backup.restore_hint")
    };
    self.backups.info.set_text(&format!(
      "{info}\n{}",
      self.paths.sqlite_backups_dir().display()
    ));
    let mut state = self.state.borrow_mut();
    state.backups = entries;
    state.backup_actions = actions;
    drop(state);
    if let Some(row) = list.row_at_index(selected.unwrap_or(0).max(0)) {
      list.select_row(Some(&row));
    }
  }

  fn backup_action(self: &Rc<Self>, action: BackupAction) {
    match action {
      BackupAction::Create => {
        let result = self
          .store
          .borrow()
          .create_backup(&self.paths.sqlite_backups_dir(), BackupKind::Manual);
        match result {
          Ok(path) => {
            self.render_backups();
            self.inform(
              &self
                .texts
                .tr_args("backup.created", [("file", prompts::file_name(&path))]),
            );
          }
          Err(error) => self.fail(&error),
        }
      }
      BackupAction::ExportJson => {
        let path = export::default_export_path(&self.paths.json_backups_dir());
        self.export_to(&path);
      }
      BackupAction::ExportJsonTo => self.choose_export_file(),
      BackupAction::ImportJson => self.choose_file(
        "import.choose_file",
        "file.filter_json",
        "json",
        self.paths.json_backups_dir(),
        |ui, path| ui.ask_import(&path),
      ),
      BackupAction::RestoreFile => self.choose_file(
        "backup.choose_file",
        "file.filter_database",
        "db",
        self.paths.sqlite_backups_dir(),
        |ui, path| ui.ask_restore(&path),
      ),
      BackupAction::Restore(index) => {
        let path = self
          .state
          .borrow()
          .backups
          .get(index)
          .map(|entry| entry.path.clone());
        if let Some(path) = path {
          self.ask_restore(&path);
        }
      }
    }
  }

  fn export_to(&self, path: &Path) {
    let result = self.store.borrow().export_json(path);
    match result {
      Ok(_) => self.inform(
        &self
          .texts
          .tr_args("export.done", [("file", path.display().to_string())]),
      ),
      Err(error) => self.fail(&error),
    }
  }

  fn ask_restore(&self, path: &Path) {
    match backup::verify_backup(path) {
      Ok(report) => {
        let prompt = prompts::restore(&self.texts, path, report);
        self.ask(Pending::Restore(path.to_path_buf()), &prompt);
      }
      Err(error) => self.fail(&error),
    }
  }

  fn ask_import(&self, path: &Path) {
    match export::read_export(path) {
      Ok(document) => {
        let prompt = prompts::import(&self.texts, path, &document);
        self.ask(Pending::Import(path.to_path_buf()), &prompt);
      }
      Err(error) => self.fail(&error),
    }
  }

  fn file_filters(&self, label: &str, suffix: &str) -> gio::ListStore {
    let filter = gtk::FileFilter::new();
    filter.set_name(Some(&self.texts.tr(label)));
    filter.add_suffix(suffix);
    let filters = gio::ListStore::new::<gtk::FileFilter>();
    filters.append(&filter);
    filters
  }

  fn choose_file(
    self: &Rc<Self>,
    title: &str,
    filter: &str,
    suffix: &str,
    folder: PathBuf,
    chosen: fn(&Rc<Self>, PathBuf),
  ) {
    let dialog = gtk::FileDialog::builder()
      .title(self.texts.tr(title))
      .modal(true)
      .filters(&self.file_filters(filter, suffix))
      .initial_folder(&gio::File::for_path(folder))
      .build();
    let ui = Rc::downgrade(self);
    dialog.open(
      Some(&self.window),
      None::<&gio::Cancellable>,
      move |result| {
        let Some(ui) = ui.upgrade() else { return };
        // Dismissing the dialog is not an error.
        if let Some(path) = result.ok().and_then(|file| file.path()) {
          chosen(&ui, path);
        }
      },
    );
  }

  fn choose_export_file(self: &Rc<Self>) {
    let suggestion = export::default_export_path(&self.paths.exports_dir());
    let mut builder = gtk::FileDialog::builder()
      .title(self.texts.tr("export.choose_file"))
      .modal(true)
      .filters(&self.file_filters("file.filter_json", "json"))
      .initial_folder(&gio::File::for_path(self.paths.exports_dir()));
    if let Some(name) = suggestion.file_name().and_then(|name| name.to_str()) {
      builder = builder.initial_name(name);
    }
    let ui = Rc::downgrade(self);
    builder.build().save(
      Some(&self.window),
      None::<&gio::Cancellable>,
      move |result| {
        let Some(ui) = ui.upgrade() else { return };
        if let Some(path) = result.ok().and_then(|file| file.path()) {
          ui.export_to(&path);
        }
      },
    );
  }

  // Settings ------------------------------------------------------------------

  fn show_settings(&self) {
    widgets::show_notice(&self.notice, None);
    self.render_settings();
    self.show_page(SETTINGS);
  }

  fn render_settings(&self) {
    let texts = &self.texts;
    let config = self.config.borrow();
    let list = &self.settings.list;
    let selected = list.selected_row().map_or(0, |row| row.index());
    list.remove_all();
    let mut interface = texts.tr(match config.interface {
      Interface::Gui => "settings.interface_gui",
      Interface::Tui => "settings.interface_tui",
    });
    if config.shares_interface() {
      interface = format!("{interface} · {}", texts.tr("settings.interface_shared"));
    }
    let completed = texts.tr(if config.show_completed {
      "settings.on"
    } else {
      "settings.off"
    });
    list.append(&picker::row(
      "preferences-desktop-display-symbolic",
      &texts.tr("settings.interface"),
      &interface,
      "",
    ));
    list.append(&picker::row(
      "object-select-symbolic",
      &texts.tr("settings.show_completed"),
      &format!(
        "{completed} · {}",
        texts.tr("settings.show_completed_detail")
      ),
      "",
    ));
    list.append(&picker::row(
      "folder-open-symbolic",
      &texts.tr("settings.open_folder"),
      &self.paths.root().display().to_string(),
      "",
    ));
    self
      .settings
      .info
      .set_text(&texts.tr("settings.portability"));
    if let Some(row) = list.row_at_index(selected) {
      list.select_row(Some(&row));
    }
  }

  fn settings_action(self: &Rc<Self>, action: SettingsAction) {
    match action {
      SettingsAction::Interface | SettingsAction::ShowCompleted => {
        let saved = {
          let mut config = self.config.borrow_mut();
          if action == SettingsAction::Interface {
            config.toggle_interface(&self.paths.config_file())
          } else {
            config.show_completed = !config.show_completed;
            self.state.borrow_mut().completed_shown.clear();
            config.save(&self.paths.config_file())
          }
        };
        match saved {
          Ok(()) => self.inform(&self.texts.tr("settings.saved")),
          Err(error) => self.fail(&error),
        }
        self.render_settings();
        self.focus_list(&self.settings.list);
        self.reload(Focus::Keep);
      }
      SettingsAction::OpenFolder => {
        if let Err(error) = self.paths.create_directories() {
          log::warn!("cannot create the data folder: {error}");
        }
        let file = gio::File::for_path(self.paths.root());
        gtk::FileLauncher::new(Some(&file)).launch(
          Some(&self.window),
          None::<&gio::Cancellable>,
          |result| {
            if let Err(error) = result {
              log::warn!("cannot open the data folder: {error}");
            }
          },
        );
      }
    }
  }
}
