//! The TUI driven by key presses, against a real database in a temporary
//! directory: every operation it offers lands in the shared store.

use argvus_todo_core::Store;
use argvus_todo_core::backup;
use argvus_todo_core::config::Config;
use argvus_todo_core::paths::Paths;
use argvus_todo_core::texts::Texts;
use argvus_todo_tui::{App, BoardRow, Flow, Overlay, Page, Pane};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Terminal;
use ratatui::backend::TestBackend;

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
  press(&mut app, KeyCode::Char('e'));
  for _ in 0.."first".len() {
    press(&mut app, KeyCode::Backspace);
  }
  type_text(&mut app, "renamed");
  press(&mut app, KeyCode::Enter);
  assert_eq!(active_titles(&app), ["renamed", "second"]);

  press(&mut app, KeyCode::Char('E'));
  type_text(&mut app, "line one");
  press(&mut app, KeyCode::Enter);
  type_text(&mut app, "line two");
  app.key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL));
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

  press(&mut app, KeyCode::Char('E'));
  app.paste("# Plan\n\n- **bold** item\n- [x] done");
  app.key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL));
  assert!(app.overlay.is_none(), "saved");
  press(&mut app, KeyCode::Char('v'));
  assert!(matches!(app.overlay, Some(Overlay::Description { .. })));
  let shown = screen(&app, 100, 30);
  for expected in ["Plan", "• bold item", "[x] done"] {
    assert!(shown.contains(expected), "{expected} missing");
  }
  assert!(!shown.contains("**"), "the markup is not shown");
  press(&mut app, KeyCode::Down);
  press(&mut app, KeyCode::Esc);
  assert!(app.overlay.is_none());
}
