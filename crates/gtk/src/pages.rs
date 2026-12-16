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

/// The tabs of the description: its text field and its formatted preview.
const WRITE_TAB: &str = "write";
const PREVIEW_TAB: &str = "preview";

pub struct EditPage {
  pub root: gtk::Box,
  pub heading: gtk::Label,
  pub caption: gtk::Label,
  pub entry: gtk::Entry,
  /// The description caption, its tabs and their content.
  pub description_area: gtk::Box,
  pub description: gtk::TextView,
  description_tabs: gtk::Stack,
  description_switcher: gtk::StackSwitcher,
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

  /// Shows the text field of the description, as the editor opens.
  pub fn show_write_tab(&self) {
    self.description_tabs.set_visible_child_name(WRITE_TAB);
  }

  /// Switches between the text field and the preview. Focus follows: the
  /// text field gets it back, or the preview tab, so it is not lost on a
  /// hidden widget.
  pub fn toggle_description_tab(&self) {
    if self.description_tabs.visible_child_name().as_deref() == Some(WRITE_TAB) {
      self.description_tabs.set_visible_child_name(PREVIEW_TAB);
      if let Some(tab) = self.active_tab_button() {
        tab.grab_focus();
      }
    } else {
      self.show_write_tab();
      self.description.grab_focus();
    }
  }

  /// The button of the visible tab in the switcher.
  fn active_tab_button(&self) -> Option<gtk::ToggleButton> {
    let mut child = self.description_switcher.first_child();
    while let Some(widget) = child {
      if let Some(button) = widget.downcast_ref::<gtk::ToggleButton>()
        && button.is_active()
      {
        return Some(button.clone());
      }
      child = widget.next_sibling();
    }
    None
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
  let buffer = description.buffer();
  buffer.connect_changed(move |buffer| {
    let text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), false);
    markdown::show(&preview, &text, None);
  });

  // The text field and the preview take turns in the full width, as tabs.
  let description_tabs = gtk::Stack::builder()
    .transition_type(gtk::StackTransitionType::Crossfade)
    .hexpand(true)
    .vexpand(true)
    .build();
  description_tabs.add_titled(&field, Some(WRITE_TAB), &texts.tr("editor.write"));
  description_tabs.add_titled(&preview_box, Some(PREVIEW_TAB), &texts.tr("editor.preview"));
  let description_switcher = gtk::StackSwitcher::builder()
    .stack(&description_tabs)
    .halign(gtk::Align::End)
    .hexpand(true)
    .build();
  description_caption.set_hexpand(true);
  let description_header = gtk::Box::new(gtk::Orientation::Horizontal, 8);
  description_header.append(&description_caption);
  description_header.append(&description_switcher);
  let description_area = gtk::Box::builder()
    .orientation(gtk::Orientation::Vertical)
    .spacing(6)
    .hexpand(true)
    .vexpand(true)
    .build();
  description_area.append(&description_header);
  description_area.append(&description_tabs);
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
    description_area,
    description,
    description_tabs,
    description_switcher,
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
