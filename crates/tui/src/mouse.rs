//! The mouse in the task editor. A drag with the left button selects inside
//! the title or the description, never the page around them, and scrolls the
//! description while it is held at an edge; the wheel scrolls it too.
//!
//! The terminal knows only screen rows: its own selection takes whole ones
//! and cannot scroll a text the TUI draws. So the TUI takes the mouse here.
//! In the title and the Write tab the selection is the field's, the one Shift
//! and the arrows make. The preview has no cursor: its selection is made of
//! cells of the formatted text.
//!
//! Every handler says whether something on screen changed, so a move inside
//! the same character costs no frame.

use crate::app::{DescriptionTab, TaskField, TaskForm};
use crate::field;
use crate::markdown::Palette;
use crate::task_page::{preview_paragraph, text_end};
use argvus_tui::text::display_width;
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::Style;
use ratatui::widgets::Widget;
use std::ops::Range;
use std::time::{Duration, Instant};

/// Rows the description moves for one wheel step.
const WHEEL_ROWS: isize = 3;

/// Time between two rows while a drag is held at an edge.
const SCROLL_INTERVAL: Duration = Duration::from_millis(50);

/// Rows of the preview drawn at a time to copy them.
const COPIED_ROWS: u16 = 256;

/// A drag with the left button, from the press to the release.
#[derive(Debug)]
pub(crate) struct Drag {
  start: DragStart,
  /// Where the pointer is; none until it moves.
  pointer: Option<Position>,
  last_scroll: Instant,
}

/// What the button was pressed on.
#[derive(Debug, Clone, PartialEq, Eq)]
enum DragStart {
  /// A character of the title.
  Title(Range<usize>),
  /// A character of the description's text.
  Write(Range<usize>),
  Preview(PreviewCell),
}

/// A row of the wrapped preview, counted from its start, and a column.
type PreviewCell = (usize, u16);

/// The cells selected in the preview, both ends included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PreviewSelection {
  anchor: PreviewCell,
  cursor: PreviewCell,
  /// The width the preview was wrapped at. At another width the rows are
  /// others, and the selection no longer holds.
  width: u16,
}

impl PreviewSelection {
  fn ordered(&self) -> (PreviewCell, PreviewCell) {
    (self.anchor.min(self.cursor), self.anchor.max(self.cursor))
  }

  /// The selected cells of row `y` of `area`, where the preview is drawn
  /// from its row `top`: whole characters, up to the end of the text.
  fn columns(&self, buffer: &Buffer, area: Rect, top: usize, y: u16) -> Option<Range<u16>> {
    let row = top + usize::from(y - area.y);
    let (start, end) = self.ordered();
    if row < start.0 || row > end.0 {
      return None;
    }
    let is_wide = |x: u16| display_width(buffer[(x, y)].symbol()) > 1;
    let mut first = area.x + if row == start.0 { start.1 } else { 0 };
    if first > area.x && is_wide(first - 1) {
      first -= 1;
    }
    let mut after = text_end(buffer, area, y, |_| false);
    if row == end.0 {
      let last = area.x + end.1;
      after = after.min(last + if is_wide(last) { 2 } else { 1 });
    }
    (first < after).then_some(first..after)
  }

  /// Draws the selection over the preview, already drawn from row `top`.
  pub(crate) fn highlight(&self, buffer: &mut Buffer, area: Rect, top: usize, style: Style) {
    if self.width != area.width {
      return;
    }
    for y in area.top()..area.bottom() {
      for x in self.columns(buffer, area, top, y).into_iter().flatten() {
        buffer[(x, y)].set_style(style);
      }
    }
  }

  /// The selected text, as the preview shows it. Rows out of view count
  /// too, so they are drawn again, off the screen.
  fn text(&self, description: &str) -> String {
    let mut paragraph = preview_paragraph(description, Palette::PLAIN);
    let ((first, _), (last, _)) = self.ordered();
    let after = paragraph.line_count(self.width).min(last + 1);
    let mut lines = Vec::new();
    let mut top = first;
    while top < after {
      // The preview does not scroll past what fits here (`draw_preview`).
      let Ok(scroll) = u16::try_from(top) else {
        break;
      };
      let height = u16::try_from(after - top).map_or(COPIED_ROWS, |rows| rows.min(COPIED_ROWS));
      let area = Rect::new(0, 0, self.width, height);
      let mut buffer = Buffer::empty(area);
      paragraph = paragraph.scroll((scroll, 0));
      (&paragraph).render(area, &mut buffer);
      lines.extend((0..height).map(|y| {
        self
          .columns(&buffer, area, top, y)
          .map_or_else(String::new, |columns| row_text(&buffer, columns, y))
      }));
      top += usize::from(height);
    }
    lines.join("\n")
  }
}

/// The text of some cells of row `y`; the second cell of a wide character
/// holds none.
fn row_text(buffer: &Buffer, columns: Range<u16>, y: u16) -> String {
  let mut text = String::new();
  let mut hidden = 0;
  for x in columns {
    if hidden > 0 {
      hidden -= 1;
      continue;
    }
    let symbol = buffer[(x, y)].symbol();
    text.push_str(symbol);
    hidden = display_width(symbol).saturating_sub(1);
  }
  text
}

/// The anchor and the cursor of a selection from the character `start` to
/// the character `end`, both included in either direction, as terminals
/// select. On the same character it is empty.
fn selection_ends(start: &Range<usize>, end: &Range<usize>) -> (usize, usize) {
  match end.start.cmp(&start.start) {
    std::cmp::Ordering::Greater => (start.start, end.end),
    std::cmp::Ordering::Less => (start.end, end.start),
    std::cmp::Ordering::Equal => (start.start, start.start),
  }
}

/// The column and the row of `at` inside `area`; from outside it, those of
/// the closest cell.
fn cell_in(at: Position, area: Rect) -> (u16, u16) {
  let within =
    |value: u16, start: u16, length: u16| value.saturating_sub(start).min(length.saturating_sub(1));
  (
    within(at.x, area.x, area.width),
    within(at.y, area.y, area.height),
  )
}

impl TaskForm {
  /// The left button went down: the field under the pointer gets the
  /// keyboard and, where it has one, the cursor.
  pub(crate) fn press(&mut self, at: Position, now: Instant) -> bool {
    let layout = self.layout.get();
    self.drag = None;
    let start = if layout.title.contains(at) {
      self.field = TaskField::Title;
      let character = self.title_character(at);
      self.title.select(character.start, character.start);
      DragStart::Title(character)
    } else if layout.description.contains(at) {
      self.field = TaskField::Description;
      match self.tab {
        DescriptionTab::Write => {
          let character = self.description_character(at);
          self.description.select(character.start, character.start);
          DragStart::Write(character)
        }
        DescriptionTab::Preview => DragStart::Preview(self.preview_cell(at)),
      }
    } else {
      return false;
    };
    self.follow_cursor = false;
    self.preview_selection = None;
    self.drag = Some(Drag {
      start,
      pointer: None,
      last_scroll: now,
    });
    true
  }

  /// The pointer moved with the button down.
  pub(crate) fn drag_to(&mut self, at: Position) -> bool {
    let Some(drag) = &mut self.drag else {
      return false;
    };
    drag.pointer = Some(at);
    match drag.start.clone() {
      DragStart::Title(start) => {
        let (anchor, cursor) = selection_ends(&start, &self.title_character(at));
        self.title.select(anchor, cursor)
      }
      DragStart::Write(start) => {
        let (anchor, cursor) = selection_ends(&start, &self.description_character(at));
        self.description.select(anchor, cursor)
      }
      DragStart::Preview(anchor) => {
        let width = self.layout.get().description.width;
        let cursor = self.preview_cell(at);
        let is_shown = anchor != cursor && !self.description.is_blank();
        let selection = is_shown.then_some(PreviewSelection {
          anchor,
          cursor,
          width,
        });
        let has_changed = selection != self.preview_selection;
        self.preview_selection = selection;
        has_changed
      }
    }
  }

  /// Whether the pointer moved since the button went down.
  pub(crate) fn is_dragging(&self) -> bool {
    self
      .drag
      .as_ref()
      .is_some_and(|drag| drag.pointer.is_some())
  }

  /// The button went up; true when the drag left something selected.
  pub(crate) fn release(&mut self) -> bool {
    self.drag.take().is_some_and(|drag| match drag.start {
      DragStart::Title(_) => self.title.selection().is_some(),
      DragStart::Write(_) => self.description.selection().is_some(),
      DragStart::Preview(_) => self.preview_selection.is_some(),
    })
  }

  /// One wheel step. During a drag the selection follows the text that
  /// comes under the pointer.
  pub(crate) fn wheel(&mut self, at: Position, up: bool) -> bool {
    self.follow_cursor = false;
    let has_moved = self.scroll_by(if up { -WHEEL_ROWS } else { WHEEL_ROWS });
    if has_moved && self.drag.is_some() {
      self.drag_to(at);
    }
    has_moved
  }

  pub(crate) fn next_autoscroll(&self, now: Instant) -> Option<Duration> {
    self.edge_step()?;
    let last_scroll = self.drag.as_ref()?.last_scroll;
    Some(SCROLL_INTERVAL.saturating_sub(now.saturating_duration_since(last_scroll)))
  }

  pub(crate) fn autoscroll(&mut self, now: Instant) -> bool {
    if self.next_autoscroll(now) != Some(Duration::ZERO) {
      return false;
    }
    let (Some(step), Some(drag)) = (self.edge_step(), &mut self.drag) else {
      return false;
    };
    drag.last_scroll = now;
    let pointer = drag.pointer;
    self.scroll_by(step);
    if let Some(at) = pointer {
      self.drag_to(at);
    }
    true
  }

  /// The way the drag scrolls the description: up on its first row or
  /// above it, down on its last one or below, while there is text there.
  fn edge_step(&self) -> Option<isize> {
    let drag = self.drag.as_ref()?;
    let at = drag.pointer?;
    let layout = self.layout.get();
    let area = layout.description;
    if matches!(drag.start, DragStart::Title(_)) || area.is_empty() {
      return None;
    }
    // With a single row, only the outside of the box is an edge.
    let edge = u16::from(area.height > 1);
    if at.y < area.top() + edge {
      (self.scroll.get() > 0).then_some(-1)
    } else if at.y >= area.bottom() - edge {
      (self.scroll.get() < layout.description_end).then_some(1)
    } else {
      None
    }
  }

  /// The selection of the field in use.
  pub(crate) fn selected_text(&self) -> Option<String> {
    match (self.field, self.tab) {
      (TaskField::Title, _) => self.title.selected_text(),
      (TaskField::Description, DescriptionTab::Write) => self.description.selected_text(),
      (TaskField::Description, DescriptionTab::Preview) => self
        .preview_selection
        .map(|selection| selection.text(&self.description.text())),
    }
  }

  fn title_character(&self, at: Position) -> Range<usize> {
    let layout = self.layout.get();
    let (column, _) = cell_in(at, layout.title);
    let text = self.title.chars();
    let hidden = field::cells(&text[..layout.title_start.min(text.len())]);
    self
      .title
      .character_at(0, hidden + usize::from(column), usize::MAX)
  }

  fn description_character(&self, at: Position) -> Range<usize> {
    let layout = self.layout.get();
    let (column, row) = cell_in(at, layout.description);
    self.description.character_at(
      self.scroll.get() + usize::from(row),
      usize::from(column),
      layout.description_width(),
    )
  }

  fn preview_cell(&self, at: Position) -> PreviewCell {
    let (column, row) = cell_in(at, self.layout.get().description);
    (self.scroll.get() + usize::from(row), column)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const WIDTH: u16 = 12;

  fn select(anchor: PreviewCell, cursor: PreviewCell) -> PreviewSelection {
    PreviewSelection {
      anchor,
      cursor,
      width: WIDTH,
    }
  }

  #[test]
  fn a_selection_includes_both_characters_in_either_direction() {
    assert_eq!(selection_ends(&(2..3), &(5..7)), (2, 7));
    assert_eq!(selection_ends(&(5..7), &(2..3)), (7, 2));
    assert_eq!(selection_ends(&(5..7), &(5..7)), (5, 5));
    // From after the end of a row, over its line break.
    assert_eq!(selection_ends(&(4..4), &(5..6)), (4, 6));
  }

  #[test]
  fn a_position_outside_the_box_is_its_closest_cell() {
    let area = Rect::new(2, 3, 10, 4);
    assert_eq!(cell_in(Position::new(0, 0), area), (0, 0));
    assert_eq!(cell_in(Position::new(5, 4), area), (3, 1));
    assert_eq!(cell_in(Position::new(90, 90), area), (9, 3));
  }

  #[test]
  fn the_preview_copies_its_wrapped_rows_without_their_padding() {
    // Rows: `alpha beta`, `gamma`, an empty one, `• 日本 x`.
    let text = "alpha beta gamma\n\n- 日本 x";
    assert_eq!(
      select((0, 6), (3, WIDTH - 1)).text(text),
      "beta\ngamma\n\n• 日本 x"
    );
    assert_eq!(select((1, 2), (0, 6)).text(text), "beta\ngam", "backwards");
    assert_eq!(
      select((3, 3), (3, 4)).text(text),
      "日本",
      "whole characters"
    );
    assert_eq!(select((3, 5), (40, 0)).text(text), "本 x", "below the text");
  }

  #[test]
  fn a_long_preview_is_copied_whole() {
    let text: String = (0..700).map(|index| format!("- {index}\n")).collect();
    let copied = select((0, 0), (699, WIDTH - 1)).text(&text);
    assert_eq!(copied.lines().count(), 700);
    assert_eq!(copied.lines().nth(COPIED_ROWS.into()), Some("• 256"));
    assert!(copied.ends_with("• 699"));
  }
}
