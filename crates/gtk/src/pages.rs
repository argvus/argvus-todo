//! The pages of the window besides the board: editor, confirmation, backups
//! and settings. They live in the same frame as the board (a `gtk::Stack`),
//! so nothing opens a second window.

use crate::{markdown, widgets};
use argvus_theme_selector::picker;
use argvus_todo_core::texts::Texts;
use gtk::prelude::*;

pub const MAIN: &str = "main";
pub const EDIT: &str = "edit";
pub const CONFIRM: &str = "confirm";
pub const BACKUPS: &str = "backups";
pub const SETTINGS: &str = "settings";

pub struct EditPage {
  pub root: gtk::Box,
  pub heading: gtk::Label,
  pub caption: gtk::Label,
  pub entry: gtk::Entry,
  pub description_caption: gtk::Label,
  /// The description field and its formatted preview, side by side.
  pub description_area: gtk::Paned,
  pub description: gtk::TextView,
  pub error: gtk::Label,
  pub choices: gtk::ListBox,
  pub save: gtk::ListBoxRow,
}

impl EditPage {
  pub fn description_text(&self) -> String {
    let buffer = self.description.buffer();
    buffer
      .text(&buffer.start_iter(), &buffer.end_iter(), false)
      .to_string()
  }
}

pub fn edit_page(texts: &Texts) -> EditPage {
  let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
  // The picker styles entries inside an "accent-editor" box.
  root.add_css_class("accent-editor");
  let heading = widgets::label("", "row-title");
  root.append(&heading);
  let entry = gtk::Entry::builder().hexpand(true).build();
  widgets::compose_dead_keys(&entry);
  let caption = gtk::Label::builder()
    .xalign(0.0)
    .mnemonic_widget(&entry)
    .css_classes(["detail"])
    .build();
  root.append(&caption);
  root.append(&entry);

  let description = gtk::TextView::builder()
    .wrap_mode(gtk::WrapMode::WordChar)
    .accepts_tab(false)
    .build();
  widgets::compose_dead_keys(&description);
  let label = texts.tr("task.description");
  description.update_property(&[gtk::accessible::Property::Label(&label)]);
  let description_caption = gtk::Label::builder()
    .label(&label)
    .xalign(0.0)
    .mnemonic_widget(&description)
    .css_classes(["detail"])
    .build();
  let description_box = gtk::ScrolledWindow::builder()
    .hscrollbar_policy(gtk::PolicyType::Never)
    .min_content_height(120)
    .vexpand(true)
    .child(&description)
    .build();
  let field = gtk::Box::new(gtk::Orientation::Vertical, 6);
  field.set_margin_end(8);
  field.append(&description_box);
  field.append(&widgets::label(
    &texts.tr("editor.markdown_hint"),
    "todo-markdown-hint",
  ));

  let preview = markdown::label("todo-preview-text");
  preview.set_valign(gtk::Align::Start);
  preview.set_selectable(true);
  let preview_box = gtk::ScrolledWindow::builder()
    .hscrollbar_policy(gtk::PolicyType::Never)
    .vexpand(true)
    .child(&preview)
    .css_classes(["todo-preview"])
    .build();
  let preview_column = gtk::Box::new(gtk::Orientation::Vertical, 6);
  preview_column.set_margin_start(8);
  preview_column.append(&widgets::label(
    &texts.tr("editor.preview"),
    "todo-preview-caption",
  ));
  preview_column.append(&preview_box);
  let buffer = description.buffer();
  buffer.connect_changed(move |buffer| {
    let text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), false);
    markdown::show(&preview, &text, None);
  });

  let description_area = gtk::Paned::builder()
    .orientation(gtk::Orientation::Horizontal)
    .start_child(&field)
    .end_child(&preview_column)
    .shrink_start_child(false)
    .shrink_end_child(false)
    .wide_handle(false)
    .vexpand(true)
    .css_classes(["todo-main"])
    .build();
  // Half for the text, half for the preview, once the page has its width.
  description_area.connect_realize(|paned| {
    let paned = paned.clone();
    gtk::glib::idle_add_local_once(move || paned.set_position(paned.width() / 2));
  });
  root.append(&description_caption);
  root.append(&description_area);

  let error = widgets::notice();
  error.add_css_class("todo-error");
  root.append(&error);

  let choices = gtk::ListBox::builder()
    .selection_mode(gtk::SelectionMode::Single)
    .build();
  let save = picker::row(
    "document-save-symbolic",
    &texts.tr("editor.save"),
    "",
    "Ctrl+S",
  );
  let cancel = picker::row(
    "go-previous-symbolic",
    &texts.tr("editor.cancel"),
    "",
    "Esc",
  );
  choices.append(&save);
  choices.append(&cancel);
  root.append(&choices);
  EditPage {
    root,
    heading,
    caption,
    entry,
    description_caption,
    description_area,
    description,
    error,
    choices,
    save,
  }
}

pub struct ConfirmPage {
  pub root: gtk::Box,
  pub heading: gtk::Label,
  pub message: gtk::Label,
  pub choices: gtk::ListBox,
  /// The first row; the row of the operation being confirmed follows it.
  pub cancel: gtk::ListBoxRow,
}

pub fn confirm_page(texts: &Texts) -> ConfirmPage {
  let root = gtk::Box::new(gtk::Orientation::Vertical, 10);
  let heading = widgets::label("", "row-title");
  heading.set_accessible_role(gtk::AccessibleRole::Alert);
  root.append(&heading);
  let message = gtk::Label::builder().xalign(0.0).wrap(true).build();
  root.append(&message);
  let choices = gtk::ListBox::builder()
    .selection_mode(gtk::SelectionMode::Single)
    .build();
  let cancel = picker::row(
    "go-previous-symbolic",
    &texts.tr("confirm.cancel"),
    "",
    "Esc",
  );
  choices.append(&cancel);
  root.append(&choices);
  let space = gtk::Box::new(gtk::Orientation::Vertical, 0);
  space.set_vexpand(true);
  root.append(&space);
  ConfirmPage {
    root,
    heading,
    message,
    choices,
    cancel,
  }
}

pub struct ListPage {
  pub root: gtk::Box,
  pub list: gtk::ListBox,
  pub info: gtk::Label,
}

/// A page with a list of actions and an explanation under it.
pub fn list_page(heading: &str) -> ListPage {
  let root = gtk::Box::new(gtk::Orientation::Vertical, 8);
  root.append(&widgets::label(heading, "row-title"));
  let list = gtk::ListBox::builder()
    .selection_mode(gtk::SelectionMode::Single)
    .build();
  list.update_property(&[gtk::accessible::Property::Label(heading)]);
  root.append(&picker::scroll(&list));
  let info = gtk::Label::builder()
    .xalign(0.0)
    .wrap(true)
    .selectable(true)
    .css_classes(["detail"])
    .build();
  root.append(&info);
  ListPage { root, list, info }
}
