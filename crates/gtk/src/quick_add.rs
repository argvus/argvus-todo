//! The quick-add overlay: a layer-shell surface over the desktop with a title
//! field and the list of sections to add to. Enter adds and closes; Esc
//! closes. Without layer-shell it is an ordinary small window.

use crate::widgets;
use argvus_theme_selector::picker;
use argvus_todo_core::paths::Paths;
use argvus_todo_core::texts::Texts;
use argvus_todo_core::{Destination, Error, Store};
use gtk::prelude::*;
use gtk::{gdk, glib};
use std::cell::RefCell;
use std::rc::Rc;

const NAMESPACE: &str = "argvus-todo-quick-add";
const SIZE: (i32, i32) = (640, 440);

pub struct QuickAdd {
  window: gtk::Window,
  texts: Texts,
  store: RefCell<Store>,
  destinations: Vec<Destination>,
  title: gtk::Entry,
  filter: gtk::SearchEntry,
  list: gtk::ListBox,
  notice: gtk::Label,
}

/// Opens the overlay. Its handlers hold weak references, so the caller keeps
/// the returned value while the application runs.
pub fn build(
  application: &gtk::Application,
  texts: Texts,
  paths: &Paths,
) -> Result<Rc<QuickAdd>, Error> {
  let store = Store::open(&paths.database())?;
  let destinations = store.destinations()?;
  let window = picker::window(NAMESPACE, &texts.tr("quick_add.title"), &texts.locale());
  window.set_application(Some(application));
  window.set_default_size(SIZE.0, SIZE.1);
  widgets::install_css(&window);
  let panel = picker::panel(&window, &texts.tr("quick_add.title"));
  let form = gtk::Box::new(gtk::Orientation::Vertical, 8);
  form.add_css_class("accent-editor");
  form.set_vexpand(true);

  let title = gtk::Entry::builder().hexpand(true).build();
  widgets::compose_dead_keys(&title);
  let caption = texts.tr("quick_add.prompt");
  title.update_property(&[gtk::accessible::Property::Label(&caption)]);
  form.append(
    &gtk::Label::builder()
      .label(&caption)
      .xalign(0.0)
      .mnemonic_widget(&title)
      .css_classes(["detail"])
      .build(),
  );
  form.append(&title);

  let filter = gtk::SearchEntry::builder()
    .placeholder_text(texts.tr("quick_add.filter"))
    .build();
  widgets::compose_dead_keys(&filter);
  let destination = texts.tr("quick_add.destination");
  form.append(&widgets::label(&destination, "detail"));
  form.append(&filter);
  let list = gtk::ListBox::builder()
    .selection_mode(gtk::SelectionMode::Single)
    .build();
  list.update_property(&[gtk::accessible::Property::Label(&destination)]);
  for entry in &destinations {
    let name = format!("{} › {}", entry.project_name, entry.section.name);
    list.append(&picker::row("view-list-symbolic", &name, "", ""));
  }
  let placeholder = widgets::label(&texts.tr("quick_add.no_results"), "detail");
  placeholder.set_margin_top(8);
  list.set_placeholder(Some(&placeholder));
  form.append(&picker::scroll(&list));

  let notice = widgets::notice();
  form.append(&notice);
  if destinations.is_empty() {
    widgets::show_notice(&notice, Some((&texts.tr("quick_add.no_sections"), true)));
  }
  panel.append(&form);
  picker::footer(
    &panel,
    &[
      ("Enter", &texts.tr("hint.add")),
      ("↑ ↓", &texts.tr("quick_add.destination")),
      ("Tab", &texts.tr("hint.next_field")),
      ("Esc", &texts.tr("hint.close")),
    ],
  );

  let quick = Rc::new(QuickAdd {
    window,
    texts,
    store: RefCell::new(store),
    destinations,
    title,
    filter,
    list,
    notice,
  });
  quick.connect_signals();
  quick.select_first();
  quick.window.present();
  quick.title.grab_focus();
  Ok(quick)
}

impl QuickAdd {
  fn connect_signals(self: &Rc<Self>) {
    let names: Vec<String> = self
      .destinations
      .iter()
      .map(|entry| format!("{} {}", entry.project_name, entry.section.name).to_lowercase())
      .collect();
    let query = Rc::new(RefCell::new(String::new()));
    let filtered = Rc::clone(&query);
    self.list.set_filter_func(move |row| {
      let query = filtered.borrow();
      usize::try_from(row.index())
        .ok()
        .and_then(|index| names.get(index))
        .is_some_and(|name| query.split_whitespace().all(|word| name.contains(word)))
    });
    let quick = Rc::downgrade(self);
    self.filter.connect_search_changed(move |entry| {
      let Some(quick) = quick.upgrade() else { return };
      *query.borrow_mut() = entry.text().trim().to_lowercase();
      quick.list.invalidate_filter();
      quick.select_first();
    });

    let quick = Rc::downgrade(self);
    self.title.connect_activate(move |_| {
      if let Some(quick) = quick.upgrade() {
        quick.add();
      }
    });
    let quick = Rc::downgrade(self);
    self.filter.connect_activate(move |_| {
      if let Some(quick) = quick.upgrade() {
        quick.add();
      }
    });
    let quick = Rc::downgrade(self);
    self.list.connect_row_activated(move |list, row| {
      list.select_row(Some(row));
      if let Some(quick) = quick.upgrade() {
        quick.add();
      }
    });

    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let quick = Rc::downgrade(self);
    keys.connect_key_pressed(move |_, key, _, _| {
      let Some(quick) = quick.upgrade() else {
        return glib::Propagation::Proceed;
      };
      match key {
        gdk::Key::Escape => quick.window.close(),
        gdk::Key::Up => quick.step(-1),
        gdk::Key::Down => quick.step(1),
        _ => return glib::Propagation::Proceed,
      }
      glib::Propagation::Stop
    });
    self.window.add_controller(keys);
  }

  /// Rows that pass the filter, in order.
  fn visible_rows(&self) -> Vec<gtk::ListBoxRow> {
    (0..)
      .map_while(|index| self.list.row_at_index(index))
      .filter(|row| row.is_child_visible())
      .collect()
  }

  fn select_first(&self) {
    if let Some(row) = self.visible_rows().first() {
      self.list.select_row(Some(row));
    } else {
      self.list.unselect_all();
    }
  }

  /// Moves the destination selection while the keyboard stays in the field.
  fn step(&self, delta: i32) {
    let rows = self.visible_rows();
    if rows.is_empty() {
      return;
    }
    let current = self
      .list
      .selected_row()
      .and_then(|selected| rows.iter().position(|row| *row == selected))
      .unwrap_or(0);
    let last = i32::try_from(rows.len() - 1).unwrap_or(0);
    let next = (i32::try_from(current).unwrap_or(0) + delta).clamp(0, last);
    let row = &rows[usize::try_from(next).unwrap_or(0)];
    self.list.select_row(Some(row));
    if !(self.title.has_focus() || self.filter.has_focus()) {
      row.grab_focus();
    }
  }

  fn add(&self) {
    let destination = self
      .list
      .selected_row()
      .and_then(|row| usize::try_from(row.index()).ok())
      .and_then(|index| self.destinations.get(index));
    let Some(destination) = destination else {
      let key = if self.destinations.is_empty() {
        "quick_add.no_sections"
      } else {
        "quick_add.no_results"
      };
      widgets::show_notice(&self.notice, Some((&self.texts.tr(key), true)));
      return;
    };
    let title = self.title.text();
    let result = self
      .store
      .borrow_mut()
      .create_task(destination.section.id, &title, None);
    match result {
      Ok(_) => self.window.close(),
      Err(error) => {
        log::warn!("{error}");
        widgets::show_notice(&self.notice, Some((&self.texts.error(&error), true)));
        self.title.grab_focus();
      }
    }
  }
}
