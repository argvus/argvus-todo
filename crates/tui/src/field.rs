//! A text field of the task editor: the text, the cursor and a selection,
//! counted in characters.
//!
//! The description breaks into rows at the width of its box ([`rows`]), and
//! Up and Down move between those rows, not only between lines. Shift with
//! the arrows, Home or End selects; Ctrl+A selects everything. Typing or
//! pasting replaces the selection, and Backspace or Delete removes it.
//! Ctrl+Z undoes the last change and Ctrl+Y (or Ctrl+Shift+Z) redoes it; a
//! word typed or a run of deletions is one change.

use argvus_tui::text::{display_width, next_grapheme_boundary, previous_grapheme_boundary};
use argvus_tui::text_editor::text_character;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::ops::Range;

/// Cells a tab takes on screen.
const TAB_WIDTH: usize = 4;

/// Longest text kept, in characters, so a huge paste cannot fill the memory;
/// the store refuses long titles and descriptions with its own message.
const MAX_CHARS: usize = 256 * 1024;

/// Changes Ctrl+Z can undo.
const UNDO_STEPS: usize = 100;

/// The text and cursor to go back to.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Snapshot {
  value: Vec<char>,
  cursor: usize,
}

/// The kind of the last change, so a run of typing or of deleting is undone
/// in one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edit {
  /// Anything that ends a run: a move, a paste, a line break, a space.
  Other,
  Typing,
  Deleting,
}

/// What a key asks for, beyond editing the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldOutcome {
  Pending,
  /// Enter in a one-line field.
  Submit,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
  value: Vec<char>,
  cursor: usize,
  /// The other end of the selection, when there is one.
  anchor: Option<usize>,
  /// The column kept while Up and Down cross shorter rows.
  column: Option<usize>,
  multiline: bool,
  undo: Vec<Snapshot>,
  redo: Vec<Snapshot>,
  last_edit: Edit,
}

impl Field {
  /// One line, with the cursor at its end.
  pub fn single_line(text: &str) -> Self {
    Self::new(text, false)
  }

  /// Several lines, with the cursor at the end.
  pub fn multi_line(text: &str) -> Self {
    Self::new(text, true)
  }

  fn new(text: &str, multiline: bool) -> Self {
    let mut field = Self {
      value: Vec::new(),
      cursor: 0,
      anchor: None,
      column: None,
      multiline,
      undo: Vec::new(),
      redo: Vec::new(),
      last_edit: Edit::Other,
    };
    field.paste(text);
    // The text it opens with is not a change to undo.
    field.undo.clear();
    field
  }

  pub fn text(&self) -> String {
    self.value.iter().collect()
  }

  pub fn chars(&self) -> &[char] {
    &self.value
  }

  /// Where typed text goes, in characters.
  pub fn cursor(&self) -> usize {
    self.cursor
  }

  /// The selected characters; never empty.
  pub fn selection(&self) -> Option<Range<usize>> {
    let anchor = self.anchor.filter(|anchor| *anchor != self.cursor)?;
    Some(anchor.min(self.cursor)..anchor.max(self.cursor))
  }

  pub fn selected_text(&self) -> Option<String> {
    self
      .selection()
      .map(|range| self.value[range].iter().collect())
  }

  pub fn select_all(&mut self) {
    self.anchor = Some(0);
    self.cursor = self.value.len();
    self.column = None;
    self.last_edit = Edit::Other;
  }

  /// Goes back to the text before the last change; false when there is
  /// nothing to undo.
  pub fn undo(&mut self) -> bool {
    let Some(snapshot) = self.undo.pop() else {
      return false;
    };
    let current = self.snapshot();
    self.redo.push(current);
    self.restore(snapshot);
    true
  }

  /// Applies again the last change undone.
  pub fn redo(&mut self) -> bool {
    let Some(snapshot) = self.redo.pop() else {
      return false;
    };
    let current = self.snapshot();
    self.undo.push(current);
    self.restore(snapshot);
    true
  }

  /// Inserts pasted text at the cursor, in place of the selection. Carriage
  /// returns are dropped; a one-line field also drops line breaks and tabs.
  pub fn paste(&mut self, text: &str) {
    self.edit(Edit::Other, |field| {
      field.delete_selection();
      for character in text.chars() {
        match character {
          '\r' => {}
          '\n' | '\t' if !field.multiline => {}
          _ => field.insert(character),
        }
      }
    });
  }

  /// Handles a key. `width` is the width of the field's box in cells, where
  /// its rows break; a one-line field scrolls instead, so it passes
  /// `usize::MAX`.
  pub fn handle(&mut self, key: KeyEvent, width: usize) -> FieldOutcome {
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);
    let control = key.modifiers.contains(KeyModifiers::CONTROL);
    // Ctrl, with or without Shift, and nothing else.
    let chord = key.modifiers.difference(KeyModifiers::SHIFT) == KeyModifiers::CONTROL;
    match key.code {
      KeyCode::Enter if !self.multiline => return FieldOutcome::Submit,
      KeyCode::Enter => self.edit(Edit::Other, |field| {
        field.delete_selection();
        field.insert('\n');
      }),
      KeyCode::Left
      | KeyCode::Right
      | KeyCode::Up
      | KeyCode::Down
      | KeyCode::Home
      | KeyCode::End => self.motion(key.code, shift, control, width),
      KeyCode::Backspace => self.delete(false),
      KeyCode::Delete => self.delete(true),
      KeyCode::Char('a' | 'A') if chord => self.select_all(),
      // Without the kitty protocol Ctrl+Shift+Z arrives as Ctrl+Z, so it
      // redoes only where the terminal tells them apart.
      KeyCode::Char('Z') if chord => {
        self.redo();
      }
      KeyCode::Char('z') if chord && shift => {
        self.redo();
      }
      KeyCode::Char('z') if chord => {
        self.undo();
      }
      KeyCode::Char('y' | 'Y') if chord => {
        self.redo();
      }
      KeyCode::Char(_) => {
        if let Some(character) = text_character(key) {
          // A word is one change: a space or a replaced selection starts
          // another one.
          let kind = if character.is_whitespace() || self.selection().is_some() {
            Edit::Other
          } else {
            Edit::Typing
          };
          self.edit(kind, |field| {
            field.delete_selection();
            field.insert(character);
          });
        }
      }
      _ => {}
    }
    FieldOutcome::Pending
  }

  /// Backspace (`forward` false) or Delete: the selection, or one grapheme.
  fn delete(&mut self, forward: bool) {
    let kind = if self.selection().is_some() {
      Edit::Other
    } else {
      Edit::Deleting
    };
    self.edit(kind, |field| {
      if field.delete_selection() {
        return;
      }
      if forward && field.cursor < field.value.len() {
        let next = next_grapheme_boundary(&field.value, field.cursor);
        field.value.drain(field.cursor..next);
      } else if !forward && field.cursor > 0 {
        let previous = previous_grapheme_boundary(&field.value, field.cursor);
        field.value.drain(previous..field.cursor);
        field.cursor = previous;
      }
      field.column = None;
    });
  }

  /// Applies a change, keeping the text before it for Ctrl+Z. A run of
  /// changes of the same kind (typing a word, deleting) is undone at once.
  fn edit(&mut self, kind: Edit, change: impl FnOnce(&mut Self)) {
    let before = self.snapshot();
    change(self);
    if self.value == before.value {
      return;
    }
    if kind == Edit::Other || kind != self.last_edit {
      self.undo.push(before);
      if self.undo.len() > UNDO_STEPS {
        self.undo.remove(0);
      }
    }
    self.redo.clear();
    self.last_edit = kind;
  }

  fn snapshot(&self) -> Snapshot {
    Snapshot {
      value: self.value.clone(),
      cursor: self.cursor,
    }
  }

  fn restore(&mut self, snapshot: Snapshot) {
    self.value = snapshot.value;
    self.cursor = snapshot.cursor.min(self.value.len());
    self.anchor = None;
    self.column = None;
    self.last_edit = Edit::Other;
  }

  /// The row and the column, in cells, where the cursor is drawn when the
  /// rows break at `width`. Past the end of a full row it goes to the start
  /// of the next one.
  pub fn cursor_position(&self, width: usize) -> (usize, usize) {
    let rows = rows(&self.value, width);
    let row = row_of(&rows, self.cursor);
    let column = cells(&self.value[rows[row].start..self.cursor]);
    if column >= width.max(1) {
      (row + 1, 0)
    } else {
      (row, column)
    }
  }

  fn motion(&mut self, code: KeyCode, extend: bool, control: bool, width: usize) {
    let collapse = if extend {
      self.anchor.get_or_insert(self.cursor);
      None
    } else {
      self.anchor.take().and_then(|anchor| {
        let range = anchor.min(self.cursor)..anchor.max(self.cursor);
        (!range.is_empty()).then_some(range)
      })
    };
    if !matches!(code, KeyCode::Up | KeyCode::Down) {
      self.column = None;
    }
    self.last_edit = Edit::Other;
    self.cursor = match (code, collapse) {
      // Left or Right without Shift leaves a selection at its side.
      (KeyCode::Left, Some(range)) => range.start,
      (KeyCode::Right, Some(range)) => range.end,
      (KeyCode::Left, None) => previous_grapheme_boundary(&self.value, self.cursor),
      (KeyCode::Right, None) => next_grapheme_boundary(&self.value, self.cursor),
      (KeyCode::Home, _) if control => 0,
      (KeyCode::End, _) if control => self.value.len(),
      (KeyCode::Home, _) => self.line_start(),
      (KeyCode::End, _) => self.line_end(),
      (KeyCode::Up, _) => self.vertical(false, width),
      (KeyCode::Down, _) => self.vertical(true, width),
      _ => self.cursor,
    };
  }

  /// The position one row up or down, at the kept column. From the first
  /// row Up goes to the start; from the last one Down goes to the end.
  fn vertical(&mut self, down: bool, width: usize) -> usize {
    let rows = rows(&self.value, width);
    let current = row_of(&rows, self.cursor);
    let start = rows[current].start;
    let column = *self
      .column
      .get_or_insert_with(|| cells(&self.value[start..self.cursor]));
    let target = if down {
      Some(current + 1).filter(|row| *row < rows.len())
    } else {
      current.checked_sub(1)
    };
    match target {
      Some(row) => self.at_column(rows[row].clone(), column),
      None if down => self.value.len(),
      None => 0,
    }
  }

  /// The position in `row` closest to `column`, without going past it.
  fn at_column(&self, row: Range<usize>, column: usize) -> usize {
    // The end of a row broken by the width is the start of the next row, so
    // stop before its last character to stay on this one.
    let wrapped = row.end < self.value.len() && self.value[row.end] != '\n';
    let limit = if wrapped && row.end > row.start {
      previous_grapheme_boundary(&self.value, row.end).max(row.start)
    } else {
      row.end
    };
    let mut index = row.start;
    let mut used = 0;
    while index < limit {
      let next = next_grapheme_boundary(&self.value, index).min(limit);
      let width = cells(&self.value[index..next]);
      if used + width > column {
        break;
      }
      used += width;
      index = next;
    }
    index
  }

  fn line_start(&self) -> usize {
    self.value[..self.cursor]
      .iter()
      .rposition(|character| *character == '\n')
      .map_or(0, |index| index + 1)
  }

  fn line_end(&self) -> usize {
    self.value[self.cursor..]
      .iter()
      .position(|character| *character == '\n')
      .map_or(self.value.len(), |offset| self.cursor + offset)
  }

  fn insert(&mut self, character: char) {
    let allowed = !character.is_control() || (self.multiline && matches!(character, '\n' | '\t'));
    if allowed && self.value.len() < MAX_CHARS {
      self.value.insert(self.cursor, character);
      self.cursor += 1;
    }
    self.column = None;
  }

  /// Removes the selection; false when there was none.
  fn delete_selection(&mut self) -> bool {
    let Some(range) = self.selection() else {
      self.anchor = None;
      return false;
    };
    self.cursor = range.start;
    self.value.drain(range);
    self.anchor = None;
    self.column = None;
    true
  }
}

/// A character as drawn: a tab as spaces, other controls as nothing.
pub fn shown(character: char) -> String {
  if character == '\t' {
    " ".repeat(TAB_WIDTH)
  } else if character.is_control() {
    String::new()
  } else {
    character.to_string()
  }
}

/// Cells the characters take on screen.
pub fn cells(characters: &[char]) -> usize {
  characters
    .iter()
    .map(|character| display_width(&shown(*character)))
    .sum()
}

/// The rows of `text`, as character ranges without the line breaks: a new
/// row at each line break, and where the next character would pass `width`
/// cells. A character made of several (a letter and its accent) stays whole.
pub fn rows(text: &[char], width: usize) -> Vec<Range<usize>> {
  let width = width.max(1);
  let mut rows = Vec::new();
  let mut start = 0;
  let mut used = 0;
  let mut index = 0;
  while index < text.len() {
    if text[index] == '\n' {
      rows.push(start..index);
      index += 1;
      start = index;
      used = 0;
      continue;
    }
    let next = next_grapheme_boundary(text, index);
    let width_here = cells(&text[index..next]);
    if used > 0 && used + width_here > width {
      rows.push(start..index);
      start = index;
      used = 0;
    }
    used += width_here;
    index = next;
  }
  rows.push(start..text.len());
  rows
}

/// The row that holds `position`; where a row breaks, the later one.
pub fn row_of(rows: &[Range<usize>], position: usize) -> usize {
  rows
    .iter()
    .rposition(|row| row.start <= position)
    .unwrap_or(0)
}

#[cfg(test)]
mod tests {
  use super::*;

  fn press(field: &mut Field, code: KeyCode, modifiers: KeyModifiers, width: usize) {
    field.handle(KeyEvent::new(code, modifiers), width);
  }

  fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
  }

  #[test]
  fn rows_break_at_line_breaks_and_at_the_width() {
    assert_eq!(rows(&chars("abcdef\ngh"), 4), [0..4, 4..6, 7..9]);
    assert_eq!(rows(&chars("ab\n"), 10), [0..2, 3..3]);
    assert_eq!(rows(&chars(""), 10), vec![0..0], "one empty row");
    assert_eq!(rows(&chars("界界界"), 4), [0..2, 2..3], "wide characters");
    // `e` and a combining acute accent stay on the same row.
    assert_eq!(rows(&chars("abce\u{301}f"), 4), [0..5, 5..6]);
  }

  #[test]
  fn up_and_down_move_between_the_rows_of_a_long_line() {
    // One line of 12 characters in a box of 5 cells: rows of 5, 5 and 2.
    let mut field = Field::multi_line("abcdefghijkl");
    press(&mut field, KeyCode::Home, KeyModifiers::NONE, 5);
    press(&mut field, KeyCode::Right, KeyModifiers::NONE, 5);
    press(&mut field, KeyCode::Right, KeyModifiers::NONE, 5);
    press(&mut field, KeyCode::Down, KeyModifiers::NONE, 5);
    assert_eq!(field.cursor(), 7, "same column, one row down");
    assert_eq!(field.cursor_position(5), (1, 2));
    press(&mut field, KeyCode::Down, KeyModifiers::NONE, 5);
    assert_eq!(field.cursor(), 12, "the short last row: its end");
    press(&mut field, KeyCode::Up, KeyModifiers::NONE, 5);
    assert_eq!(field.cursor(), 7, "the column is kept");
    press(&mut field, KeyCode::Up, KeyModifiers::NONE, 5);
    press(&mut field, KeyCode::Up, KeyModifiers::NONE, 5);
    assert_eq!(field.cursor(), 0, "Up on the first row goes to the start");
  }

  #[test]
  fn down_stays_on_a_full_row_that_continues_below() {
    // `ab`, then `abcdefgh` in rows of 4: from column 2, Down lands on `c`.
    let mut field = Field::multi_line("ab\nabcdefgh");
    press(&mut field, KeyCode::Home, KeyModifiers::CONTROL, 4);
    press(&mut field, KeyCode::End, KeyModifiers::NONE, 4);
    press(&mut field, KeyCode::Down, KeyModifiers::NONE, 4);
    assert_eq!(field.cursor(), 5);
    // Past the end of `abcd`, the cursor would be on the next row: it stops
    // before `d` and stays on this one.
    let mut field = Field::multi_line("x\nabcdefgh");
    press(&mut field, KeyCode::Home, KeyModifiers::CONTROL, 4);
    field.column = Some(10);
    press(&mut field, KeyCode::Down, KeyModifiers::NONE, 4);
    assert_eq!(field.cursor(), 5);
    assert_eq!(field.cursor_position(4), (1, 3));
  }

  #[test]
  fn the_cursor_after_a_full_last_row_is_drawn_on_a_new_row() {
    let field = Field::multi_line("abcd");
    assert_eq!(field.cursor_position(4), (1, 0));
    let field = Field::multi_line("界界");
    assert_eq!(field.cursor_position(5), (0, 4));
  }

  #[test]
  fn shift_selects_and_typing_replaces_the_selection() {
    let mut field = Field::single_line("hello world");
    press(&mut field, KeyCode::Home, KeyModifiers::NONE, usize::MAX);
    for _ in 0..5 {
      press(&mut field, KeyCode::Right, KeyModifiers::SHIFT, usize::MAX);
    }
    assert_eq!(field.selected_text().as_deref(), Some("hello"));
    press(
      &mut field,
      KeyCode::Char('J'),
      KeyModifiers::SHIFT,
      usize::MAX,
    );
    assert_eq!(field.text(), "J world");
    assert_eq!(field.selection(), None);

    press(&mut field, KeyCode::End, KeyModifiers::SHIFT, usize::MAX);
    assert_eq!(field.selected_text().as_deref(), Some(" world"));
    press(&mut field, KeyCode::Left, KeyModifiers::NONE, usize::MAX);
    assert_eq!(
      (field.cursor(), field.selection()),
      (1, None),
      "to its start"
    );
    field.select_all();
    press(
      &mut field,
      KeyCode::Backspace,
      KeyModifiers::NONE,
      usize::MAX,
    );
    assert_eq!(field.text(), "");
  }

  #[test]
  fn shift_up_and_down_select_rows() {
    let mut field = Field::multi_line("one\ntwo\nthree");
    press(&mut field, KeyCode::Up, KeyModifiers::SHIFT, 20);
    press(&mut field, KeyCode::Up, KeyModifiers::SHIFT, 20);
    // From the end of `three` (column 5) to the end of `one`, the shorter row.
    assert_eq!(field.selected_text().as_deref(), Some("\ntwo\nthree"));
    field.paste("X");
    assert_eq!(field.text(), "oneX");
  }

  #[test]
  fn accented_text_is_typed_and_deleted_whole() {
    let mut field = Field::multi_line("");
    for character in ['á', 'ç', 'Ã', 'ü'] {
      press(&mut field, KeyCode::Char(character), KeyModifiers::NONE, 20);
    }
    // AltGr arrives as Ctrl+Alt in some terminals.
    press(
      &mut field,
      KeyCode::Char('º'),
      KeyModifiers::CONTROL | KeyModifiers::ALT,
      20,
    );
    assert_eq!(field.text(), "áçÃüº");
    // A letter with a combining accent is one character on screen.
    field.paste("e\u{301}");
    press(&mut field, KeyCode::Backspace, KeyModifiers::NONE, 20);
    assert_eq!(field.text(), "áçÃüº");
    press(&mut field, KeyCode::Char('x'), KeyModifiers::CONTROL, 20);
    assert_eq!(field.text(), "áçÃüº", "Ctrl+letter is not text");
    press(&mut field, KeyCode::Char('a'), KeyModifiers::CONTROL, 20);
    assert_eq!(
      field.selected_text().as_deref(),
      Some("áçÃüº"),
      "Ctrl+A selects all"
    );
  }

  #[test]
  fn a_single_line_field_drops_line_breaks_and_submits_on_enter() {
    let mut field = Field::single_line("a\nb\r\tc");
    assert_eq!(field.text(), "abc");
    assert_eq!(
      field.handle(
        KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
        usize::MAX
      ),
      FieldOutcome::Submit
    );
    let mut field = Field::multi_line("a\r\nb\tc");
    assert_eq!(field.text(), "a\nb\tc");
    press(&mut field, KeyCode::Enter, KeyModifiers::NONE, 20);
    assert_eq!(field.text(), "a\nb\tc\n");
  }
}
