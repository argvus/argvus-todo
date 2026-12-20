//! Small widget builders shared by the window and the quick-add overlay.

use gtk::prelude::*;

/// CSS for what the shared picker frame does not style. Colors come from the
/// theme (`currentColor`, the picker's accent on selected rows); the error red
/// matches the picker's own.
///
/// The project list and the board drop the picker's line under every row:
/// only sections and the utility rows get a faint separator, and the selected
/// row keeps the picker's accent frame.
const EXTRA_CSS: &str = "
  .argvus-picker .todo-error { color: #e06666; }
  .argvus-picker .todo-danger .row-title { color: #e06666; }
  .argvus-picker .todo-muted { opacity: .65; }

  .argvus-picker .todo-sidebar { padding-right: 12px; }
  .argvus-picker paned.todo-main > separator { background: alpha(currentColor, .12); background-image: none; min-width: 1px; }
  .argvus-picker .todo-board { padding-left: 12px; }
  .argvus-picker .todo-sidebar list row:not(:selected),
  .argvus-picker .todo-board list row:not(:selected) { border-bottom-color: transparent; }
  .argvus-picker .todo-sidebar list row, .argvus-picker .todo-board list row { padding: 6px 10px; }
  .argvus-picker .todo-caption { font-size: 12px; letter-spacing: 1px; opacity: .55; margin: 2px 10px 8px; }

  .argvus-picker .todo-sidebar row .row-title { font-weight: normal; }
  .argvus-picker .todo-sidebar row:selected .row-title { font-weight: bold; }
  .argvus-picker .todo-sidebar row.todo-utility { margin-top: 4px; }
  .argvus-picker .todo-count { min-width: 24px; }
  .argvus-picker .todo-sidebar row.todo-separated { margin-top: 10px; }
  .argvus-picker .todo-sidebar row.todo-separated:not(:selected) { border-top-color: alpha(currentColor, .12); }
  .argvus-picker .todo-count { opacity: .55; }
  .argvus-picker row:selected .todo-count { opacity: .9; }

  .argvus-picker .todo-project-header { padding: 2px 10px 14px; border-bottom: 1px solid alpha(currentColor, .12); margin-bottom: 6px; }
  .argvus-picker .todo-project-header .row-icon { -gtk-icon-size: 32px; }
  .argvus-picker .todo-counts { opacity: .6; }

  .argvus-picker .todo-board list row.todo-section { margin-top: 10px; padding-top: 10px; }
  .argvus-picker .todo-board list row.todo-section:first-child { margin-top: 0; }
  .argvus-picker .todo-board list row.todo-section:not(:selected):not(:first-child) { border-top-color: alpha(currentColor, .12); }
  .argvus-picker row.todo-section .row-title { font-weight: bold; }
  .argvus-picker .todo-section-counts { opacity: .5; }
  .argvus-picker row.todo-task .row-title { font-weight: normal; }
  .argvus-picker row.todo-task .detail { opacity: .6; font-size: 13px; }
  .argvus-picker row.todo-done .row-title { text-decoration: line-through; opacity: .5; }
  .argvus-picker .todo-board check { background: transparent; background-image: none; box-shadow: none; border: 1px solid alpha(currentColor, .45); border-radius: 2px; min-width: 14px; min-height: 14px; color: inherit; }
  .argvus-picker .todo-board check:hover { border-color: alpha(currentColor, .8); }
  .argvus-picker .todo-board check:checked { border-color: currentColor; }
  .argvus-picker row.todo-toggle .row-title { font-weight: normal; font-size: 13px; opacity: .6; }
  .argvus-picker row.todo-toggle .row-icon { opacity: .6; -gtk-icon-size: 12px; }
  .argvus-picker row.todo-info { opacity: .45; font-style: italic; font-size: 13px; }
  .argvus-picker .todo-board list row.todo-add { margin-top: 10px; }
  .argvus-picker .todo-board list row.todo-add:not(:selected) { border-top-color: alpha(currentColor, .12); }
  .argvus-picker row.todo-add .row-title { font-weight: normal; opacity: .75; }
  .argvus-picker button.todo-action, .argvus-picker menubutton.todo-action > button { padding: 2px; min-width: 26px; min-height: 26px; color: inherit; background: none; box-shadow: none; }
  .argvus-picker button.todo-action:hover, .argvus-picker menubutton.todo-action > button:hover { background: alpha(currentColor, .1); }
  .argvus-picker button.todo-action:focus-visible, .argvus-picker menubutton.todo-action > button:focus-visible { background: alpha(currentColor, .16); outline: 1px solid currentColor; outline-offset: -1px; }
  .argvus-picker .accent-editor textview { border: 1px solid alpha(currentColor, .35); border-radius: 6px; padding: 6px; background: transparent; }
  .argvus-picker .accent-editor textview text { background: transparent; color: inherit; }
  .argvus-picker popover button { padding: 4px 12px; }

  .argvus-picker row.todo-task .todo-markdown { opacity: .7; font-size: 13px; }
  .argvus-picker row.todo-done .todo-markdown { opacity: .45; }
  .argvus-picker .todo-preview { border: 1px solid alpha(currentColor, .2); border-radius: 6px; padding: 8px 10px; }
  .argvus-picker .todo-markdown-hint { opacity: .55; font-size: 12px; }
  .argvus-picker .accent-editor stackswitcher button { padding: 2px 12px; min-height: 24px; opacity: .7; }
  .argvus-picker .accent-editor stackswitcher button:checked { opacity: 1; background: alpha(currentColor, .16); border-color: alpha(currentColor, .6); font-weight: bold; }
  .argvus-picker button.todo-collapse-all { padding: 2px 10px; }
  .argvus-picker .todo-markdown link, .argvus-picker .todo-preview-text link { color: inherit; }
  .argvus-picker row.todo-task check { margin-top: 2px; }

  .argvus-picker .todo-chevron { margin: 0 5px; }
  .argvus-picker .todo-chevron.collapsed { transform: rotate(-90deg); }
  .argvus-picker .todo-chevron.collapsed:dir(rtl) { transform: rotate(90deg); }
  .argvus-picker .todo-chevron.turning { animation: todo-chevron-open 160ms ease-out; }
  .argvus-picker .todo-chevron.turning.collapsed { animation-name: todo-chevron-close; }
  .argvus-picker .todo-chevron.turning:dir(rtl) { animation-name: todo-chevron-open-rtl; }
  .argvus-picker .todo-chevron.turning.collapsed:dir(rtl) { animation-name: todo-chevron-close-rtl; }
  @keyframes todo-chevron-close { from { transform: rotate(0deg); } to { transform: rotate(-90deg); } }
  @keyframes todo-chevron-open { from { transform: rotate(-90deg); } to { transform: rotate(0deg); } }
  @keyframes todo-chevron-close-rtl { from { transform: rotate(0deg); } to { transform: rotate(90deg); } }
  @keyframes todo-chevron-open-rtl { from { transform: rotate(90deg); } to { transform: rotate(0deg); } }
";

pub fn install_css(window: &gtk::Window) {
  let provider = gtk::CssProvider::new();
  provider.load_from_string(EXTRA_CSS);
  gtk::style_context_add_provider_for_display(
    &WidgetExt::display(window),
    &provider,
    gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
  );
}

/// Lets dead keys and the compose key build accented letters in a text field
/// (´ + a → á) when no input method runs.
///
/// Since GTK 4.20 the Wayland input context leaves dead keys to an input
/// method (ibus, fcitx); without one they are dropped and only the plain
/// letter is typed. The simple context composes them inside the application,
/// as the ARGVUS theme selector already does for its search field. An input
/// method is then not used in this field.
pub fn compose_dead_keys(widget: &impl IsA<gtk::Widget>) {
  const SIMPLE: Option<&str> = Some("gtk-im-context-simple");
  let widget = widget.upcast_ref::<gtk::Widget>();
  if let Some(view) = widget.downcast_ref::<gtk::TextView>() {
    view.set_im_module(SIMPLE);
  } else if let Some(text) = widget
    .downcast_ref::<gtk::Editable>()
    .and_then(|editable| editable.delegate())
    .and_downcast::<gtk::Text>()
  {
    text.set_im_module(SIMPLE);
  }
}

/// A left-aligned label with one of the picker's text classes.
pub fn label(text: &str, class: &str) -> gtk::Label {
  let label = gtk::Label::builder()
    .label(text)
    .xalign(0.0)
    .ellipsize(gtk::pango::EllipsizeMode::End)
    .build();
  if !class.is_empty() {
    label.add_css_class(class);
  }
  label
}

/// A wrapping notice that screen readers announce.
pub fn notice() -> gtk::Label {
  gtk::Label::builder()
    .xalign(0.0)
    .wrap(true)
    .selectable(true)
    .visible(false)
    .accessible_role(gtk::AccessibleRole::Alert)
    .build()
}

/// Shows `text` in `label`, red when it is an error; `None` hides it.
pub fn show_notice(label: &gtk::Label, text: Option<(&str, bool)>) {
  match text {
    Some((text, is_error)) => {
      label.set_text(text);
      if is_error {
        label.add_css_class("todo-error");
      } else {
        label.remove_css_class("todo-error");
      }
      label.set_visible(true);
    }
    None => label.set_visible(false),
  }
}

/// Shows `controls` only while `row` is selected or under the pointer, so the
/// rows stay quiet. They are not focusable: the same actions have keys.
pub fn contextual(row: &gtk::ListBoxRow, controls: Vec<gtk::Widget>) {
  let update = move |row: &gtk::ListBoxRow| {
    let shown = row
      .state_flags()
      .intersects(gtk::StateFlags::SELECTED | gtk::StateFlags::PRELIGHT);
    for control in &controls {
      control.set_opacity(if shown { 1.0 } else { 0.0 });
      control.set_can_target(shown);
    }
  };
  update(row);
  row.connect_state_flags_changed(move |row, _| update(row));
}

/// A flat icon button for a row action, such as "+" on a section.
pub fn action_button(icon: &str, tooltip: &str, run: impl Fn() + 'static) -> gtk::Button {
  let button = gtk::Button::builder()
    .icon_name(icon)
    .has_frame(false)
    .focusable(false)
    .valign(gtk::Align::Center)
    .tooltip_text(tooltip)
    .build();
  button.add_css_class("todo-action");
  button.update_property(&[gtk::accessible::Property::Label(tooltip)]);
  button.connect_clicked(move |_| run());
  button
}

/// The label of a menu entry and what it runs.
pub type MenuItem = (String, Box<dyn Fn()>);

/// A "⋯" button with one flat button per action, for mouse users; the same
/// actions have keys.
pub fn actions_menu(tooltip: &str, actions: Vec<MenuItem>) -> gtk::MenuButton {
  let items = gtk::Box::new(gtk::Orientation::Vertical, 2);
  let popover = gtk::Popover::builder().child(&items).build();
  for (text, run) in actions {
    let button = gtk::Button::builder().label(&text).has_frame(false).build();
    if let Some(label) = button.child().and_downcast::<gtk::Label>() {
      label.set_xalign(0.0);
    }
    let menu = popover.downgrade();
    button.connect_clicked(move |_| {
      if let Some(menu) = menu.upgrade() {
        menu.popdown();
      }
      run();
    });
    items.append(&button);
  }
  let button = gtk::MenuButton::builder()
    .icon_name("view-more-symbolic")
    .has_frame(false)
    .focusable(false)
    .valign(gtk::Align::Center)
    .tooltip_text(tooltip)
    .popover(&popover)
    .build();
  button.add_css_class("todo-action");
  button.update_property(&[gtk::accessible::Property::Label(tooltip)]);
  button
}

/// Replaces the footer hints in `holder`.
pub fn set_footer(holder: &gtk::Box, hints: &[(&str, String)]) {
  while let Some(child) = holder.first_child() {
    holder.remove(&child);
  }
  let hints: Vec<(&str, &str)> = hints
    .iter()
    .map(|(key, label)| (*key, label.as_str()))
    .collect();
  argvus_theme_selector::picker::footer(holder, &hints);
}
