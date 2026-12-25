//! The task editor page: the title field, then the description with two
//! tabs, Write (the text) and Preview (the formatted Markdown), as in the
//! window's editor. Reads the state only, except where it drew the fields
//! ([`FormLayout`]) and how far the description is scrolled, which the keys
//! and the mouse need.
//!
//! The mouse selects inside the fields (`mouse.rs`). The page spans the
//! whole width and its fields have rules above and below but no side
//! borders, so the terminal's own selection (Shift and the mouse), which
//! takes whole screen rows, copies the text alone too: no frame and no
//! margin share a row with it.

use crate::app::{App, DescriptionTab, FormLayout, TaskField, TaskForm, TaskTarget};
use crate::field::{self, Field};
use crate::markdown::{self, Palette};
use argvus_theme::Theme;
use argvus_tui::picker;
use ratatui::Frame;
use ratatui::buffer::{Buffer, Cell, CellDiffOption};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Wrap};
use std::ops::Range;

pub fn draw(frame: &mut Frame, area: Rect, app: &App, form: &TaskForm, theme: &Theme) {
  let texts = &app.texts;
  let heading = texts.tr(match form.target {
    TaskTarget::New(_) => "task.new_title",
    TaskTarget::Edit(_) => "task.edit_title",
  });
  let block = Block::new()
    .borders(Borders::TOP)
    .border_style(Style::new().fg(theme.border_active))
    .title(Span::styled(format!(" {heading} "), Style::new().bold()));
  let inner = block.inner(area);
  frame.render_widget(block, area);
  let [
    title_label,
    title_area,
    _,
    description_header,
    description_area,
    hint_area,
  ] = Layout::vertical([
    Constraint::Length(1),
    Constraint::Length(3),
    Constraint::Length(1),
    Constraint::Length(1),
    Constraint::Fill(1),
    Constraint::Length(1),
  ])
  .areas(inner);

  let title_focused = form.field == TaskField::Title;
  let description_focused = form.field == TaskField::Description;
  frame.render_widget(
    Paragraph::new(texts.tr("task.title")).style(label_style(theme, title_focused)),
    title_label,
  );
  let (title_inner, title_start) = draw_title(frame, title_area, theme, form, title_focused);

  let tabs = picker::tabs(
    theme,
    [texts.tr("editor.write"), texts.tr("editor.preview")],
    match form.tab {
      DescriptionTab::Write => 0,
      DescriptionTab::Preview => 1,
    },
  );
  let tabs_width = u16::try_from(tabs.width()).unwrap_or(u16::MAX);
  let [description_label, tabs_area] =
    Layout::horizontal([Constraint::Fill(1), Constraint::Length(tabs_width)])
      .areas(description_header);
  frame.render_widget(
    Paragraph::new(texts.tr("task.description")).style(label_style(theme, description_focused)),
    description_label,
  );
  frame.render_widget(Paragraph::new(tabs), tabs_area);

  let (description_inner, description_end) = match form.tab {
    DescriptionTab::Write => {
      draw_description(frame, description_area, theme, form, description_focused)
    }
    DescriptionTab::Preview => draw_preview(
      frame,
      description_area,
      app,
      theme,
      form,
      description_focused,
    ),
  };
  form.layout.set(FormLayout {
    title: title_inner,
    title_start,
    description: description_inner,
    description_end,
  });
  frame.render_widget(
    Paragraph::new(texts.tr("editor.markdown_hint")).style(Style::new().fg(theme.muted)),
    hint_area,
  );

  let mut tails = form.tails.borrow_mut();
  tails.clear();
  // A popup over the page would be erased with the rows under it.
  if app.overlay.is_none() {
    for area in [title_inner, description_inner] {
      leave_tails(frame, area, theme, &mut tails);
    }
  }
}

/// Finds where the text of each row of `area` ends and leaves the cells
/// after it out of the frame, for the terminal to erase (`lib.rs` sends
/// the erase before the frame). Spaces drawn there would be copied by the
/// terminal's own selection; erased cells are not. Only for rows that
/// reach the right edge of the screen, since the erase runs to it.
fn leave_tails(frame: &mut Frame, area: Rect, theme: &Theme, tails: &mut Vec<(u16, u16)>) {
  if area.is_empty() || area.right() != frame.area().right() {
    return;
  }
  let buffer = frame.buffer_mut();
  for y in area.top()..area.bottom() {
    let tail = text_end(buffer, area, y, |cell| cell.bg == theme.selected_background);
    for x in tail..area.right() {
      buffer[(x, y)].set_diff_option(CellDiffOption::Skip);
    }
    tails.push((tail, y));
  }
}

/// The column after the text of row `y` of `area`. Spaces at its end are not
/// text, unless `counts` says so.
pub(crate) fn text_end(buffer: &Buffer, area: Rect, y: u16, counts: impl Fn(&Cell) -> bool) -> u16 {
  let last = (area.left()..area.right()).rev().find(|&x| {
    let cell = &buffer[(x, y)];
    cell.symbol() != " " || counts(cell)
  });
  // After a wide character, past both of its cells.
  last.map_or(area.left(), |x| {
    let width = argvus_tui::text::display_width(buffer[(x, y)].symbol()).max(1);
    x.saturating_add(u16::try_from(width).unwrap_or(1))
      .min(area.right())
  })
}

fn label_style(theme: &Theme, focused: bool) -> Style {
  if focused {
    Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)
  } else {
    Style::new().fg(theme.muted)
  }
}

/// The rules above and below a field; their color shows which field has
/// the keyboard. No side borders: see the module notes.
fn field_block(theme: &Theme, focused: bool) -> Block<'static> {
  Block::new()
    .borders(Borders::TOP | Borders::BOTTOM)
    .border_type(BorderType::Plain)
    .border_style(Style::new().fg(if focused {
      theme.border_active
    } else {
      theme.border
    }))
}

fn selected_style(theme: &Theme) -> Style {
  Style::new()
    .fg(theme.selected_foreground)
    .bg(theme.selected_background)
}

/// One line, scrolled sideways so the cursor stays in view. Returns the
/// inside of its frame and the first character shown.
fn draw_title(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  form: &TaskForm,
  focused: bool,
) -> (Rect, usize) {
  let block = field_block(theme, focused);
  let inner = block.inner(area);
  frame.render_widget(block, area);
  let field = &form.title;
  let text = field.chars();
  let cursor = field.cursor();
  let width = usize::from(inner.width.max(1));
  // Keys show as much of the text before the cursor as fits; the mouse
  // leaves the text where it is while the cursor is in view.
  let shown_from = if form.follow_cursor {
    0
  } else {
    form.layout.get().title_start
  };
  let start = field::scrolled_start(text, shown_from, cursor, width);
  let selection = field.selection();
  frame.render_widget(
    Paragraph::new(row_line(text, start..text.len(), selection.as_ref(), theme)),
    inner,
  );
  if focused {
    let column = u16::try_from(field::cells(&text[start..cursor])).unwrap_or(u16::MAX);
    frame.set_cursor_position((inner.x.saturating_add(column), inner.y));
  }
  (inner, start)
}

/// The description text, broken at the field's width, from the row it is
/// scrolled to; after a key, scrolled no more than the cursor's row needs to
/// be in view. Returns the inside of its frame and the furthest first row.
fn draw_description(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  form: &TaskForm,
  focused: bool,
) -> (Rect, usize) {
  let field: &Field = &form.description;
  let block = field_block(theme, focused);
  let inner = block.inner(area);
  frame.render_widget(block, area);
  let width = usize::from(inner.width.max(1));
  let text = field.chars();
  let rows = field.rows(width);
  let (row, column) = field.cursor_position(width);
  let height = usize::from(inner.height.max(1));
  // After a full last row the cursor has a row of its own.
  let end = rows.len().max(row + 1).saturating_sub(height);
  let mut top = form.scroll.get().min(end);
  if form.follow_cursor {
    top = top.clamp(row.saturating_sub(height - 1), row);
  }
  form.scroll.set(top);
  let selection = field.selection();
  let lines: Vec<Line> = rows
    .iter()
    .skip(top)
    .take(height)
    .map(|range| row_line(text, range.clone(), selection.as_ref(), theme))
    .collect();
  frame.render_widget(Paragraph::new(lines), inner);
  // The wheel can leave the cursor's row out of view.
  if focused && (top..top + height).contains(&row) {
    let x = u16::try_from(column).unwrap_or(u16::MAX);
    let y = u16::try_from(row - top).unwrap_or(u16::MAX);
    frame.set_cursor_position((inner.x.saturating_add(x), inner.y.saturating_add(y)));
  }
  (inner, end)
}

/// The characters of `range`, the selected ones highlighted.
pub(crate) fn row_line(
  text: &[char],
  range: Range<usize>,
  selection: Option<&Range<usize>>,
  theme: &Theme,
) -> Line<'static> {
  let normal = Style::new().fg(theme.foreground);
  let selected = selected_style(theme);
  let mut spans = Vec::new();
  let mut run = String::new();
  let mut run_selected = false;
  for index in range {
    let is_selected = selection.is_some_and(|selection| selection.contains(&index));
    if is_selected != run_selected && !run.is_empty() {
      let style = if run_selected { selected } else { normal };
      spans.push(Span::styled(std::mem::take(&mut run), style));
    }
    run_selected = is_selected;
    run.push_str(&field::shown(text[index]));
  }
  if !run.is_empty() {
    spans.push(Span::styled(
      run,
      if run_selected { selected } else { normal },
    ));
  }
  Line::from(spans)
}

/// The description formatted, from the row it is scrolled to, with what the
/// mouse selected. Returns the inside of its frame and the furthest first
/// row.
fn draw_preview(
  frame: &mut Frame,
  area: Rect,
  app: &App,
  theme: &Theme,
  form: &TaskForm,
  focused: bool,
) -> (Rect, usize) {
  let block = field_block(theme, focused);
  let inner = block.inner(area);
  frame.render_widget(block, area);
  if form.description.is_blank() {
    let placeholder = Paragraph::new(app.texts.tr("task.no_description"))
      .style(Style::new().fg(theme.muted).add_modifier(Modifier::ITALIC))
      .wrap(Wrap { trim: false });
    frame.render_widget(placeholder, inner);
    form.scroll.set(0);
    return (inner, 0);
  }
  let palette = Palette {
    accent: theme.accent,
    muted: theme.muted,
  };
  let mut preview = form
    .formatted_preview
    .take()
    .filter(|preview| preview.width == inner.width && preview.palette == palette)
    .unwrap_or_else(|| FormattedPreview::new(&form.description.text(), inner.width, palette));
  let height = usize::from(inner.height.max(1));
  // `Paragraph` counts the rows it skips in a `u16`: stop where the last
  // row in view still has one, so every row shown can be copied.
  let end = preview
    .rows
    .min(usize::from(u16::MAX))
    .saturating_sub(height);
  let top = form.scroll.get().min(end);
  form.scroll.set(top);
  let skipped = u16::try_from(top).unwrap_or(u16::MAX);
  preview.paragraph = preview
    .paragraph
    .style(Style::new().fg(theme.foreground))
    .scroll((skipped, 0));
  frame.render_widget(&preview.paragraph, inner);
  form.formatted_preview.replace(Some(preview));
  if let Some(selection) = &form.preview_selection {
    selection.highlight(frame.buffer_mut(), inner, top, selected_style(theme));
  }
  (inner, end)
}

/// The formatted description, kept from one frame to the next: a drag draws
/// many while the text cannot change. The form drops it with the tab.
#[derive(Debug)]
pub(crate) struct FormattedPreview {
  paragraph: Paragraph<'static>,
  /// Rows it takes at `width`.
  rows: usize,
  width: u16,
  palette: Palette,
}

impl FormattedPreview {
  fn new(text: &str, width: u16, palette: Palette) -> Self {
    let paragraph = preview_paragraph(text, palette);
    Self {
      rows: paragraph.line_count(width),
      paragraph,
      width,
      palette,
    }
  }
}

/// The formatted description, wrapped at the width it is drawn in. The mouse
/// selection copies from the same rows the page shows.
pub(crate) fn preview_paragraph(text: &str, palette: Palette) -> Paragraph<'static> {
  Paragraph::new(markdown::lines(text, palette)).wrap(Wrap { trim: false })
}
