//! Task descriptions with their Markdown formatting, as terminal lines.
//!
//! The core reads the Markdown into blocks; this module styles them with the
//! theme's colors. Text is drawn as text: nothing in a description can move
//! the cursor or change the terminal.

use argvus_todo_core::markdown::{self, Block, BlockKind, Inline, ListMarker};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

/// The same outlined Nerd Font pair used by the Control Center.
pub(crate) fn checkbox_mark(on: bool) -> &'static str {
  if on { "󰱒" } else { "󰄱" }
}

/// The colors the description uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
  pub accent: Color,
  pub muted: Color,
}

impl Palette {
  /// No colors: for measuring the text.
  pub const PLAIN: Self = Self {
    accent: Color::Reset,
    muted: Color::Reset,
  };
}

/// The lines of `text`, with an empty line between blocks except between the
/// items of a list.
pub fn lines(text: &str, palette: Palette) -> Vec<Line<'static>> {
  let blocks = markdown::parse(text);
  let mut lines = Vec::new();
  let mut previous: Option<&Block> = None;
  for block in &blocks {
    let in_list = |block: &Block| matches!(block.kind, BlockKind::ListItem { .. });
    if previous.is_some_and(|previous| !(in_list(previous) && in_list(block))) {
      lines.push(Line::default());
    }
    lines.extend(block_lines(block, palette));
    previous = Some(block);
  }
  lines
}

fn block_lines(block: &Block, palette: Palette) -> Vec<Line<'static>> {
  let muted = Style::new().fg(palette.muted);
  let mut prefix: Vec<Span<'static>> = Vec::new();
  if block.quote > 0 {
    prefix.push(Span::styled("│ ".repeat(block.quote), muted));
  }
  let (lead, base) = match block.kind {
    BlockKind::Heading(level) => {
      let style = Style::new().fg(palette.accent).add_modifier(Modifier::BOLD);
      let style = if level == 1 {
        style.add_modifier(Modifier::UNDERLINED)
      } else {
        style
      };
      (String::new(), style)
    }
    BlockKind::ListItem { depth, marker } => (
      format!(
        "{}{}",
        "  ".repeat(depth.saturating_sub(1)),
        match marker {
          ListMarker::Task(on) => format!("{} ", checkbox_mark(on)),
          _ => markdown::marker_text(marker),
        }
      ),
      Style::new(),
    ),
    BlockKind::Code => ("  ".to_owned(), muted),
    BlockKind::Rule => {
      prefix.push(Span::styled("─".repeat(24), muted));
      return vec![Line::from(prefix)];
    }
    BlockKind::Paragraph => ("  ".repeat(block.indent), Style::new()),
  };
  if !lead.is_empty() {
    let lead_style = if matches!(block.kind, BlockKind::ListItem { .. }) {
      Style::new().fg(palette.accent)
    } else {
      base
    };
    prefix.push(Span::styled(lead, lead_style));
  }
  // Lines after a line break line up with the text, not with the marker.
  let continuation = Span::raw(
    " ".repeat(
      prefix
        .iter()
        .map(|span| argvus_tui::text::display_width(&span.content))
        .sum::<usize>(),
    ),
  );
  let mut lines = Vec::new();
  let mut current = prefix;
  for inline in &block.inlines {
    let style = inline_style(inline, base, palette);
    for (index, piece) in inline.text.split('\n').enumerate() {
      if index > 0 {
        lines.push(Line::from(std::mem::take(&mut current)));
        current.push(continuation.clone());
      }
      if !piece.is_empty() {
        current.push(Span::styled(piece.to_owned(), style));
      }
    }
    if let Some(target) = inline
      .link
      .as_ref()
      .filter(|target| **target != inline.text)
    {
      current.push(Span::styled(format!(" ({target})"), muted));
    }
  }
  lines.push(Line::from(current));
  lines
}

fn inline_style(inline: &Inline, base: Style, palette: Palette) -> Style {
  let mut style = base;
  if inline.style.bold {
    style = style.add_modifier(Modifier::BOLD);
  }
  if inline.style.italic {
    style = style.add_modifier(Modifier::ITALIC);
  }
  if inline.style.strike {
    style = style.add_modifier(Modifier::CROSSED_OUT);
  }
  if inline.style.code {
    style = style.fg(palette.muted);
  }
  if inline.link.is_some() {
    style = style.fg(palette.accent).add_modifier(Modifier::UNDERLINED);
  }
  style
}

#[cfg(test)]
mod tests {
  use super::*;

  fn text(lines: &[Line<'_>]) -> Vec<String> {
    lines.iter().map(ToString::to_string).collect()
  }

  #[test]
  fn shows_markers_code_quotes_and_links() {
    let lines = lines(
      "# Plano\n\n- um\n  - dois\n- [x] feito\n\n> citação\n\n```\na\nb\n```\n\n[site](https://argvus.org)",
      Palette::PLAIN,
    );
    assert_eq!(
      text(&lines),
      [
        "Plano",
        "",
        "• um",
        "  • dois",
        "󰱒 feito",
        "",
        "│ citação",
        "",
        "  a",
        "  b",
        "",
        "site (https://argvus.org)",
      ]
    );
  }

  #[test]
  fn styles_emphasis() {
    let lines = lines("**forte** e *leve*", Palette::PLAIN);
    let spans = &lines[0].spans;
    assert!(spans[0].style.add_modifier.contains(Modifier::BOLD));
    assert!(spans[2].style.add_modifier.contains(Modifier::ITALIC));
  }
}
