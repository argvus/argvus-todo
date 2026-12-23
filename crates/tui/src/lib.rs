//! Terminal interface of ARGVUS TODO.
//!
//! Same data, operations and rules as the GTK window (both call
//! `argvus-todo-core`), drawn with the shared ARGVUS Ratatui chrome. The loop
//! polls the database between keys, so a change made in the window or by the
//! command line shows up here within a tick.

mod app;
mod board_page;
mod clipboard;
mod draw;
mod field;
mod hints;
mod markdown;
mod task_page;

pub use app::{
  App, BoardRow, DescriptionTab, Flow, FormLayout, Overlay, Page, Pane, ProjectRow, TaskField,
  TaskForm, TaskTarget,
};
pub use clipboard::{Clipboard, ClipboardError};
pub use field::{Field, FieldOutcome};

use argvus_theme::LiveTheme;
use argvus_todo_core::config::Config;
use argvus_todo_core::paths::Paths;
use argvus_todo_core::texts::Texts;
use argvus_todo_core::{Result, Store};
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use crossterm::event::{
  self, DisableMouseCapture, Event, KeyCode, KeyEventKind, KeyboardEnhancementFlags,
};
use crossterm::execute;
use std::io::Write;
use std::time::{Duration, Instant};

/// How long the loop waits for a key before it checks the database.
const TICK: Duration = Duration::from_millis(250);

/// The kitty keyboard protocol, on while no text field has the keyboard.
///
/// In the legacy encoding a terminal sends `C` both for Shift+C and for C
/// with Caps Lock on, so `c` (one section) and `Shift+C` (every section)
/// would swap under Caps Lock. With every key reported as an escape code,
/// Caps Lock alone sends the lower-case letter and Shift sends the shifted
/// one (alternate keys), so Shift alone picks the upper-case keys.
///
/// Text fields turn it off: there Caps Lock must type capitals, and in that
/// mode a dead key and a letter arrive as the bare letter (the composed
/// text comes only with a flag crossterm does not read), so `´` and `a`
/// would type `a`. The TUI pushes one entry of its own on the terminal's
/// stack when it starts and then sets that entry's flags outright, rather
/// than pushing and popping per page, so no lost or extra pop can leave the
/// protocol on in a text field. A terminal without the protocol keeps the
/// legacy encoding.
struct KeyReports {
  supported: bool,
  active: bool,
}

impl KeyReports {
  const FLAGS: KeyboardEnhancementFlags = KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES
    .union(KeyboardEnhancementFlags::REPORT_ALL_KEYS_AS_ESCAPE_CODES)
    .union(KeyboardEnhancementFlags::REPORT_ALTERNATE_KEYS);

  fn new() -> std::io::Result<Self> {
    let supported = crossterm::terminal::supports_keyboard_enhancement().unwrap_or(false);
    if supported {
      // An entry of our own, with no flags, popped on drop.
      write_escape("\x1b[>0u")?;
    }
    Ok(Self {
      supported,
      active: false,
    })
  }

  fn set(&mut self, on: bool) -> std::io::Result<()> {
    if !self.supported || on == self.active {
      return Ok(());
    }
    write_escape(&Self::sequence(on))?;
    self.active = on;
    Ok(())
  }

  /// `CSI = flags ; 1 u`: replace the flags of the current entry.
  fn sequence(on: bool) -> String {
    let flags = if on { Self::FLAGS.bits() } else { 0 };
    format!("\x1b[={flags};1u")
  }
}

impl Drop for KeyReports {
  fn drop(&mut self) {
    if self.supported {
      // Back to the terminal's own entry. Leaving the alternate screen
      // drops it too; pop it first all the same.
      let _ = write_escape("\x1b[<u");
    }
  }
}

/// Erases the rows of the task editor's fields after their text, in the
/// theme's background, where the frame left the cells out (see
/// `task_page::leave_tails`). An erased cell is empty to the terminal, so
/// its mouse selection copies the text without the spaces that would
/// otherwise fill the rest of each row.
fn erase_tails(app: &App, theme: &argvus_theme::Theme) -> std::io::Result<()> {
  use ratatui::backend::IntoCrossterm;
  use ratatui::crossterm::cursor::MoveTo;
  use ratatui::crossterm::queue;
  use ratatui::crossterm::style::{Color, SetBackgroundColor};
  use ratatui::crossterm::terminal::{Clear, ClearType};

  let Some(form) = app.task_form.as_ref() else {
    return Ok(());
  };
  let tails = form.tails.borrow();
  if tails.is_empty() {
    return Ok(());
  }
  let mut out = std::io::stdout().lock();
  queue!(out, SetBackgroundColor(theme.background.into_crossterm()))?;
  for &(x, y) in tails.iter() {
    queue!(out, MoveTo(x, y), Clear(ClearType::UntilNewLine))?;
  }
  queue!(out, SetBackgroundColor(Color::Reset))?;
  out.flush()
}

/// What an event asks of the loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
  Quit,
  Redraw,
  Nothing,
}

fn handle(app: &mut App, event: Event) -> Outcome {
  match event {
    // The protocol also reports Shift or Ctrl pressed alone.
    Event::Key(key) if matches!(key.code, KeyCode::Modifier(_)) => Outcome::Nothing,
    Event::Key(key) if key.kind != KeyEventKind::Release => match app.key(key) {
      Flow::Quit => Outcome::Quit,
      Flow::Continue => Outcome::Redraw,
    },
    Event::Paste(text) => {
      app.paste(&text);
      Outcome::Redraw
    }
    Event::Resize(..) => Outcome::Redraw,
    _ => Outcome::Nothing,
  }
}

fn write_escape(sequence: &str) -> std::io::Result<()> {
  let mut out = std::io::stdout();
  out.write_all(sequence.as_bytes())?;
  out.flush()
}

/// Silences the log while the TUI owns the screen: its messages go to the
/// same terminal and would be printed over the page. Errors still show in
/// the status line.
struct QuietLog(log::LevelFilter);

impl QuietLog {
  fn new() -> Self {
    let level = log::max_level();
    log::set_max_level(log::LevelFilter::Off);
    Self(level)
  }
}

impl Drop for QuietLog {
  fn drop(&mut self) {
    log::set_max_level(self.0);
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
  let _quiet = QuietLog::new();
  let mut guard = TerminalGuard::new()?;
  // The TUI has no mouse controls. Without the capture the terminal keeps
  // the mouse: its text pointer, its selection and its copy, with no event
  // reaching the TUI. The task editor has no side borders on its text rows,
  // so that selection copies the text alone.
  execute!(std::io::stdout(), DisableMouseCapture)?;
  // Declared after the guard, so it is dropped before the guard restores
  // the terminal.
  let mut key_reports = KeyReports::new()?;
  let mut redraw = true;
  // The database and the theme are checked once a tick, not after every
  // event: a drag with the mouse sends dozens of events a second.
  let mut checked: Option<Instant> = None;
  loop {
    key_reports.set(!app.is_typing())?;
    if checked.is_none_or(|checked| checked.elapsed() >= TICK) {
      checked = Some(Instant::now());
      redraw |= theme.refresh();
      redraw |= app.refresh_if_changed();
    }
    if redraw {
      guard.terminal_mut().draw(|frame| {
        draw::draw(frame, &app, &theme);
        // Runs before ratatui writes the frame, which leaves these cells
        // alone.
        if let Err(error) = erase_tails(&app, &theme) {
          log::warn!("Could not erase the ends of the editor's rows: {error}");
        }
      })?;
      redraw = false;
    }
    let until_check = checked.map_or(Duration::ZERO, |checked| {
      TICK.saturating_sub(checked.elapsed())
    });
    if !event::poll(until_check)? {
      continue;
    }
    // Handle every event already waiting, then draw once.
    loop {
      match handle(&mut app, event::read()?) {
        Outcome::Quit => return Ok(()),
        Outcome::Redraw => redraw = true,
        Outcome::Nothing => {}
      }
      if !event::poll(Duration::ZERO)? {
        break;
      }
    }
  }
}

/// Draws one frame into a test terminal.
#[doc(hidden)]
pub fn draw_for_test(frame: &mut ratatui::Frame, app: &App, theme: &argvus_theme::Theme) {
  draw::draw(frame, app, theme);
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn key_reports_set_the_flags_outright() {
    // 1 disambiguate + 4 alternate keys + 8 every key as an escape code.
    assert_eq!(KeyReports::sequence(true), "\x1b[=13;1u");
    assert_eq!(KeyReports::sequence(false), "\x1b[=0;1u");
  }
}
