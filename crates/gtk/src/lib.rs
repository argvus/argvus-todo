//! GTK 4 interface of ARGVUS TODO.
//!
//! The main window is a regular application window (it can be moved, resized
//! and sent to another workspace) themed with the shared ARGVUS picker frame.
//! The quick-add overlay is a layer-shell surface. Both only call
//! `argvus-todo-core`; this crate builds widgets and maps keys.

mod board_header;
mod markdown;
mod pages;
mod quick_add;
mod widgets;
mod window;

use argvus_todo_core::paths::Paths;
use argvus_todo_core::texts::Texts;
use argvus_todo_core::{APPLICATION_ID, Error};
use gtk::prelude::*;
use gtk::{gio, glib};
use std::cell::RefCell;
use std::process::ExitCode;
use std::rc::Rc;

/// Application ID of the quick-add overlay; separate from the window's, so
/// both can be open at the same time.
const QUICK_ADD_ID: &str = "org.argvus.Todo.QuickAdd";

/// Opens the window and returns when it closes. A second launch raises the
/// open window.
pub fn run(paths: Paths) -> ExitCode {
  let application = gtk::Application::builder()
    .application_id(APPLICATION_ID)
    .build();
  // The window's handlers hold weak references; this keeps it alive for as
  // long as the application runs.
  let open = Rc::new(RefCell::new(None));
  application.connect_activate(move |application| {
    if let Some(window) = application.active_window() {
      window.present();
      return;
    }
    let texts = load_texts();
    match window::Ui::build(application, texts, paths.clone()) {
      Ok(ui) => {
        ui.present();
        *open.borrow_mut() = Some(ui);
      }
      Err(error) => startup_failed(application, &paths, &error),
    }
  });
  exit_code(application.run_with_args::<&str>(&[]))
}

/// Opens the quick-add overlay and returns when it closes.
pub fn run_quick_add(paths: Paths) -> ExitCode {
  let application = gtk::Application::builder()
    .application_id(QUICK_ADD_ID)
    .build();
  let open = Rc::new(RefCell::new(None));
  application.connect_activate(move |application| {
    if let Some(window) = application.active_window() {
      window.present();
      return;
    }
    match quick_add::build(application, load_texts(), &paths) {
      Ok(quick) => *open.borrow_mut() = Some(quick),
      Err(error) => startup_failed(application, &paths, &error),
    }
  });
  exit_code(application.run_with_args::<&str>(&[]))
}

/// Reports why the interface cannot start, on standard error and in a
/// dialog (it is usually started from a menu, with no terminal to read), and
/// quits when the dialog closes.
fn startup_failed(application: &gtk::Application, paths: &Paths, error: &Error) {
  log::error!("cannot start: {error}");
  let texts = Texts::load();
  let mut detail = error.to_string();
  if let Error::Corrupted { path, .. } | Error::ForeignDatabase { path } = error
    && *path == paths.database()
  {
    detail = format!(
      "{detail}\n\n{}",
      texts.recovery_hint(&paths.sqlite_backups_dir())
    );
  }
  let message = texts.tr(error.message_key());
  eprintln!("argvus-todo: {message}\n  {detail}");
  let hold = application.hold();
  let application = application.clone();
  gtk::AlertDialog::builder()
    .modal(true)
    .message(message)
    .detail(detail)
    .buttons([texts.tr("hint.close")])
    .build()
    .choose(None::<&gtk::Window>, gio::Cancellable::NONE, move |_| {
      drop(hold);
      application.quit();
    });
}

fn load_texts() -> Texts {
  let texts = Texts::load();
  if texts.is_right_to_left() {
    gtk::Widget::set_default_direction(gtk::TextDirection::Rtl);
  }
  texts
}

fn exit_code(code: glib::ExitCode) -> ExitCode {
  if code == glib::ExitCode::SUCCESS {
    ExitCode::SUCCESS
  } else {
    ExitCode::FAILURE
  }
}
