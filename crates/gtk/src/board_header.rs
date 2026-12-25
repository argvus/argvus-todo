//! What stays above the sections while they scroll: the name of the open
//! project, its counts, its progress and the titles of the columns.

use crate::widgets;
use argvus_todo_core::texts::Texts;
use argvus_todo_core::{Counts, ProjectView, board, prompts};
use gtk::prelude::*;

pub struct BoardHeader {
  pub root: gtk::Box,
  /// "Collapse all" or "Expand all".
  pub collapse_all: gtk::Button,
  pub new_section: gtk::Button,
  /// Filters the sections and tasks of the open project.
  pub search: gtk::SearchEntry,
  pub columns: Columns,
  title: gtk::Label,
  /// Says what to do while no project is open, in place of the counts.
  hint: gtk::Label,
  counts: gtk::Box,
  pending: gtk::Label,
  completed: gtk::Label,
  total: gtk::Label,
  progress: gtk::Box,
  percent: gtk::Label,
  bar: gtk::ProgressBar,
  fraction: gtk::Label,
  column_titles: gtk::Box,
}

/// Keeps the columns of every section row as wide as their titles, in any
/// language.
pub struct Columns {
  pending: gtk::SizeGroup,
  completed: gtk::SizeGroup,
  actions: gtk::SizeGroup,
}

impl Columns {
  fn new() -> Self {
    let group = || gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
    Self {
      pending: group(),
      completed: group(),
      actions: group(),
    }
  }

  /// Appends the last three columns to `row`, after its name.
  fn append(
    &self,
    row: &gtk::Box,
    pending: &gtk::Label,
    completed: &gtk::Label,
    actions: &gtk::Box,
  ) {
    self.pending.add_widget(pending);
    self.completed.add_widget(completed);
    self.actions.add_widget(actions);
    row.append(pending);
    row.append(completed);
    row.append(actions);
  }

  /// Appends the counts and the action buttons of a section to its row.
  /// `description` says what the numbers count.
  pub fn append_section(
    &self,
    row: &gtk::Box,
    counts: Counts,
    description: &str,
    actions: &gtk::Box,
  ) {
    let pending = column(&counts.pending.to_string());
    set_count_color(&pending, counts.pending, "todo-pending");
    let completed = column(&counts.completed.to_string());
    set_count_color(&completed, counts.completed, "todo-completed");
    for count in [&pending, &completed] {
      count.set_tooltip_text(Some(description));
    }
    self.append(row, &pending, &completed, actions);
  }
}

/// A cell of a count column. It does not shrink (no ellipsis), so the titles
/// and the rows keep the same width.
fn column(text: &str) -> gtk::Label {
  gtk::Label::builder()
    .label(text)
    .css_classes(["todo-column"])
    .build()
}

/// Colors a count with `class`, or fades it when it is zero.
pub fn set_count_color(label: &gtk::Label, count: usize, class: &str) {
  if count == 0 {
    label.remove_css_class(class);
    label.add_css_class("todo-zero");
  } else {
    label.remove_css_class("todo-zero");
    label.add_css_class(class);
  }
}

impl BoardHeader {
  pub fn new(texts: &Texts) -> Self {
    let title = widgets::label("", "heading");
    let hint = widgets::label("", "todo-muted");
    let pending = widgets::label("", "");
    let completed = widgets::label("", "");
    let total = widgets::label("", "");
    let counts = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    counts.append(&pending);
    counts.append(&widgets::label("·", "todo-muted"));
    counts.append(&completed);
    counts.append(&widgets::label("·", "todo-muted"));
    counts.append(&total);
    title.set_hexpand(true);

    let collapse_all = header_button();
    let new_section = header_button();
    let label = texts.tr("section.new_title");
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    content.append(&gtk::Image::from_icon_name("list-add-symbolic"));
    content.append(&gtk::Label::new(Some(&label)));
    new_section.set_child(Some(&content));
    new_section.set_tooltip_text(Some(&format!("{label} (s)")));
    new_section.update_property(&[gtk::accessible::Property::Label(&label)]);

    let icon = gtk::Image::from_icon_name("folder-symbolic");
    icon.add_css_class("row-icon");
    icon.set_valign(gtk::Align::Center);
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 14);
    buttons.append(&collapse_all);
    buttons.append(&new_section);
    // The counts take the whole line under the buttons, so they stay readable
    // in a window tiled to half of the screen.
    let project = gtk::Grid::builder()
      .column_spacing(14)
      .css_classes(["todo-project-header"])
      .build();
    project.attach(&icon, 0, 0, 1, 2);
    project.attach(&title, 1, 0, 1, 1);
    project.attach(&buttons, 2, 0, 1, 1);
    project.attach(&hint, 1, 1, 2, 1);
    project.attach(&counts, 1, 1, 2, 1);

    let percent = gtk::Label::new(None);
    // The picker gives this class the accent color, which the bar draws with.
    let bar = gtk::ProgressBar::builder()
      .hexpand(true)
      .valign(gtk::Align::Center)
      .css_classes(["row-icon", "todo-progress"])
      .build();
    let fraction = gtk::Label::new(None);
    let progress = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    progress.add_css_class("todo-progress-line");
    progress.append(&percent);
    progress.append(&bar);
    progress.append(&fraction);

    let search = gtk::SearchEntry::builder()
      .placeholder_text(texts.tr("search.placeholder"))
      .css_classes(["argvus-search", "todo-search"])
      .build();
    widgets::compose_dead_keys(&search);
    let search_label = texts.tr("search.placeholder");
    search.set_tooltip_text(Some(&format!("{search_label} (/)")));
    search.update_property(&[gtk::accessible::Property::Label(&search_label)]);

    let columns = Columns::new();
    let column_titles = gtk::Box::new(gtk::Orientation::Horizontal, widgets::ROW_SPACING);
    column_titles.add_css_class("todo-column-titles");
    column_titles.set_margin_end(widgets::SCROLLBAR_ROOM);
    let name = widgets::label(&texts.tr("section.column"), "");
    name.set_hexpand(true);
    column_titles.append(&name);
    columns.append(
      &column_titles,
      &column(&texts.tr("counts.pending_label")),
      &column(&texts.tr("counts.completed_label")),
      &gtk::Box::new(gtk::Orientation::Horizontal, 0),
    );

    let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
    root.append(&project);
    root.append(&progress);
    root.append(&search);
    root.append(&column_titles);
    Self {
      root,
      collapse_all,
      new_section,
      search,
      columns,
      title,
      hint,
      counts,
      pending,
      completed,
      total,
      progress,
      percent,
      bar,
      fraction,
      column_titles,
    }
  }

  /// Shows the open project.
  pub fn show_project(&self, texts: &Texts, view: &ProjectView) {
    let counts = view.counts();
    let count = |label: &str, value: usize| format!("{} {value}", texts.tr(label));
    self.set_project_open(true);
    self.title.set_text(&view.project.name);
    self
      .pending
      .set_text(&count("counts.pending_label", counts.pending));
    set_count_color(&self.pending, counts.pending, "todo-pending");
    self
      .completed
      .set_text(&count("counts.completed_label", counts.completed));
    set_count_color(&self.completed, counts.completed, "todo-completed");
    self
      .total
      .set_text(&count("counts.total_label", counts.total()));
    // The labels are cut in a narrow window; the tooltip has all of them.
    self
      .counts
      .set_tooltip_text(Some(&prompts::counts(texts, counts)));

    let percent = counts.percent_complete();
    let progress = texts.tr_args("counts.progress", [("percent", percent.to_string())]);
    self.percent.set_text(&progress);
    self.bar.set_fraction(percent as f64 / 100.0);
    self
      .bar
      .update_property(&[gtk::accessible::Property::Label(&progress)]);
    self
      .fraction
      .set_text(&format!("({}/{})", counts.completed, counts.total()));

    let label = texts.tr(if board::collapse_all_target(view) {
      "section.collapse_all"
    } else {
      "section.expand_all"
    });
    self.collapse_all.set_label(&label);
    self
      .collapse_all
      .set_tooltip_text(Some(&format!("{label} (Shift+C)")));
    let has_sections = !view.sections.is_empty();
    self.collapse_all.set_visible(has_sections);
    self.search.set_visible(has_sections);
    self.column_titles.set_visible(has_sections);
  }

  /// Shows or hides the titles of the columns: a search without results has
  /// no rows under them.
  pub fn show_columns(&self, visible: bool) {
    self.column_titles.set_visible(visible);
  }

  /// Shows `hint` under `title` while no project is open.
  pub fn show_hint(&self, title: &str, hint: &str) {
    self.set_project_open(false);
    self.title.set_text(title);
    self.hint.set_text(hint);
    self.collapse_all.set_visible(false);
    self.search.set_visible(false);
    self.column_titles.set_visible(false);
  }

  fn set_project_open(&self, open: bool) {
    self.hint.set_visible(!open);
    self.counts.set_visible(open);
    self.progress.set_visible(open);
    self.new_section.set_visible(open);
  }
}

/// A framed button for the pointer; the same actions have keys.
fn header_button() -> gtk::Button {
  gtk::Button::builder()
    .has_frame(false)
    .focusable(false)
    .valign(gtk::Align::Center)
    .css_classes(["todo-action", "todo-header-button"])
    .build()
}
