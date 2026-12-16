//! The task editor page: the title field, then the description with two
//! tabs, Write (the text) and Preview (the formatted Markdown), as in the
//! window's editor. Reads the state only, except where it drew the
//! description ([`FormLayout`]), which Up and Down need.
//!
//! The page spans the whole width and its fields have rules above and below
//! but no side borders, so the terminal's own selection with the mouse,
//! which takes whole screen rows, copies the text alone: no frame and no
//! margin share a row with it.

use crate::app::{App, DescriptionTab, FormLayout, TaskField, TaskForm, TaskTarget};
use crate::field::{self, Field};
use crate::markdown::{self, Palette};
use argvus_theme::Theme;
use argvus_tui::picker;
use argvus_tui::text::next_grapheme_boundary;
use ratatui::Frame;
use ratatui::buffer::CellDiffOption;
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
  let title_inner = draw_title(frame, title_area, theme, &form.title, title_focused);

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

  let layout = match form.tab {
    DescriptionTab::Write => draw_description(
      frame,
      description_area,
      theme,
      &form.description,
      description_focused,
    ),
    DescriptionTab::Preview => FormLayout {
      description: draw_preview(
        frame,
        description_area,
        app,
        theme,
        form,
        description_focused,
      ),
      description_top: usize::from(form.preview_scroll),
    },
  };
  form.layout.set(layout);
  frame.render_widget(
    Paragraph::new(texts.tr("editor.markdown_hint")).style(Style::new().fg(theme.muted)),
    hint_area,
  );

  let mut tails = form.tails.borrow_mut();
  tails.clear();
  // A popup over the page would be erased with the rows under it.
  if app.overlay.is_none() {
    for area in [title_inner, layout.description] {
      leave_tails(frame, area, theme, &mut tails);
    }
  }
}

/// Finds where the text of each row of `area` ends and leaves the cells
/// after it out of the frame, for the terminal to erase (`lib.rs` sends
/// the erase before the frame). Spaces drawn there would be copied by the
/// terminal's mouse selection; erased cells are not. Only for rows that
/// reach the right edge of the screen, since the erase runs to it.
fn leave_tails(frame: &mut Frame, area: Rect, theme: &Theme, tails: &mut Vec<(u16, u16)>) {
  if area.is_empty() || area.right() != frame.area().right() {
    return;
  }
  let buffer = frame.buffer_mut();
  for y in area.top()..area.bottom() {
    let last = (area.left()..area.right()).rev().find(|&x| {
      let cell = &buffer[(x, y)];
      cell.symbol() != " " || cell.bg == theme.selected_background
    });
    // After a wide character, past both of its cells.
    let tail = last.map_or(area.left(), |x| {
      let width = argvus_tui::text::display_width(buffer[(x, y)].symbol()).max(1);
      x.saturating_add(u16::try_from(width).unwrap_or(1))
    });
    for x in tail..area.right() {
      buffer[(x, y)].set_diff_option(CellDiffOption::Skip);
    }
    tails.push((tail, y));
  }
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

/// One line, scrolled sideways so the cursor stays in view. Returns the
/// inside of its frame.
fn draw_title(frame: &mut Frame, area: Rect, theme: &Theme, field: &Field, focused: bool) -> Rect {
  let block = field_block(theme, focused);
  let inner = block.inner(area);
  frame.render_widget(block, area);
  let text = field.chars();
  let cursor = field.cursor();
  let width = usize::from(inner.width.max(1));
  // Drop characters from the start until the cursor fits.
  let mut start = 0;
  while start < cursor && field::cells(&text[start..cursor]) >= width {
    start = next_grapheme_boundary(text, start);
  }
  let selection = field.selection();
  frame.render_widget(
    Paragraph::new(row_line(text, start..text.len(), selection.as_ref(), theme)),
    inner,
  );
  if focused {
    let column = u16::try_from(field::cells(&text[start..cursor])).unwrap_or(u16::MAX);
    frame.set_cursor_position((inner.x.saturating_add(column), inner.y));
  }
  inner
}

/// The description text, broken at the field's width, scrolled so the
/// cursor's row stays in view.
fn draw_description(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  field: &Field,
  focused: bool,
) -> FormLayout {
  let block = field_block(theme, focused);
  let inner = block.inner(area);
  frame.render_widget(block, area);
  let width = usize::from(inner.width.max(1));
  let text = field.chars();
  let (row, column) = field.cursor_position(width);
  let height = usize::from(inner.height.max(1));
  let top = row.saturating_sub(height - 1);
  let selection = field.selection();
  let lines: Vec<Line> = field::rows(text, width)
    .into_iter()
    .skip(top)
    .take(height)
    .map(|range| row_line(text, range, selection.as_ref(), theme))
    .collect();
  frame.render_widget(Paragraph::new(lines), inner);
  if focused {
    let x = u16::try_from(column).unwrap_or(u16::MAX);
    let y = u16::try_from(row - top).unwrap_or(u16::MAX);
    frame.set_cursor_position((inner.x.saturating_add(x), inner.y.saturating_add(y)));
  }
  FormLayout {
    description: inner,
    description_top: top,
  }
}

/// The characters of `range`, the selected ones highlighted.
fn row_line(
  text: &[char],
  range: Range<usize>,
  selection: Option<&Range<usize>>,
  theme: &Theme,
) -> Line<'static> {
  let normal = Style::new().fg(theme.foreground);
  let selected = Style::new()
    .fg(theme.selected_foreground)
    .bg(theme.selected_background);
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

/// The description formatted, from line `preview_scroll`. Returns the
/// inside of its frame.
fn draw_preview(
  frame: &mut Frame,
  area: Rect,
  app: &App,
  theme: &Theme,
  form: &TaskForm,
  focused: bool,
) -> Rect {
  let block = field_block(theme, focused);
  let inner = block.inner(area);
  let text = form.description.text();
  let paragraph = if text.trim().is_empty() {
    Paragraph::new(app.texts.tr("task.no_description"))
      .style(Style::new().fg(theme.muted).add_modifier(Modifier::ITALIC))
  } else {
    let palette = Palette {
      accent: theme.accent,
      muted: theme.muted,
    };
    Paragraph::new(markdown::lines(&text, palette))
      .style(Style::new().fg(theme.foreground))
      .scroll((form.preview_scroll, 0))
  };
  frame.render_widget(paragraph.wrap(Wrap { trim: false }).block(block), area);
  inner
}
