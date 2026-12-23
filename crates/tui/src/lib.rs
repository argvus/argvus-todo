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
mod mouse;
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

/// The least time between two frames the mouse asks for, about 60 a second:
/// a fast drag sends more moves than a screen can show.
const MOUSE_FRAME: Duration = Duration::from_millis(16);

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

/// The mouse, taken from the terminal only while the task editor is open.
///
/// Elsewhere the terminal keeps it, with its selection, copy and paste. The
/// modes are presses and releases (1000), moves with a button down (1002)
/// and coordinates without a limit (1006). crossterm's own capture also
/// turns on 1003, every move with no button down, which would wake the TUI
/// each time the pointer crosses the window.
///
/// A terminal shows an arrow while a program has the mouse, so the text
/// pointer is asked for (OSC 22); terminals without that ignore it.
#[derive(Default)]
struct MouseReports {
  active: bool,
}

impl MouseReports {
  const ON: &str = "\x1b[?1000h\x1b[?1002h\x1b[?1006h\x1b]22;>text\x1b\\";
  const OFF: &str = "\x1b]22;<\x1b\\\x1b[?1006l\x1b[?1002l\x1b[?1000l";

  fn set(&mut self, on: bool) -> std::io::Result<()> {
    if on != self.active {
      write_escape(if on { Self::ON } else { Self::OFF })?;
      self.active = on;
    }
    Ok(())
  }
}

impl Drop for MouseReports {
  fn drop(&mut self) {
    // The terminal is being restored: nothing is left to do on an error.
    let _ = self.set(false);
  }
}

/// Erases the rows of the task editor's fields after their text, in the
/// theme's background, where the frame left the cells out (see
/// `task_page::leave_tails`). An erased cell is empty to the terminal, so
/// its own selection copies the text without the spaces that would
/// otherwise fill the rest of each row.
///
/// Keeps what it erased last: frames that change only the text or its
/// selection, as those of a drag, find the same cells erased already.
#[derive(Default, PartialEq)]
struct ErasedTails {
  tails: Vec<(u16, u16)>,
  background: ratatui::style::Color,
  /// The size of the screen: ratatui clears it when it changes.
  screen: ratatui::layout::Rect,
}

impl ErasedTails {
  fn update(
    &mut self,
    app: &App,
    theme: &argvus_theme::Theme,
    screen: ratatui::layout::Rect,
  ) -> std::io::Result<()> {
    let wanted = Self {
      tails: app
        .task_form
        .as_ref()
        .map_or_else(Vec::new, |form| form.tails.borrow().clone()),
      background: theme.background,
      screen,
    };
    if *self != wanted {
      wanted.erase()?;
      *self = wanted;
    }
    Ok(())
  }

  fn erase(&self) -> std::io::Result<()> {
    use ratatui::backend::IntoCrossterm;
    use ratatui::crossterm::cursor::MoveTo;
    use ratatui::crossterm::queue;
    use ratatui::crossterm::style::{Color, SetBackgroundColor};
    use ratatui::crossterm::terminal::{Clear, ClearType};

    if self.tails.is_empty() {
      return Ok(());
    }
    let mut out = std::io::stdout().lock();
    queue!(out, SetBackgroundColor(self.background.into_crossterm()))?;
    for &(x, y) in &self.tails {
      queue!(out, MoveTo(x, y), Clear(ClearType::UntilNewLine))?;
    }
    queue!(out, SetBackgroundColor(Color::Reset))?;
    out.flush()
  }
}

/// What an event asks of the loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
  Quit,
  Redraw,
  /// A frame no sooner than [`MOUSE_FRAME`] after the last one.
  RedrawSoon,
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
    Event::Mouse(mouse) if app.mouse(mouse, Instant::now()) => Outcome::RedrawSoon,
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
  // The guard captures the mouse on every page; `MouseReports` takes only
  // what the task editor needs, only there.
  execute!(std::io::stdout(), DisableMouseCapture)?;
  // Declared after the guard, so they are dropped before the guard restores
  // the terminal.
  let mut key_reports = KeyReports::new()?;
  let mut mouse_reports = MouseReports::default();
  let mut erased_tails = ErasedTails::default();
  let mut redraw = true;
  let mut redraw_soon = false;
  let mut drawn: Option<Instant> = None;
  // The database and the theme are checked once a tick, not after every
  // event: a drag with the mouse sends dozens of events a second.
  let mut checked: Option<Instant> = None;
  loop {
    key_reports.set(!app.is_typing())?;
    mouse_reports.set(app.takes_mouse())?;
    if checked.is_none_or(|checked| checked.elapsed() >= TICK) {
      checked = Some(Instant::now());
      redraw |= theme.refresh();
      redraw |= app.refresh_if_changed();
    }
    redraw_soon |= app.autoscroll(Instant::now());
    let until_mouse_frame = drawn.map_or(Duration::ZERO, |drawn| {
      MOUSE_FRAME.saturating_sub(drawn.elapsed())
    });
    if redraw || (redraw_soon && until_mouse_frame.is_zero()) {
      guard.terminal_mut().draw(|frame| {
        draw::draw(frame, &app, &theme);
        // Runs before ratatui writes the frame, which leaves these cells
        // alone.
        if let Err(error) = erased_tails.update(&app, &theme, frame.area()) {
          log::warn!("Could not erase the ends of the editor's rows: {error}");
        }
      })?;
      drawn = Some(Instant::now());
      redraw = false;
      redraw_soon = false;
    }
    // Sleep until the next thing to do; without a drag that is the check.
    let mut wait = checked.map_or(Duration::ZERO, |checked| {
      TICK.saturating_sub(checked.elapsed())
    });
    if redraw_soon {
      wait = wait.min(until_mouse_frame);
    }
    if let Some(until_scroll) = app.next_autoscroll(Instant::now()) {
      wait = wait.min(until_scroll);
    }
    if !event::poll(wait)? {
      continue;
    }
    // Handle every event already waiting, then draw once.
    loop {
      match handle(&mut app, event::read()?) {
        Outcome::Quit => return Ok(()),
        Outcome::Redraw => redraw = true,
        Outcome::RedrawSoon => redraw_soon = true,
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

  #[test]
  fn the_mouse_is_reported_only_with_a_button_down() {
    assert!(MouseReports::ON.contains("?1002h"));
    assert!(!MouseReports::ON.contains("?1003h"));
    for mode in ["?1000", "?1002", "?1006"] {
      assert!(MouseReports::ON.contains(&format!("{mode}h")));
      assert!(MouseReports::OFF.contains(&format!("{mode}l")));
    }
  }
}
