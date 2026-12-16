//! The task editor page: the title field, then the description with two
//! tabs, Write (the text) and Preview (the formatted Markdown), as in the
//! window's editor. Reads the state only.

use crate::app::{App, DescriptionTab, TaskField, TaskForm, TaskTarget};
use crate::draw::panel;
use crate::markdown::{self, Palette};
use argvus_theme::Theme;
use argvus_tui::picker;
use argvus_tui::text::display_width;
use argvus_tui::text_editor::TextEditor;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, BorderType, Paragraph, Wrap};

/// Cells a tab takes in the text field.
const TAB_WIDTH: usize = 4;

pub fn draw(frame: &mut Frame, area: Rect, app: &App, form: &TaskForm, theme: &Theme) {
  let texts = &app.texts;
  let heading = texts.tr(match form.target {
    TaskTarget::New(_) => "task.new_title",
    TaskTarget::Edit(_) => "task.edit_title",
  });
  let block = panel(theme, heading, true);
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
  draw_title(frame, title_area, theme, &form.title, title_focused);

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

  match form.tab {
    DescriptionTab::Write => draw_description(
      frame,
      description_area,
      theme,
      &form.description,
      description_focused,
    ),
    DescriptionTab::Preview => draw_preview(
      frame,
      description_area,
      app,
      theme,
      form,
      description_focused,
    ),
  }
  frame.render_widget(
    Paragraph::new(texts.tr("editor.markdown_hint")).style(Style::new().fg(theme.muted)),
    hint_area,
  );
}

fn label_style(theme: &Theme, focused: bool) -> Style {
  if focused {
    Style::new().fg(theme.accent).add_modifier(Modifier::BOLD)
  } else {
    Style::new().fg(theme.muted)
  }
}

/// The frame of a field; its border shows which field has the keyboard.
fn field_block(theme: &Theme, focused: bool) -> Block<'static> {
  Block::bordered()
    .border_type(if theme.rounded_corners {
      BorderType::Rounded
    } else {
      BorderType::Plain
    })
    .border_style(Style::new().fg(if focused {
      theme.border_active
    } else {
      theme.border
    }))
}

/// One line, scrolled sideways so the cursor stays in view.
fn draw_title(frame: &mut Frame, area: Rect, theme: &Theme, editor: &TextEditor, focused: bool) {
  let block = field_block(theme, focused);
  let inner = block.inner(area);
  frame.render_widget(block, area);
  let text: Vec<char> = editor.text().chars().collect();
  let cursor = cursor_index(editor);
  let width = usize::from(inner.width.max(1));
  // Drop characters from the start until the cursor fits.
  let mut start = 0;
  while start < cursor && cells(&text[start..cursor]) >= width {
    start += 1;
  }
  let shown: String = text[start..]
    .iter()
    .map(|character| shown_char(*character))
    .collect();
  frame.render_widget(
    Paragraph::new(shown).style(Style::new().fg(theme.foreground)),
    inner,
  );
  if focused {
    let column = u16::try_from(cells(&text[start..cursor])).unwrap_or(u16::MAX);
    frame.set_cursor_position((inner.x.saturating_add(column), inner.y));
  }
}

/// The description text, broken at the field's width, scrolled so the
/// cursor's row stays in view.
fn draw_description(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  editor: &TextEditor,
  focused: bool,
) {
  let block = field_block(theme, focused);
  let inner = block.inner(area);
  frame.render_widget(block, area);
  let text: Vec<char> = editor.text().chars().collect();
  let (rows, (row, column)) = wrap(&text, cursor_index(editor), usize::from(inner.width));
  let height = usize::from(inner.height.max(1));
  let top = row.saturating_sub(height - 1);
  let lines: Vec<Line> = rows
    .into_iter()
    .skip(top)
    .take(height)
    .map(Line::from)
    .collect();
  frame.render_widget(
    Paragraph::new(lines).style(Style::new().fg(theme.foreground)),
    inner,
  );
  if focused {
    let x = u16::try_from(column).unwrap_or(u16::MAX);
    let y = u16::try_from(row - top).unwrap_or(u16::MAX);
    frame.set_cursor_position((inner.x.saturating_add(x), inner.y.saturating_add(y)));
  }
}

/// The description formatted, from line `preview_scroll`.
fn draw_preview(
  frame: &mut Frame,
  area: Rect,
  app: &App,
  theme: &Theme,
  form: &TaskForm,
  focused: bool,
) {
  let block = field_block(theme, focused);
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
}

/// Where the editor's cursor is, in characters. The editor keeps it private
/// but marks it in [`TextEditor::inline_value`]: the first character that
/// differs from the text is the marker. (A text with the marker glyph `▏`
/// right at the cursor shifts it by one, which only moves the drawn cursor.)
fn cursor_index(editor: &TextEditor) -> usize {
  let text: Vec<char> = editor.text().chars().collect();
  editor
    .inline_value()
    .chars()
    .zip(&text)
    .position(|(shown, typed)| shown != *typed)
    .unwrap_or(text.len())
}

fn shown_char(character: char) -> String {
  if character == '\t' {
    " ".repeat(TAB_WIDTH)
  } else if character.is_control() {
    String::new()
  } else {
    character.to_string()
  }
}

fn cells(characters: &[char]) -> usize {
  characters
    .iter()
    .map(|character| display_width(&shown_char(*character)))
    .sum()
}

/// `text` broken into rows at line breaks and at `width` cells, and the row
/// and column of the character index `cursor`.
fn wrap(text: &[char], cursor: usize, width: usize) -> (Vec<String>, (usize, usize)) {
  let width = width.max(1);
  let mut rows = vec![String::new()];
  let mut row_width = 0;
  let mut position = (0, 0);
  for (index, character) in text.iter().enumerate() {
    if index == cursor {
      position = (rows.len() - 1, row_width);
    }
    if *character == '\n' {
      rows.push(String::new());
      row_width = 0;
      continue;
    }
    let shown = shown_char(*character);
    let cell_width = display_width(&shown);
    if row_width + cell_width > width && row_width > 0 {
      rows.push(String::new());
      row_width = 0;
      if index == cursor {
        position = (rows.len() - 1, 0);
      }
    }
    if let Some(row) = rows.last_mut() {
      row.push_str(&shown);
    }
    row_width += cell_width;
  }
  if cursor >= text.len() {
    // At the end: past the last character, or on a new row when it is full.
    position = if row_width >= width {
      rows.push(String::new());
      (rows.len() - 1, 0)
    } else {
      (rows.len() - 1, row_width)
    };
  }
  (rows, position)
}

#[cfg(test)]
mod tests {
  use super::*;

  fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
  }

  #[test]
  fn wrap_breaks_at_line_breaks_and_width() {
    let (rows, position) = wrap(&chars("abcdef\ngh"), 4, 4);
    assert_eq!(rows, ["abcd", "ef", "gh"]);
    assert_eq!(
      position,
      (1, 0),
      "the fifth character starts the second row"
    );
  }

  #[test]
  fn wrap_places_the_cursor_at_the_end() {
    let (rows, position) = wrap(&chars("ab\n"), 3, 10);
    assert_eq!(rows, ["ab", ""]);
    assert_eq!(position, (1, 0));
    let (_, position) = wrap(&chars("abcd"), 4, 4);
    assert_eq!(position, (1, 0), "a full row moves the cursor down");
  }

  #[test]
  fn wrap_counts_wide_characters_as_two_cells() {
    let (rows, position) = wrap(&chars("界界界"), 3, 4);
    assert_eq!(rows, ["界界", "界"]);
    assert_eq!(position, (1, 2));
  }

  #[test]
  fn cursor_index_follows_the_editor() {
    let mut editor = TextEditor::multi_line("", "hello");
    assert_eq!(cursor_index(&editor), 5);
    editor.handle(crossterm::event::KeyEvent::new(
      crossterm::event::KeyCode::Left,
      crossterm::event::KeyModifiers::NONE,
    ));
    assert_eq!(cursor_index(&editor), 4);
  }
}
