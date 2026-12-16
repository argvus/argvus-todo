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

pub use app::{App, BoardRow, Flow, Overlay, Page, Pane, ProjectRow};

use argvus_theme::LiveTheme;
use argvus_todo_core::config::Config;
use argvus_todo_core::paths::Paths;
use argvus_todo_core::texts::Texts;
use argvus_todo_core::{Result, Store};
use argvus_tui::terminal::{TerminalGuard, install_panic_hook};
use crossterm::event::{self, Event, KeyEventKind};
use std::time::Duration;

/// How long the loop waits for a key before it checks the database.
const TICK: Duration = Duration::from_millis(250);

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
  let mut redraw = true;
  loop {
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
