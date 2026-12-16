//! Terminal interface of ARGVUS TODO.
//!
//! Same data, operations and rules as the GTK window (both call
//! `argvus-todo-core`), drawn with the shared ARGVUS Ratatui chrome. The loop
//! polls the database between keys, so a change made in the window or by the
//! command line shows up here within a tick.

mod app;
mod draw;
mod hints;
mod markdown;
mod task_page;

pub use app::{
  App, BoardRow, DescriptionTab, Flow, Overlay, Page, Pane, ProjectRow, TaskField, TaskForm,
  TaskTarget,
};

use argvus_theme::LiveTheme;
use argvus_todo_core::config::Config;
use argvus_todo_core::paths::Paths;
use argvus_todo_core::texts::Texts;
use argvus_todo_core::{Result, Store};
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use crossterm::event::{
  self, Event, KeyCode, KeyEventKind, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
  PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use std::time::Duration;

/// How long the loop waits for a key before it checks the database.
const TICK: Duration = Duration::from_millis(250);

/// The kitty keyboard protocol, on while no text field has the keyboard.
///
/// In the legacy encoding a terminal sends `C` both for Shift+C and for C
/// with Caps Lock on, so `c` (one section) and `Shift+C` (every section)
/// would swap under Caps Lock. With every key reported as an escape code,
/// Caps Lock alone sends the lower-case letter and Shift sends the shifted
/// one (alternate keys), so Shift alone picks the upper-case keys. Text
/// fields turn it off, because there Caps Lock must type capitals. A
/// terminal without the protocol keeps the legacy encoding.
struct KeyReports {
  supported: bool,
  active: bool,
}

impl KeyReports {
  const FLAGS: KeyboardEnhancementFlags = KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
    .union(KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES)
    .union(KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS);

  fn new() -> Self {
    Self {
      supported: crossterm::terminal::supports_keyboard_enhancement().unwrap_or(false),
      active: false,
    }
  }

  fn set(&mut self, on: bool) -> std::io::Result<()> {
    if !self.supported || on == self.active {
      return Ok(());
    }
    let mut out = std::io::stdout();
    if on {
      execute!(out, PushKeyboardEnhancementFlags(Self::FLAGS))?;
    } else {
      execute!(out, PopKeyboardEnhancementFlags)?;
    }
    self.active = on;
    Ok(())
  }
}

impl Drop for KeyReports {
  fn drop(&mut self) {
    // Leaving the alternate screen drops it too; pop it first all the same.
    let _ = self.set(false);
  }
}

/// Opens the database and the settings for the TUI.
pub fn open(paths: Paths) -> Result<App> {
  let store = Store::open(&paths.database())?;
  let config = Config::load_with_desktop(&paths.config_file());
  Ok(App::new(Texts::load(), store, paths, config))
}

/// Runs the TUI until the user quits.
pub fn run(mut app: App) -> std::io::Result<()> {
  let mut theme = LiveTheme::default();
  install_panic_hook();
  let mut guard = TerminalGuard::new()?;
  // Declared after the guard, so it is dropped before the guard restores
  // the terminal.
  let mut key_reports = KeyReports::new();
  let mut redraw = true;
  loop {
    key_reports.set(!app.is_typing())?;
    redraw |= theme.refresh();
    redraw |= app.refresh_if_changed();
    if redraw {
      guard
        .terminal_mut()
        .draw(|frame| draw::draw(frame, &app, &theme))?;
      redraw = false;
    }
    if !event::poll(TICK)? {
      continue;
    }
    let flow = match event::read()? {
      // The protocol also reports Shift or Ctrl pressed alone.
      Event::Key(key) if matches!(key.code, KeyCode::Modifier(_)) => continue,
      Event::Key(key) if key.kind != KeyEventKind::Release => app.key(key),
      Event::Paste(text) => {
        app.paste(&text);
        Flow::Continue
      }
      Event::Resize(..) => Flow::Continue,
      _ => continue,
    };
    if flow == Flow::Quit {
      return Ok(());
    }
    redraw = true;
  }
}

/// Draws one frame into a test terminal.
#[doc(hidden)]
pub fn draw_for_test(frame: &mut ratatui::Frame, app: &App, theme: &argvus_theme::Theme) {
  draw::draw(frame, app, theme);
}
