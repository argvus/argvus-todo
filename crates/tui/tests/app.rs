//! The TUI driven by key presses, against a real database in a temporary
//! directory: every operation it offers lands in the shared store.

use argvus_todo_core::Store;
use argvus_todo_core::backup;
use argvus_todo_core::config::Config;
use argvus_todo_core::paths::Paths;
use argvus_todo_core::texts::Texts;
use argvus_todo_tui::{
  App, BoardRow, Clipboard, ClipboardError, DescriptionTab, Flow, Overlay, Page, Pane, TaskField,
  TaskForm,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

struct Fixture {
  _directory: tempfile::TempDir,
  paths: Paths,
}

fn fixture() -> Fixture {
  let directory = tempfile::tempdir().expect("temporary directory");
  let paths = Paths::at(directory.path().join("todo"));
  paths.create_directories().expect("directories");
  Fixture {
    _directory: directory,
    paths,
  }
}

fn app(paths: &Paths) -> App {
  let store = Store::open(&paths.database()).expect("open");
  App::new(
    Texts::for_locale("en-US"),
    store,
    paths.clone(),
    Config::default(),
  )
}

fn press(app: &mut App, code: KeyCode) -> Flow {
  app.key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn type_text(app: &mut App, text: &str) {
  for character in text.chars() {
    press(app, KeyCode::Char(character));
  }
}

/// Creates "ARGVUS" › "Development" › "first", "second" through the keys.
fn sample(app: &mut App) {
  press(app, KeyCode::Char('p'));
  type_text(app, "ARGVUS");
  press(app, KeyCode::Enter);
  assert_eq!(app.focus, Pane::Board, "a new project opens");
  press(app, KeyCode::Char('s'));
  type_text(app, "Development");
  press(app, KeyCode::Enter);
  for title in ["first", "second"] {
    press(app, KeyCode::Char('n'));
    type_text(app, title);
    press(app, KeyCode::Enter);
  }
}

fn active_titles(app: &App) -> Vec<String> {
  app
    .view
    .as_ref()
    .expect("open project")
    .sections
    .iter()
    .flat_map(|section| section.active.iter().map(|task| task.title.clone()))
    .collect()
}

/// Selects the first board row that matches, searching from the top.
fn select(app: &mut App, wanted: impl Fn(BoardRow) -> bool) {
  press(app, KeyCode::Home);
  for _ in 0..50 {
    if app.board_selection().is_some_and(&wanted) {
      return;
    }
    press(app, KeyCode::Down);
  }
  panic!("row not found");
}

#[test]
fn creates_projects_sections_and_tasks_from_the_keyboard() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  assert_eq!(active_titles(&app), ["first", "second"]);

  let reopened = Store::open(&fixture.paths.database()).expect("reopen");
  assert_eq!(
    reopened.totals().expect("totals").pending,
    2,
    "stored, not only shown"
  );
}

#[test]
fn space_completes_and_restores_tasks() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  select(&mut app, |row| matches!(row, BoardRow::Task(_)));
  press(&mut app, KeyCode::Char(' '));
  assert_eq!(active_titles(&app), ["second"]);
  assert_eq!(app.totals.completed, 1);
  assert!(
    matches!(app.board_selection(), Some(BoardRow::Task(_))),
    "the cursor moves on to the next task"
  );

  // The Completed area starts closed, opens with Enter, and Space restores.
  select(&mut app, |row| matches!(row, BoardRow::Completed(_)));
  assert!(
    !app
      .board_rows()
      .iter()
      .any(|row| matches!(row, BoardRow::CompletedTask(_)))
  );
  press(&mut app, KeyCode::Enter);
  select(&mut app, |row| matches!(row, BoardRow::CompletedTask(_)));
  // A completed task opens in the task editor too.
  press(&mut app, KeyCode::Enter);
  assert_eq!(app.page, Page::Task);
  press(&mut app, KeyCode::Esc);
  press(&mut app, KeyCode::Char(' '));
  assert_eq!(
    active_titles(&app),
    ["first", "second"],
    "restored to its place"
  );
  assert_eq!(app.totals.completed, 0);
}

#[test]
fn edits_moves_and_deletes_with_confirmation() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  select(&mut app, |row| matches!(row, BoardRow::Task(_)));
  // `e` does nothing on a task: no popup to rename it.
  press(&mut app, KeyCode::Char('e'));
  assert!(app.overlay.is_none());
  assert_eq!(app.page, Page::Main);

  // Enter opens the task editor on the title; Enter there saves.
  press(&mut app, KeyCode::Enter);
  assert_eq!(app.page, Page::Task);
  for _ in 0.."first".len() {
    press(&mut app, KeyCode::Backspace);
  }
  type_text(&mut app, "renamed");
  press(&mut app, KeyCode::Enter);
  assert_eq!(app.page, Page::Main);
  assert_eq!(active_titles(&app), ["renamed", "second"]);

  // Tab goes to the description.
  press(&mut app, KeyCode::Enter);
  press(&mut app, KeyCode::Tab);
  type_text(&mut app, "line one");
  press(&mut app, KeyCode::Enter);
  type_text(&mut app, "line two");
  app.key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL));
  assert_eq!(app.page, Page::Main, "saved");
  let view = app.view.as_ref().expect("view");
  let renamed = &view.sections[0].active[0];
  assert_eq!(renamed.description.as_deref(), Some("line one\nline two"));

  press(&mut app, KeyCode::Char('J'));
  assert_eq!(active_titles(&app), ["second", "renamed"]);

  press(&mut app, KeyCode::Char('d'));
  assert!(matches!(app.overlay, Some(Overlay::Confirm(_))));
  press(&mut app, KeyCode::Enter);
  assert_eq!(
    active_titles(&app),
    ["second", "renamed"],
    "Cancel has the focus first"
  );
  press(&mut app, KeyCode::Char('d'));
  press(&mut app, KeyCode::Char('y'));
  assert_eq!(active_titles(&app), ["second"]);
}

#[test]
fn an_empty_name_keeps_the_editor_open_with_an_error() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  press(&mut app, KeyCode::Char('p'));
  type_text(&mut app, "   ");
  press(&mut app, KeyCode::Enter);
  assert!(matches!(app.overlay, Some(Overlay::Edit { .. })));
  assert!(app.status.as_ref().is_some_and(|status| status.is_error));
  press(&mut app, KeyCode::Esc);
  assert!(app.overlay.is_none());
  assert!(app.projects.is_empty());
}

#[test]
fn deleting_a_project_removes_its_sections_and_tasks() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  press(&mut app, KeyCode::Esc);
  assert_eq!(app.focus, Pane::Projects);
  press(&mut app, KeyCode::Char('d'));
  let Some(Overlay::Confirm(confirmation)) = &app.overlay else {
    panic!("confirmation expected");
  };
  assert!(
    confirmation
      .prompt
      .message
      .contains("sections: 1, tasks: 2"),
    "{}",
    confirmation.prompt.message
  );
  press(&mut app, KeyCode::Char('y'));
  assert!(app.projects.is_empty());
  assert_eq!(app.totals.total(), 0);
}

#[test]
fn backups_are_created_and_restored_from_the_backups_page() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  press(&mut app, KeyCode::Char('b'));
  assert_eq!(app.page, Page::Backups);
  press(&mut app, KeyCode::Char('c'));
  assert_eq!(app.backups.len(), 1);
  press(&mut app, KeyCode::Char('x'));
  let exports = std::fs::read_dir(fixture.paths.json_backups_dir())
    .expect("exports")
    .count();
  assert_eq!(exports, 1, "Export JSON writes into backups/json");

  // Change the data, then restore the backup through its row.
  press(&mut app, KeyCode::Esc);
  select(&mut app, |row| matches!(row, BoardRow::Task(_)));
  press(&mut app, KeyCode::Char('d'));
  press(&mut app, KeyCode::Char('y'));
  assert_eq!(active_titles(&app), ["second"]);
  press(&mut app, KeyCode::Char('b'));
  for _ in 0..5 {
    press(&mut app, KeyCode::Down);
  }
  press(&mut app, KeyCode::Enter);
  assert!(matches!(app.overlay, Some(Overlay::Confirm(_))));
  press(&mut app, KeyCode::Char('y'));
  assert_eq!(active_titles(&app), ["first", "second"]);
  let kinds: Vec<_> = backup::list_backups(&fixture.paths.sqlite_backups_dir())
    .expect("backups")
    .iter()
    .map(|entry| entry.kind.is_safety())
    .collect();
  assert_eq!(
    kinds.iter().filter(|safety| **safety).count(),
    1,
    "a safety backup was saved"
  );
}

#[test]
fn imports_a_json_export_typed_as_a_path() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  let export = fixture.paths.exports_dir().join("all.json");
  app.store.export_json(&export).expect("export");
  app.store.create_project("Scratch").expect("project");
  app.reload();
  assert_eq!(app.projects.len(), 2);

  press(&mut app, KeyCode::Char('b'));
  for _ in 0..3 {
    press(&mut app, KeyCode::Down);
  }
  press(&mut app, KeyCode::Enter);
  app.paste("all.json");
  // The editor starts with the backups/json folder; replace it.
  let Some(Overlay::Edit { editor, .. }) = &app.overlay else {
    panic!("path editor expected");
  };
  assert!(editor.text().ends_with("all.json"));
  for _ in 0..editor.text().chars().count() {
    press(&mut app, KeyCode::Backspace);
  }
  app.paste(export.to_str().expect("UTF-8"));
  press(&mut app, KeyCode::Enter);
  assert!(matches!(app.overlay, Some(Overlay::Confirm(_))));
  press(&mut app, KeyCode::Char('y'));
  assert_eq!(app.projects.len(), 1, "the import replaced everything");
}

#[test]
fn shows_changes_made_by_the_other_interface() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  assert!(!app.refresh_if_changed());
  let mut window = Store::open(&fixture.paths.database()).expect("second interface");
  window.create_project("From the window").expect("project");
  assert!(app.refresh_if_changed());
  assert_eq!(app.projects[0].project.name, "From the window");
}

#[test]
fn settings_are_saved_to_the_config_file() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  press(&mut app, KeyCode::Char(','));
  assert_eq!(app.page, Page::Settings);
  press(&mut app, KeyCode::Down);
  press(&mut app, KeyCode::Enter);
  let saved = Config::load(&fixture.paths.config_file()).expect("config");
  assert!(saved.show_completed);
  press(&mut app, KeyCode::Esc);
  assert_eq!(app.page, Page::Main);
  assert_eq!(press(&mut app, KeyCode::Char('q')), Flow::Quit);
}

#[test]
fn draws_the_projects_sections_and_completed_area() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  select(&mut app, |row| matches!(row, BoardRow::Task(_)));
  press(&mut app, KeyCode::Char(' '));
  let theme = argvus_theme::Theme::load();
  for (width, height) in [(100, 30), (60, 18)] {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
    terminal
      .draw(|frame| argvus_todo_tui::draw_for_test(frame, &app, &theme))
      .expect("draw");
    let screen: String = terminal
      .backend()
      .buffer()
      .content()
      .iter()
      .map(|cell| cell.symbol())
      .collect();
    for expected in [
      "ARGVUS",
      "Projects",
      "Development",
      "second",
      "Completed (1)",
    ] {
      assert!(
        screen.contains(expected),
        "{width}x{height}: {expected} missing"
      );
    }
  }
  let mut terminal = Terminal::new(TestBackend::new(40, 10)).expect("terminal");
  terminal
    .draw(|frame| argvus_todo_tui::draw_for_test(frame, &app, &theme))
    .expect("draw");
  let screen: String = terminal
    .backend()
    .buffer()
    .content()
    .iter()
    .map(|cell| cell.symbol())
    .collect();
  assert!(screen.contains("too small"));
}

fn screen(app: &App, width: u16, height: u16) -> String {
  let theme = argvus_theme::Theme::load();
  let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
  terminal
    .draw(|frame| argvus_todo_tui::draw_for_test(frame, app, &theme))
    .expect("draw");
  terminal
    .backend()
    .buffer()
    .content()
    .iter()
    .map(|cell| cell.symbol())
    .collect()
}

#[test]
fn c_collapses_a_section_and_shift_c_toggles_all() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  press(&mut app, KeyCode::Char('s'));
  type_text(&mut app, "Documentation");
  press(&mut app, KeyCode::Enter);

  select(&mut app, |row| matches!(row, BoardRow::Task(_)));
  press(&mut app, KeyCode::Char('c'));
  let development = app.view.as_ref().expect("project").sections[0].section.id;
  assert_eq!(
    app.board_selection(),
    Some(BoardRow::Section(development)),
    "the cursor moves to the header of the collapsed section"
  );
  assert!(
    !app
      .board_rows()
      .iter()
      .any(|row| matches!(row, BoardRow::Task(_))),
    "its tasks are hidden"
  );
  assert!(screen(&app, 100, 30).contains("▸ Development"));
  assert!(
    Store::open(&fixture.paths.database())
      .expect("open")
      .section(development)
      .expect("section")
      .collapsed,
    "saved in the database"
  );

  press(&mut app, KeyCode::Char('C'));
  assert!(
    app
      .view
      .as_ref()
      .expect("project")
      .sections
      .iter()
      .all(|section| section.section.collapsed),
    "one was open: all collapse"
  );
  press(&mut app, KeyCode::Char('C'));
  assert!(
    app
      .view
      .as_ref()
      .expect("project")
      .sections
      .iter()
      .all(|section| !section.section.collapsed),
    "all were collapsed: all expand"
  );
  assert_eq!(active_titles(&app), ["first", "second"]);
  assert!(screen(&app, 100, 30).contains("▾ Development"));
}

#[test]
fn v_shows_the_formatted_description() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  select(&mut app, |row| matches!(row, BoardRow::Task(_)));
  press(&mut app, KeyCode::Char('v'));
  assert!(app.overlay.is_none(), "no description: nothing to show");
  assert!(app.status.is_some());

  press(&mut app, KeyCode::Enter);
  press(&mut app, KeyCode::Tab);
  app.paste("# Plan\n\n- **bold** item\n- [x] done");
  app.key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL));
  assert_eq!(app.page, Page::Main, "saved");
  assert!(
    screen(&app, 100, 30).contains("Plan"),
    "the board shows the first line of the description"
  );
  press(&mut app, KeyCode::Char('v'));
  assert!(matches!(app.overlay, Some(Overlay::Description { .. })));
  let shown = screen(&app, 100, 30);
  for expected in ["Plan", "• bold item", "󰱒 done"] {
    assert!(shown.contains(expected), "{expected} missing");
  }
  assert!(!shown.contains("**"), "the markup is not shown");
  press(&mut app, KeyCode::Down);
  press(&mut app, KeyCode::Esc);
  assert!(app.overlay.is_none());

  // Enter in the popup opens the task editor, as on the board.
  press(&mut app, KeyCode::Char('v'));
  press(&mut app, KeyCode::Enter);
  assert!(app.overlay.is_none());
  assert_eq!(app.page, Page::Task);
}

fn collapsed(app: &App) -> Vec<bool> {
  app
    .view
    .as_ref()
    .expect("project")
    .sections
    .iter()
    .map(|section| section.section.collapsed)
    .collect()
}

#[test]
fn enter_folds_a_section_and_e_renames_it() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  select(&mut app, |row| matches!(row, BoardRow::Section(_)));
  press(&mut app, KeyCode::Enter);
  assert_eq!(collapsed(&app), [true], "Enter collapses");
  assert!(app.overlay.is_none(), "and opens no editor");
  press(&mut app, KeyCode::Enter);
  assert_eq!(collapsed(&app), [false], "and expands");

  press(&mut app, KeyCode::Char('e'));
  let Some(Overlay::Edit { editor, .. }) = &app.overlay else {
    panic!("rename editor expected");
  };
  assert_eq!(editor.text(), "Development");
  type_text(&mut app, " notes");
  press(&mut app, KeyCode::Enter);
  assert_eq!(
    app.view.as_ref().expect("project").sections[0].section.name,
    "Development notes"
  );
}

#[test]
fn shift_picks_every_section_and_super_chords_are_ignored() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  press(&mut app, KeyCode::Char('s'));
  type_text(&mut app, "Documentation");
  press(&mut app, KeyCode::Enter);
  select(&mut app, |row| matches!(row, BoardRow::Section(_)));

  // With the kitty protocol, Caps Lock alone sends the lower-case letter.
  let mut caps = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE);
  caps.state = crossterm::event::KeyEventState::CAPS_LOCK;
  app.key(caps);
  assert_eq!(collapsed(&app), [true, false], "only the selected section");

  app.key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::SUPER));
  assert_eq!(
    collapsed(&app),
    [true, false],
    "Super+C belongs to the desktop"
  );

  // Shift+C as the shifted letter, or as `c` with the Shift modifier.
  app.key(KeyEvent::new(KeyCode::Char('C'), KeyModifiers::NONE));
  assert_eq!(collapsed(&app), [true, true], "one was open: all collapse");
  app.key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::SHIFT));
  assert_eq!(collapsed(&app), [false, false], "all expand");
}

#[test]
fn the_task_editor_has_a_title_and_a_description_with_a_preview_tab() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  select(&mut app, |row| matches!(row, BoardRow::Task(_)));
  press(&mut app, KeyCode::Enter);
  assert_eq!(app.page, Page::Task);
  assert!(app.is_typing(), "the title field has the keyboard");
  let shown = screen(&app, 100, 30);
  for expected in ["Edit task", "Title", "first", "Write", "Preview", "Ctrl+P"] {
    assert!(shown.contains(expected), "{expected} missing");
  }

  press(&mut app, KeyCode::Tab);
  type_text(&mut app, "**bold** text");
  app.key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL));
  let form = app.task_form.as_ref().expect("form");
  assert_eq!(form.tab, DescriptionTab::Preview);
  assert_eq!(form.field, TaskField::Description);
  assert!(!app.is_typing(), "the preview is read-only");
  let shown = screen(&app, 100, 30);
  assert!(shown.contains("bold text"), "formatted");
  assert!(!shown.contains("**bold** text"), "without the marks");
  type_text(&mut app, "x");
  assert_eq!(
    app.task_form.as_ref().expect("form").description.text(),
    "**bold** text",
    "typing does not change the text in the preview"
  );

  // Back to Write, then Esc cancels: nothing is saved.
  app.key(KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL));
  assert_eq!(
    app.task_form.as_ref().expect("form").tab,
    DescriptionTab::Write
  );
  press(&mut app, KeyCode::Esc);
  assert_eq!(app.page, Page::Main);
  let task = &app.view.as_ref().expect("view").sections[0].active[0];
  assert_eq!(task.description, None);
}

#[test]
fn a_new_task_needs_a_title_and_keeps_the_editor_open() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  press(&mut app, KeyCode::Char('n'));
  assert_eq!(app.page, Page::Task);
  press(&mut app, KeyCode::Tab);
  type_text(&mut app, "only a description");
  app.key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL));
  assert_eq!(app.page, Page::Task, "an empty title is refused");
  assert!(app.status.as_ref().is_some_and(|status| status.is_error));
  press(&mut app, KeyCode::Tab);
  type_text(&mut app, "third");
  press(&mut app, KeyCode::Enter);
  assert_eq!(app.page, Page::Main);
  assert_eq!(active_titles(&app), ["first", "second", "third"]);
  let view = app.view.as_ref().expect("view");
  assert_eq!(
    view.sections[0].active[2].description.as_deref(),
    Some("only a description")
  );
  assert!(
    matches!(app.board_selection(), Some(BoardRow::Task(id)) if id == view.sections[0].active[2].id),
    "the new task is selected"
  );
}

fn chord(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
  app.key(KeyEvent::new(code, modifiers));
}

/// Opens the first task in the task editor.
fn edit_first_task(app: &mut App) {
  select(app, |row| matches!(row, BoardRow::Task(_)));
  press(app, KeyCode::Enter);
  assert_eq!(app.page, Page::Task);
}

/// A clipboard in memory, shared with the test: what was copied, what
/// Ctrl+V pastes, and whether it fails.
#[derive(Clone, Default)]
struct FakeClipboard(Rc<RefCell<FakeState>>);

#[derive(Default)]
struct FakeState {
  copied: Vec<String>,
  content: String,
  broken: bool,
}

impl FakeClipboard {
  fn copied(&self) -> Vec<String> {
    self.0.borrow().copied.clone()
  }

  fn hold(&self, text: &str) {
    self.0.borrow_mut().content = text.to_owned();
  }

  fn break_it(&self) {
    self.0.borrow_mut().broken = true;
  }
}

impl Clipboard for FakeClipboard {
  fn copy(&mut self, text: &str) -> Result<(), ClipboardError> {
    let mut state = self.0.borrow_mut();
    if state.broken {
      return Err(ClipboardError);
    }
    state.copied.push(text.to_owned());
    state.content = text.to_owned();
    Ok(())
  }

  fn paste(&mut self) -> Result<String, ClipboardError> {
    let state = self.0.borrow();
    if state.broken {
      Err(ClipboardError)
    } else {
      Ok(state.content.clone())
    }
  }
}

fn form(app: &App) -> &TaskForm {
  app.task_form.as_ref().expect("task editor")
}

#[test]
fn ctrl_c_copies_the_selection_or_the_whole_field() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  let clipboard = FakeClipboard::default();
  app.set_clipboard(clipboard.clone());
  edit_first_task(&mut app);

  chord(&mut app, KeyCode::Char('c'), KeyModifiers::CONTROL);
  press(&mut app, KeyCode::Home);
  press(&mut app, KeyCode::Right);
  for _ in 0..3 {
    chord(&mut app, KeyCode::Right, KeyModifiers::SHIFT);
  }
  chord(&mut app, KeyCode::Char('c'), KeyModifiers::CONTROL);
  press(&mut app, KeyCode::Tab);
  type_text(&mut app, "notes");
  chord(&mut app, KeyCode::Char('a'), KeyModifiers::CONTROL);
  chord(&mut app, KeyCode::Char('c'), KeyModifiers::CONTROL);
  assert_eq!(clipboard.copied(), ["first", "irs", "notes"]);
  let status = app.status.as_ref().expect("status");
  assert_eq!(
    (status.text.as_str(), status.is_error),
    ("Copied to the clipboard", false)
  );
  assert_eq!(app.page, Page::Task, "copying keeps the editor open");
  assert_eq!(
    app.task_form.as_ref().expect("form").description.text(),
    "notes",
    "Ctrl+A and Ctrl+C do not change the text"
  );

  clipboard.break_it();
  chord(&mut app, KeyCode::Char('c'), KeyModifiers::CONTROL);
  assert!(app.status.as_ref().is_some_and(|status| status.is_error));
  let footer = screen(&app, 140, 30);
  for key in ["Ctrl+C", "Ctrl+V", "Ctrl+Z"] {
    assert!(footer.contains(key), "the footer shows {key}");
  }
}

#[test]
fn ctrl_v_pastes_the_clipboard_and_ctrl_z_undoes() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  let clipboard = FakeClipboard::default();
  clipboard.hold("pasted");
  app.set_clipboard(clipboard.clone());
  edit_first_task(&mut app);

  chord(&mut app, KeyCode::Char('v'), KeyModifiers::CONTROL);
  assert_eq!(form(&app).title.text(), "firstpasted");
  type_text(&mut app, " two words");
  assert_eq!(form(&app).title.text(), "firstpasted two words");
  let undo = |app: &mut App| chord(app, KeyCode::Char('z'), KeyModifiers::CONTROL);
  // A word at a time, then the space before it, then the paste.
  for expected in [
    "firstpasted two ",
    "firstpasted two",
    "firstpasted ",
    "firstpasted",
    "first",
    "first",
  ] {
    undo(&mut app);
    assert_eq!(form(&app).title.text(), expected);
  }
  chord(&mut app, KeyCode::Char('y'), KeyModifiers::CONTROL);
  assert_eq!(form(&app).title.text(), "firstpasted", "Ctrl+Y redoes");
  type_text(&mut app, "!");
  chord(&mut app, KeyCode::Char('y'), KeyModifiers::CONTROL);
  assert_eq!(
    form(&app).title.text(),
    "firstpasted!",
    "a new change drops what was undone"
  );

  // Deleting with Backspace is undone at once too.
  press(&mut app, KeyCode::Tab);
  type_text(&mut app, "notes");
  for _ in 0..3 {
    press(&mut app, KeyCode::Backspace);
  }
  undo(&mut app);
  assert_eq!(form(&app).description.text(), "notes");

  clipboard.break_it();
  chord(&mut app, KeyCode::Char('v'), KeyModifiers::CONTROL);
  let status = app.status.as_ref().expect("status");
  assert!(status.is_error && status.text.contains("Ctrl+Shift+V"));
  assert_eq!(form(&app).description.text(), "notes");
}

#[test]
fn ctrl_v_pastes_into_the_rename_popup() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  let clipboard = FakeClipboard::default();
  clipboard.hold(" notes");
  app.set_clipboard(clipboard);
  select(&mut app, |row| matches!(row, BoardRow::Section(_)));
  press(&mut app, KeyCode::Char('e'));
  chord(&mut app, KeyCode::Char('v'), KeyModifiers::CONTROL);
  press(&mut app, KeyCode::Enter);
  assert_eq!(
    app.view.as_ref().expect("project").sections[0].section.name,
    "Development notes"
  );
}

/// The screen as rows of text.
fn screen_rows(app: &App, width: u16, height: u16) -> Vec<String> {
  let theme = argvus_theme::Theme::load();
  let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
  terminal
    .draw(|frame| argvus_todo_tui::draw_for_test(frame, app, &theme))
    .expect("draw");
  let buffer = terminal.backend().buffer();
  (0..height)
    .map(|y| {
      (0..width)
        .map(|x| buffer[(x, y)].symbol().to_owned())
        .collect::<String>()
        .trim_end()
        .to_owned()
    })
    .collect()
}

#[test]
fn the_text_rows_of_the_task_editor_hold_only_the_text() {
  // The terminal's own mouse selection takes whole screen rows; with no
  // frame and no margin on them, it copies the text alone.
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  edit_first_task(&mut app);
  press(&mut app, KeyCode::Tab);
  app.paste("one two\nthree");
  // The preview joins the two lines into one paragraph, as Markdown does.
  for (tab, texts) in [
    (
      DescriptionTab::Write,
      ["first", "one two", "three"].as_slice(),
    ),
    (
      DescriptionTab::Preview,
      ["first", "one two three"].as_slice(),
    ),
  ] {
    if form(&app).tab != tab {
      chord(&mut app, KeyCode::Char('p'), KeyModifiers::CONTROL);
    }
    let rows = screen_rows(&app, 80, 30);
    for &text in texts {
      assert!(
        rows.iter().any(|row| row == text),
        "{tab:?}: a row holds just {text:?}: {rows:#?}"
      );
    }
    // The rest of each text row is left for the terminal to erase, not
    // drawn as spaces the selection would copy.
    let tails = form(&app).tails.borrow().clone();
    let title_row =
      u16::try_from(rows.iter().position(|row| row == "first").expect("title")).expect("row");
    assert!(
      tails.contains(&(5, title_row)),
      "{tab:?}: the title row ends after \"first\": {tails:?}"
    );
  }
}

#[test]
fn up_and_down_move_through_the_rows_of_a_long_description() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  edit_first_task(&mut app);
  press(&mut app, KeyCode::Tab);
  // Drawing the page gives the width where the description's rows break.
  screen(&app, 60, 30);
  let width = form(&app).layout.get().description_width();
  assert!(width > 10, "the description box has a width");
  // One line, three rows on screen; the cursor is at its end, column 3.
  app.paste(&"x".repeat(2 * width + 3));
  let cursor = |app: &App| app.task_form.as_ref().expect("form").description.cursor();
  press(&mut app, KeyCode::Up);
  assert_eq!(cursor(&app), width + 3, "one row up, same column");
  press(&mut app, KeyCode::Up);
  assert_eq!(cursor(&app), 3);
  press(&mut app, KeyCode::Down);
  assert_eq!(cursor(&app), width + 3);
  chord(&mut app, KeyCode::Down, KeyModifiers::SHIFT);
  let form = app.task_form.as_ref().expect("form");
  assert_eq!(
    form.description.selection(),
    Some(width + 3..2 * width + 3),
    "Shift+Down selects a row"
  );
  assert!(app.is_typing());
}

/// The size of the screen the mouse tests draw on.
const MOUSE_SCREEN: (u16, u16) = (80, 30);

/// Opens the first task with `description` in its Write tab, the cursor at
/// the start of it, and draws it, so the mouse knows where things are.
fn open_description(app: &mut App, description: &str) {
  sample(app);
  edit_first_task(app);
  press(app, KeyCode::Tab);
  app.paste(description);
  chord(app, KeyCode::Home, KeyModifiers::CONTROL);
  screen(app, MOUSE_SCREEN.0, MOUSE_SCREEN.1);
}

/// A mouse event on the row and the column of the description's box, which
/// may be outside it, followed by a frame. Returns whether it asked for one.
fn mouse(app: &mut App, kind: MouseEventKind, column: u16, row: i32) -> bool {
  let area = form(app).layout.get().description;
  let event = MouseEvent {
    kind,
    column: area.x + column,
    row: u16::try_from(i32::from(area.y) + row).expect("a row of the screen"),
    modifiers: KeyModifiers::NONE,
  };
  let has_changed = app.mouse(event, Instant::now());
  screen(app, MOUSE_SCREEN.0, MOUSE_SCREEN.1);
  has_changed
}

const PRESS: MouseEventKind = MouseEventKind::Down(MouseButton::Left);
const DRAG: MouseEventKind = MouseEventKind::Drag(MouseButton::Left);
const RELEASE: MouseEventKind = MouseEventKind::Up(MouseButton::Left);

fn numbered_lines(count: usize) -> String {
  let lines: Vec<String> = (0..count).map(|index| format!("line {index:03}")).collect();
  lines.join("\n")
}

/// Scrolls under a held drag until there is nothing more to scroll; returns
/// how many rows it moved.
fn hold(app: &mut App) -> usize {
  let mut now = Instant::now();
  let mut rows = 0;
  while let Some(wait) = app.next_autoscroll(now) {
    now += wait;
    assert!(app.autoscroll(now), "it scrolls when the wait is over");
    assert!(!app.autoscroll(now), "and only once");
    screen(app, MOUSE_SCREEN.0, MOUSE_SCREEN.1);
    rows += 1;
    assert!(rows < 1000, "the scroll ends");
  }
  rows
}

#[test]
fn a_drag_selects_only_the_description_and_copies_once() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  let clipboard = FakeClipboard::default();
  app.set_clipboard(clipboard.clone());
  open_description(&mut app, "one two\nthree\nfour");

  assert!(mouse(&mut app, PRESS, 4, 0));
  assert!(mouse(&mut app, DRAG, 2, 1));
  assert_eq!(
    form(&app).description.selected_text().as_deref(),
    Some("two\nthr"),
    "from the first character to the one under the pointer"
  );
  assert!(!mouse(&mut app, DRAG, 2, 1), "no change, no frame");
  // Far outside the box: up to the end of the text, nothing else.
  assert!(mouse(&mut app, DRAG, 70, 24));
  assert_eq!(clipboard.copied().len(), 0, "copied only on release");
  assert!(mouse(&mut app, RELEASE, 70, 24));
  assert_eq!(clipboard.copied(), ["two\nthree\nfour"]);
  assert!(app.status.as_ref().is_some_and(|status| !status.is_error));

  // Backwards, both ends included.
  mouse(&mut app, PRESS, 2, 1);
  mouse(&mut app, DRAG, 4, 0);
  mouse(&mut app, RELEASE, 4, 0);
  assert_eq!(clipboard.copied().last().expect("copy"), "two\nthr");
  // The selection is the field's: typing replaces it.
  type_text(&mut app, "X");
  assert_eq!(form(&app).description.text(), "one Xee\nfour");
}

#[test]
fn a_long_paragraph_is_copied_without_the_breaks_of_the_screen() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  let clipboard = FakeClipboard::default();
  app.set_clipboard(clipboard.clone());
  let paragraph = "word ".repeat(40);
  open_description(&mut app, &paragraph);
  mouse(&mut app, PRESS, 0, 0);
  mouse(&mut app, DRAG, 79, 5);
  mouse(&mut app, RELEASE, 79, 5);
  assert_eq!(clipboard.copied(), [paragraph]);
}

#[test]
fn a_click_moves_the_cursor_and_copies_nothing() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  let clipboard = FakeClipboard::default();
  app.set_clipboard(clipboard.clone());
  open_description(&mut app, "one two\nthree");
  press(&mut app, KeyCode::Tab);
  assert_eq!(form(&app).field, TaskField::Title);

  mouse(&mut app, PRESS, 3, 1);
  assert!(!mouse(&mut app, RELEASE, 3, 1));
  assert_eq!(form(&app).field, TaskField::Description);
  assert_eq!(form(&app).description.cursor(), 11);
  assert_eq!(form(&app).description.selection(), None);
  assert!(clipboard.copied().is_empty());
  // The rule above the box belongs to no field.
  assert!(!mouse(&mut app, PRESS, 3, -1));
  assert!(!mouse(&mut app, DRAG, 3, 1));
  assert_eq!(form(&app).description.selection(), None);
}

#[test]
fn holding_a_drag_at_an_edge_scrolls_to_the_end_of_the_text() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  let text = numbered_lines(100);
  open_description(&mut app, &text);
  let height = i32::from(form(&app).layout.get().description.height);
  let hidden = 100 - usize::try_from(height).expect("height");

  mouse(&mut app, PRESS, 0, 2);
  assert_eq!(app.next_autoscroll(Instant::now()), None, "not moved yet");
  mouse(&mut app, DRAG, 0, height - 2);
  assert_eq!(app.next_autoscroll(Instant::now()), None, "inside the box");
  // Below the box, over the hints.
  mouse(&mut app, DRAG, 79, height + 2);
  assert!(app.next_autoscroll(Instant::now()).is_some());
  // Back inside, it stops.
  mouse(&mut app, DRAG, 0, 3);
  assert_eq!(app.next_autoscroll(Instant::now()), None);
  assert_eq!(form(&app).scroll.get(), 0);

  mouse(&mut app, DRAG, 79, height + 2);
  assert_eq!(hold(&mut app), hidden);
  assert_eq!(form(&app).scroll.get(), hidden);
  let selected = form(&app).description.selected_text().expect("selection");
  assert_eq!(selected, text[2 * "line 000\n".len()..]);

  // And up, from the last row to the start of the text.
  mouse(&mut app, RELEASE, 79, height + 2);
  let height = i32::from(form(&app).layout.get().description.height);
  mouse(&mut app, PRESS, 79, height - 1);
  mouse(&mut app, DRAG, 0, -2);
  assert!(hold(&mut app) > 0);
  assert_eq!(form(&app).scroll.get(), 0);
  assert_eq!(app.next_autoscroll(Instant::now()), None);
  let range = form(&app).description.selection().expect("selection");
  assert_eq!(range.start, 0);
  assert!(range.end > text.chars().count() - 2 * "line 000\n".len());
}

#[test]
fn the_wheel_scrolls_the_description_and_a_key_returns_to_the_cursor() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  open_description(&mut app, &numbered_lines(60));
  assert!(
    !mouse(&mut app, MouseEventKind::ScrollUp, 0, 1),
    "at the top"
  );
  assert!(mouse(&mut app, MouseEventKind::ScrollDown, 0, 1));
  assert!(mouse(&mut app, MouseEventKind::ScrollDown, 0, 1));
  assert_eq!(form(&app).scroll.get(), 6);
  assert_eq!(form(&app).description.cursor(), 0, "the cursor stays");
  // A click takes the row it points at, and the text does not jump.
  mouse(&mut app, PRESS, 0, 1);
  assert_eq!(form(&app).description.cursor(), 7 * "line 000\n".len());
  // With the button down the selection grows with the scroll.
  mouse(&mut app, DRAG, 0, 2);
  mouse(&mut app, MouseEventKind::ScrollDown, 0, 2);
  assert_eq!(form(&app).scroll.get(), 9);
  assert_eq!(form(&app).description.selection(), Some(7 * 9..11 * 9 + 1));
  mouse(&mut app, RELEASE, 0, 2);

  for _ in 0..40 {
    mouse(&mut app, MouseEventKind::ScrollDown, 0, 1);
  }
  let end = form(&app).layout.get().description_end;
  assert_eq!(form(&app).scroll.get(), end, "the last row at the bottom");
  chord(&mut app, KeyCode::Home, KeyModifiers::CONTROL);
  screen(&app, MOUSE_SCREEN.0, MOUSE_SCREEN.1);
  assert_eq!(form(&app).scroll.get(), 0);
}

#[test]
fn the_preview_selects_the_text_it_shows() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  let clipboard = FakeClipboard::default();
  app.set_clipboard(clipboard.clone());
  let items: String = (0..60)
    .map(|index| format!("- item **{index}**\n"))
    .collect();
  open_description(&mut app, &items);
  chord(&mut app, KeyCode::Char('p'), KeyModifiers::CONTROL);
  screen(&app, MOUSE_SCREEN.0, MOUSE_SCREEN.1);

  mouse(&mut app, PRESS, 2, 1);
  mouse(&mut app, DRAG, 40, 2);
  let theme = argvus_theme::Theme::load();
  let area = form(&app).layout.get().description;
  let buffer = draw(&app, &theme, MOUSE_SCREEN.0, MOUSE_SCREEN.1);
  let selected: Vec<(u16, u16)> = buffer
    .area
    .positions()
    .filter(|position| buffer[*position].bg == theme.selected_background)
    .filter(|position| area.contains(*position))
    .map(|position| (position.x - area.x, position.y - area.y))
    .collect();
  let expected: Vec<(u16, u16)> = (2..8)
    .map(|x| (x, 1))
    .chain((0..8).map(|x| (x, 2)))
    .collect();
  assert_eq!(selected, expected, "the text alone is highlighted");
  mouse(&mut app, RELEASE, 40, 2);
  assert_eq!(clipboard.copied(), ["item 1\n• item 2"]);
  // Ctrl+C copies the same selection again; a click clears it.
  chord(&mut app, KeyCode::Char('c'), KeyModifiers::CONTROL);
  assert_eq!(clipboard.copied().len(), 2);
  assert_eq!(clipboard.copied()[1], "item 1\n• item 2");
  mouse(&mut app, PRESS, 0, 0);
  mouse(&mut app, RELEASE, 0, 0);
  chord(&mut app, KeyCode::Char('c'), KeyModifiers::CONTROL);
  assert_eq!(clipboard.copied()[2], items, "all of it, as written");

  let height = i32::from(area.height);
  mouse(&mut app, PRESS, 0, 0);
  mouse(&mut app, DRAG, 79, height + 1);
  assert!(hold(&mut app) > 0);
  mouse(&mut app, RELEASE, 79, height + 1);
  let copied = clipboard.copied()[3].clone();
  assert_eq!(copied.lines().count(), 60, "the rows out of view too");
  assert!(copied.starts_with("• item 0\n") && copied.ends_with("\n• item 59"));
}

#[test]
fn the_preview_shows_the_text_as_last_written() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  open_description(&mut app, "before");
  let toggle = |app: &mut App| chord(app, KeyCode::Char('p'), KeyModifiers::CONTROL);
  toggle(&mut app);
  assert!(screen(&app, 80, 30).contains("before"));
  toggle(&mut app);
  type_text(&mut app, "**new** ");
  toggle(&mut app);
  let rows = screen_rows(&app, 80, 30);
  assert!(rows.iter().any(|row| row == "new before"), "{rows:#?}");
}

#[test]
fn a_drag_on_the_title_selects_the_title() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  let clipboard = FakeClipboard::default();
  app.set_clipboard(clipboard.clone());
  open_description(&mut app, "notes");
  let title =
    i32::from(form(&app).layout.get().title.y) - i32::from(form(&app).layout.get().description.y);
  mouse(&mut app, PRESS, 1, title);
  mouse(&mut app, DRAG, 3, title);
  // Over the description the drag still belongs to the title.
  mouse(&mut app, DRAG, 2, 0);
  mouse(&mut app, RELEASE, 2, 0);
  assert_eq!(form(&app).field, TaskField::Title);
  assert_eq!(clipboard.copied(), ["ir"]);
  assert_eq!(form(&app).description.selection(), None);

  // A title wider than the box stays still under the pointer.
  press(&mut app, KeyCode::End);
  type_text(&mut app, &" wide".repeat(30));
  screen(&app, MOUSE_SCREEN.0, MOUSE_SCREEN.1);
  let start = form(&app).layout.get().title_start;
  assert!(start > 0);
  mouse(&mut app, PRESS, 10, title);
  mouse(&mut app, DRAG, 5, title);
  assert_eq!(form(&app).layout.get().title_start, start);
  assert_eq!(form(&app).title.selection(), Some(start + 5..start + 11));
}

#[test]
fn the_right_button_pastes_and_other_pages_leave_the_mouse_alone() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  let clipboard = FakeClipboard::default();
  clipboard.hold("pasted ");
  app.set_clipboard(clipboard);
  assert!(!app.takes_mouse(), "the board has no mouse controls");
  open_description(&mut app, "notes");
  assert!(app.takes_mouse());
  assert!(mouse(
    &mut app,
    MouseEventKind::Down(MouseButton::Right),
    0,
    0
  ));
  assert_eq!(form(&app).description.text(), "pasted notes");
  press(&mut app, KeyCode::Esc);
  assert!(!app.takes_mouse());
}

#[test]
fn accented_letters_are_typed_and_saved() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  edit_first_task(&mut app);
  type_text(&mut app, " ação é");
  press(&mut app, KeyCode::Tab);
  type_text(&mut app, "Ãü ç");
  chord(&mut app, KeyCode::Char('s'), KeyModifiers::CONTROL);
  assert_eq!(app.page, Page::Main);
  let task = &app.view.as_ref().expect("view").sections[0].active[0];
  assert_eq!(task.title, "first ação é");
  assert_eq!(task.description.as_deref(), Some("Ãü ç"));
}

/// Fills the store with one project whose sections have the given names and
/// numbers of pending and completed tasks, all collapsed.
fn board(app: &mut App, project: &str, sections: &[(&str, usize, usize)]) {
  let project = app.store.create_project(project).expect("project").id;
  for &(name, pending, completed) in sections {
    let section = app.store.create_section(project, name).expect("section").id;
    for index in 0..pending + completed {
      let task = app
        .store
        .create_task(section, &format!("task {index}"), None)
        .expect("task");
      if index >= pending {
        app.store.toggle_task(task.id).expect("complete");
      }
    }
  }
  app
    .store
    .set_sections_collapsed(project, true)
    .expect("collapse");
  app.reload();
}

fn draw(app: &App, theme: &argvus_theme::Theme, width: u16, height: u16) -> Buffer {
  let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
  terminal
    .draw(|frame| argvus_todo_tui::draw_for_test(frame, app, theme))
    .expect("draw");
  terminal.backend().buffer().clone()
}

/// The symbols of row `y`, one per cell.
fn row_cells(buffer: &Buffer, y: u16) -> Vec<&str> {
  (0..buffer.area.width)
    .map(|x| buffer[(x, y)].symbol())
    .collect()
}

/// The row that shows `text`.
fn row_of(buffer: &Buffer, text: &str) -> u16 {
  (0..buffer.area.height)
    .find(|y| row_cells(buffer, *y).concat().contains(text))
    .unwrap_or_else(|| panic!("{text:?} is not on the screen"))
}

/// The cells of row `y`, from `from` on, that show a digit.
fn digits(buffer: &Buffer, y: u16, from: u16) -> Vec<(u16, String)> {
  (from..buffer.area.width)
    .filter(|x| {
      buffer[(*x, y)]
        .symbol()
        .chars()
        .all(|character| character.is_ascii_digit())
    })
    .map(|x| (x, buffer[(x, y)].symbol().to_owned()))
    .collect()
}

#[test]
fn section_counts_are_aligned_and_colored_by_state() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  let long = "A very long section name ".repeat(4);
  board(
    &mut app,
    "ARGVUS",
    &[
      ("Selected", 1, 1),
      ("Plain", 2, 0),
      ("セクション", 0, 3),
      (long.trim(), 4, 5),
    ],
  );
  let theme = argvus_theme::Theme::load();
  let buffer = draw(&app, &theme, 100, 30);
  let sidebar = 26;
  let rows: Vec<Vec<(u16, String)>> = ["Plain", "セ", "A very long"]
    .iter()
    .map(|name| digits(&buffer, row_of(&buffer, name), sidebar))
    .collect();
  let numbers: Vec<Vec<&str>> = rows
    .iter()
    .map(|row| row.iter().map(|(_, digit)| digit.as_str()).collect())
    .collect();
  assert_eq!(numbers, [["2", "0"], ["0", "3"], ["4", "5"]]);
  let columns = [rows[0][0].0, rows[0][1].0];
  for row in &rows {
    assert_eq!([row[0].0, row[1].0], columns, "{rows:?}");
  }
  // The numbers end under the end of their titles.
  let header = row_cells(&buffer, row_of(&buffer, "Section  ")).concat();
  for (title, column) in ["Pending", "Completed"].iter().zip(columns) {
    let end = header.rfind(title).expect("title") + title.len();
    let end = header[..end].chars().count() - 1;
    assert_eq!(end, usize::from(column), "{title}");
  }
  let plain = row_of(&buffer, "Plain");
  let japanese = row_of(&buffer, "セ");
  assert_eq!(buffer[(columns[0], plain)].fg, theme.warning);
  assert_eq!(buffer[(columns[1], plain)].fg, theme.muted, "zero");
  assert_eq!(buffer[(columns[0], japanese)].fg, theme.muted, "zero");
  assert_eq!(buffer[(columns[1], japanese)].fg, theme.success);

  // The selected row of the pane with the keyboard uses the selection colors.
  press(&mut app, KeyCode::Tab);
  let buffer = draw(&app, &theme, 100, 30);
  let selected = &buffer[(columns[0], row_of(&buffer, "Selected"))];
  assert_eq!(selected.fg, theme.selected_foreground);
  assert_eq!(selected.bg, theme.selected_background);
}

#[test]
fn the_header_and_the_project_show_their_totals_and_progress() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  board(&mut app, "ARGVUS", &[("One", 2, 25)]);
  board(&mut app, "Other", &[("Two", 4, 2)]);
  let rows = screen_rows(&app, 100, 30);
  assert!(rows[1].contains("Pending 6   Completed 27   Total 33"));
  assert!(
    rows
      .iter()
      .any(|row| row.contains("Pending 2   Completed 25   Total 27"))
  );
  assert!(rows.iter().any(|row| row.contains("█▊  93% complete")));
  // Without room for the summary, the percentage goes to the title.
  let rows = screen_rows(&app, 60, 18);
  assert!(rows.iter().any(|row| row.contains("ARGVUS · 93%")));
  assert!(!rows.iter().any(|row| row.contains('█')));
}

#[test]
fn rules_join_the_frame_except_in_the_task_editor() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  // The divider starts at the header and ends at the footer, also with a
  // status message.
  select(&mut app, |row| matches!(row, BoardRow::Task(_)));
  press(&mut app, KeyCode::Char('v'));
  assert!(app.status.is_some());
  let theme = argvus_theme::Theme::load();
  let buffer = draw(&app, &theme, 100, 30);
  let find = |symbol: &str| {
    (0..30)
      .flat_map(|y| (0..100).map(move |x| (x, y)))
      .filter(|position| buffer[*position].symbol() == symbol)
      .collect::<Vec<_>>()
  };
  let (top, bottom) = (find("┬"), find("┴"));
  assert_eq!((top.len(), bottom.len()), (1, 1));
  let ((x, first), (last_x, last)) = (top[0], bottom[0]);
  assert_eq!(x, last_x);
  assert!((first + 1..last).all(|y| buffer[(x, y)].symbol() == "│"));
  assert_eq!(find("├"), [(0, first), (0, last)]);
  assert_eq!(find("┤"), [(99, first), (99, last)]);

  edit_first_task(&mut app);
  let shown = screen(&app, 100, 30);
  assert!(!shown.contains(['├', '┤', '┬', '┴', '│']));
}

#[test]
fn the_selected_task_stays_in_view_at_every_size() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  for index in 0..40 {
    press(&mut app, KeyCode::Char('n'));
    type_text(&mut app, &format!("extra {index}"));
    press(&mut app, KeyCode::Enter);
  }
  for (width, height) in [(60, 18), (80, 24), (100, 30), (160, 45)] {
    let rows = screen_rows(&app, width, height);
    assert!(
      rows
        .iter()
        .any(|row| row.contains('›') && row.contains("extra 39")),
      "{width}x{height}: {rows:#?}"
    );
    assert!(
      rows.iter().any(|row| row.contains("Quit")),
      "{width}x{height}: the footer ends with Quit: {rows:#?}"
    );
  }
}

#[test]
fn an_empty_row_separates_the_rows_of_hints_in_tall_terminals() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  // The hints take three rows at this width.
  for (height, distance) in [(27, 2), (28, 4), (36, 4)] {
    let rows = screen_rows(&app, 100, height);
    let row_of = |label: &str| {
      let found = rows.iter().rposition(|row| row.contains(label));
      found.unwrap_or_else(|| panic!("{label} is shown: {rows:#?}"))
    };
    assert_eq!(
      row_of("Quit") - row_of("Navigate"),
      distance,
      "{height} rows: {rows:#?}"
    );
  }
}

/// Opens the search bar and types `text` in it.
fn search(app: &mut App, text: &str) {
  press(app, KeyCode::Char('/'));
  type_text(app, text);
}

#[test]
fn slash_searches_and_every_key_types_in_the_bar() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  press(&mut app, KeyCode::Char('/'));
  assert!(!app.is_search_focused(), "nothing to search yet");
  sample(&mut app);

  search(&mut app, "q/");
  assert!(app.is_search_focused() && app.is_typing());
  assert_eq!(app.search.field.text(), "q/", "typed, not shortcuts");
  assert!(app.board_rows().is_empty());
  assert!(screen(&app, 100, 30).contains("No section or task matches “q/”"));
  press(&mut app, KeyCode::Enter);
  assert!(app.is_search_focused(), "there is no result to go to");

  // "/" again selects the text, so typing replaces it.
  press(&mut app, KeyCode::Esc);
  search(&mut app, "FIRST");
  press(&mut app, KeyCode::Down);
  assert_eq!(app.focus, Pane::Board);
  assert!(!app.is_search_focused());
  search(&mut app, "sec");
  assert_eq!(app.search.field.text(), "sec");
  assert_eq!(app.board_rows().len(), 2, "the section and the task found");
  assert!(matches!(app.board_selection(), Some(BoardRow::Task(_))));
}

#[test]
fn a_search_looks_in_collapsed_sections_and_leaves_them_collapsed() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  press(&mut app, KeyCode::Char('C'));
  assert_eq!(collapsed(&app), [true]);

  search(&mut app, "second");
  let row = app.board_selection();
  assert!(matches!(row, Some(BoardRow::Task(_))));
  assert!(screen(&app, 60, 18).contains("second"));
  press(&mut app, KeyCode::Enter);
  // Collapsing and moving could act on rows out of sight.
  for key in ['c', 'C', 'K'] {
    press(&mut app, KeyCode::Char(key));
  }
  assert_eq!(app.board_selection(), row);
  assert_eq!(collapsed(&app), [true]);
  assert_eq!(active_titles(&app), ["first", "second"]);

  press(&mut app, KeyCode::Esc);
  assert!(!app.is_searching());
  assert_eq!(app.focus, Pane::Board);
  assert!(
    matches!(app.board_selection(), Some(BoardRow::Section(_))),
    "the task is hidden again, so its section takes the cursor"
  );
}

#[test]
fn tasks_found_can_be_completed_and_deleted() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  search(&mut app, "first");
  press(&mut app, KeyCode::Enter);
  press(&mut app, KeyCode::Char(' '));
  assert_eq!(app.totals.completed, 1);
  assert!(
    app
      .board_rows()
      .iter()
      .any(|row| matches!(row, BoardRow::CompletedTask(_))),
    "still found, now completed"
  );
  press(&mut app, KeyCode::End);
  press(&mut app, KeyCode::Char('d'));
  press(&mut app, KeyCode::Char('y'));
  assert_eq!(app.totals.total(), 1);
  assert!(app.is_search_focused(), "nothing left on the board");
  assert!(app.is_searching());
}

#[test]
fn a_new_task_ends_the_search_that_would_hide_it() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  search(&mut app, "first");
  press(&mut app, KeyCode::Enter);
  press(&mut app, KeyCode::Char('n'));
  type_text(&mut app, "other");
  press(&mut app, KeyCode::Enter);
  assert!(!app.is_searching());
  assert!(app.search.field.text().is_empty());
  let Some(BoardRow::Task(id)) = app.board_selection() else {
    panic!("the cursor is on the new task");
  };
  let view = app.view.as_ref().expect("open project");
  assert_eq!(view.task(id).expect("task").title, "other");
}

#[test]
fn text_is_pasted_into_the_search_bar_and_drawn_at_every_size() {
  let fixture = fixture();
  let mut app = app(&fixture.paths);
  sample(&mut app);
  assert!(screen(&app, 60, 18).contains("/ Search sections and tasks"));
  press(&mut app, KeyCode::Char('/'));
  app.paste("dev");
  assert!(app.is_searching());
  assert!(matches!(app.board_selection(), Some(BoardRow::Section(_))));
  for (width, height) in [(60, 18), (100, 30), (200, 60)] {
    let screen = screen(&app, width, height);
    assert!(screen.contains("/ dev"), "{width}x{height}:\n{screen}");
    assert!(
      screen.contains("Development"),
      "{width}x{height}:\n{screen}"
    );
  }
  let rows = screen_rows(&app, 100, 36);
  let row_of = |text: &str| rows.iter().position(|row| row.contains(text));
  let bar = row_of("/ dev").expect("search bar");
  assert!(rows[bar + 2].contains(" Sections ─"), "{rows:#?}");
  app.paste(&"long ".repeat(40));
  assert!(screen(&app, 60, 18).contains("long"), "scrolls sideways");
}
