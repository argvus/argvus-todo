//! Markdown in task descriptions.
//!
//! A description is stored as the text the user typed; this module reads it as
//! CommonMark (with strikethrough and task lists) into a small, toolkit-neutral
//! model. The GTK window turns the blocks into Pango markup and the terminal
//! interface into styled lines, so both show the same formatting. Raw HTML is
//! kept as literal text: nothing in a description is interpreted as markup of
//! either toolkit.

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

/// The style of a run of text. Nested emphasis adds up.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Style {
  pub bold: bool,
  pub italic: bool,
  pub strike: bool,
  pub code: bool,
}

/// A run of text with one style, and the target when it is a link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inline {
  pub text: String,
  pub style: Style,
  pub link: Option<String>,
}

/// What a list item starts with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListMarker {
  Bullet,
  Number(u64),
  /// A task list item, `[x]` when checked.
  Task(bool),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
  Paragraph,
  /// Level 1 to 6.
  Heading(u8),
  /// `depth` counts from 1 for an item of a top-level list.
  ListItem {
    depth: usize,
    marker: ListMarker,
  },
  /// A fenced or indented code block; its text keeps the line breaks.
  Code,
  /// A thematic break (`---`).
  Rule,
}

/// One block of a description, shown on its own line or lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
  pub kind: BlockKind,
  /// How many block quotes contain the block.
  pub quote: usize,
  /// List depth of a paragraph that continues a list item, 0 otherwise.
  pub indent: usize,
  pub inlines: Vec<Inline>,
}

impl Block {
  fn new(kind: BlockKind, quote: usize, indent: usize) -> Self {
    Self {
      kind,
      quote,
      indent,
      inlines: Vec::new(),
    }
  }

  /// The text of the block without formatting.
  pub fn text(&self) -> String {
    self
      .inlines
      .iter()
      .map(|inline| inline.text.as_str())
      .collect()
  }

  /// How many lines the block takes, counting its line breaks.
  pub fn line_count(&self) -> usize {
    self.text().lines().count().max(1)
  }

  fn push(&mut self, text: &str, style: Style, link: Option<&String>) {
    if text.is_empty() {
      return;
    }
    if let Some(last) = self.inlines.last_mut()
      && last.style == style
      && last.link.as_ref() == link
    {
      last.text.push_str(text);
      return;
    }
    self.inlines.push(Inline {
      text: text.to_owned(),
      style,
      link: link.cloned(),
    });
  }
}

/// Reads a description into blocks.
pub fn parse(text: &str) -> Vec<Block> {
  let options = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
  let mut reader = Reader::default();
  for event in Parser::new_ext(text, options) {
    reader.event(event);
  }
  reader.blocks
}

/// The first blocks of `blocks` that fit in `max_lines` lines; the last one is
/// cut at a line break when needed. The flag is `true` when something was left
/// out.
pub fn preview(blocks: &[Block], max_lines: usize) -> (Vec<Block>, bool) {
  let mut shown = Vec::new();
  let mut left = max_lines;
  for block in blocks {
    if left == 0 {
      return (shown, true);
    }
    let lines = block.line_count();
    if lines <= left {
      shown.push(block.clone());
      left -= lines;
      continue;
    }
    shown.push(first_lines(block, left));
    return (shown, true);
  }
  (shown, false)
}

/// The text of `blocks` without formatting, one block per line, with list
/// markers; for tooltips and screen readers.
pub fn plain_text(blocks: &[Block]) -> String {
  blocks
    .iter()
    .map(|block| {
      let prefix = match block.kind {
        BlockKind::ListItem { depth, marker } => {
          format!(
            "{}{}",
            "  ".repeat(depth.saturating_sub(1)),
            marker_text(marker)
          )
        }
        BlockKind::Rule => return "———".to_owned(),
        _ => "  ".repeat(block.indent),
      };
      format!("{prefix}{}", block.text())
    })
    .collect::<Vec<_>>()
    .join("\n")
}

/// The marker of a list item as text, followed by a space.
pub fn marker_text(marker: ListMarker) -> String {
  match marker {
    ListMarker::Bullet => "• ".to_owned(),
    ListMarker::Number(number) => format!("{number}. "),
    ListMarker::Task(true) => "[x] ".to_owned(),
    ListMarker::Task(false) => "[ ] ".to_owned(),
  }
}

/// Only `http`, `https` and `mailto` links are followed; any other target is
/// shown as plain text.
pub fn is_safe_link(target: &str) -> bool {
  let lower = target.trim().to_ascii_lowercase();
  ["http://", "https://", "mailto:"]
    .iter()
    .any(|scheme| lower.starts_with(scheme))
}

/// `block` cut after `lines` lines.
fn first_lines(block: &Block, lines: usize) -> Block {
  let mut cut = Block::new(block.kind, block.quote, block.indent);
  let mut left = lines;
  for inline in &block.inlines {
    let mut text = String::new();
    // Each piece ends with its line break, except the last one.
    for piece in inline.text.split_inclusive('\n') {
      if piece.ends_with('\n') {
        left -= 1;
        if left == 0 {
          text.push_str(piece.trim_end_matches('\n'));
          break;
        }
      }
      text.push_str(piece);
    }
    cut.push(&text, inline.style, inline.link.as_ref());
    if left == 0 {
      break;
    }
  }
  cut
}

#[derive(Default)]
struct Reader {
  blocks: Vec<Block>,
  /// Whether the last block still takes text.
  open: bool,
  quote: usize,
  /// The next number of each open list; `None` for a bullet list.
  lists: Vec<Option<u64>>,
  bold: usize,
  italic: usize,
  strike: usize,
  links: Vec<String>,
}

impl Reader {
  fn event(&mut self, event: Event<'_>) {
    match event {
      Event::Start(tag) => self.start(tag),
      Event::End(tag) => self.end(tag),
      Event::Text(text) | Event::Html(text) | Event::InlineHtml(text) => self.text(&text, false),
      Event::Code(text) => self.text(&text, true),
      Event::SoftBreak => self.text(" ", false),
      Event::HardBreak => self.text("\n", false),
      Event::Rule => {
        self.blocks.push(Block::new(BlockKind::Rule, self.quote, 0));
        self.open = false;
      }
      Event::TaskListMarker(checked) => {
        if let Some(Block {
          kind: BlockKind::ListItem { marker, .. },
          ..
        }) = self.blocks.last_mut()
        {
          *marker = ListMarker::Task(checked);
        }
      }
      Event::FootnoteReference(label) => self.text(&format!("[^{label}]"), false),
      Event::InlineMath(text) | Event::DisplayMath(text) => self.text(&text, true),
    }
  }

  fn start(&mut self, tag: Tag<'_>) {
    match tag {
      Tag::Paragraph => {
        // The first paragraph of a loose list item belongs to the item.
        let continues_item = self.open
          && self.blocks.last().is_some_and(|block| {
            matches!(block.kind, BlockKind::ListItem { .. }) && block.inlines.is_empty()
          });
        if !continues_item {
          self.open_block(BlockKind::Paragraph, self.lists.len());
        }
      }
      Tag::Heading { level, .. } => self.open_block(BlockKind::Heading(heading_level(level)), 0),
      Tag::BlockQuote(_) => self.quote += 1,
      Tag::CodeBlock(_) => self.open_block(BlockKind::Code, self.lists.len()),
      Tag::List(start) => self.lists.push(start),
      Tag::Item => {
        let marker = match self.lists.last_mut() {
          Some(Some(number)) => {
            let marker = ListMarker::Number(*number);
            *number += 1;
            marker
          }
          _ => ListMarker::Bullet,
        };
        let depth = self.lists.len();
        self.open_block(BlockKind::ListItem { depth, marker }, 0);
      }
      Tag::Emphasis => self.italic += 1,
      Tag::Strong => self.bold += 1,
      Tag::Strikethrough => self.strike += 1,
      Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => {
        self.links.push(dest_url.into_string());
      }
      _ => {}
    }
  }

  fn end(&mut self, tag: TagEnd) {
    match tag {
      TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::CodeBlock | TagEnd::Item => {
        if let Some(Block {
          kind: BlockKind::Code,
          inlines,
          ..
        }) = self.blocks.last_mut()
          && let Some(last) = inlines.last_mut()
        {
          // A code block ends with a line break that is not a line.
          let trimmed = last.text.trim_end_matches('\n').len();
          last.text.truncate(trimmed);
        }
        self.open = false;
      }
      TagEnd::BlockQuote(_) => self.quote = self.quote.saturating_sub(1),
      TagEnd::List(_) => {
        self.lists.pop();
        self.open = false;
      }
      TagEnd::Emphasis => self.italic = self.italic.saturating_sub(1),
      TagEnd::Strong => self.bold = self.bold.saturating_sub(1),
      TagEnd::Strikethrough => self.strike = self.strike.saturating_sub(1),
      TagEnd::Link | TagEnd::Image => {
        self.links.pop();
      }
      _ => {}
    }
  }

  fn open_block(&mut self, kind: BlockKind, indent: usize) {
    self.blocks.push(Block::new(kind, self.quote, indent));
    self.open = true;
  }

  fn text(&mut self, text: &str, code: bool) {
    if !self.open {
      self.open_block(BlockKind::Paragraph, self.lists.len());
    }
    let in_code_block = self
      .blocks
      .last()
      .is_some_and(|block| block.kind == BlockKind::Code);
    let style = Style {
      bold: self.bold > 0,
      italic: self.italic > 0,
      strike: self.strike > 0,
      code: code || in_code_block,
    };
    let link = self.links.last();
    if let Some(block) = self.blocks.last_mut() {
      block.push(text, style, link);
    }
  }
}

fn heading_level(level: HeadingLevel) -> u8 {
  match level {
    HeadingLevel::H1 => 1,
    HeadingLevel::H2 => 2,
    HeadingLevel::H3 => 3,
    HeadingLevel::H4 => 4,
    HeadingLevel::H5 => 5,
    HeadingLevel::H6 => 6,
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn kinds(blocks: &[Block]) -> Vec<BlockKind> {
    blocks.iter().map(|block| block.kind).collect()
  }

  #[test]
  fn reads_headings_paragraphs_and_emphasis() {
    let blocks = parse("# Plano\n\nTexto com **negrito**, *itálico*, ~~riscado~~ e `código`.");
    assert_eq!(
      kinds(&blocks),
      [BlockKind::Heading(1), BlockKind::Paragraph]
    );
    assert_eq!(blocks[0].text(), "Plano");
    let styles: Vec<(&str, Style)> = blocks[1]
      .inlines
      .iter()
      .map(|inline| (inline.text.as_str(), inline.style))
      .collect();
    assert!(styles.contains(&(
      "negrito",
      Style {
        bold: true,
        ..Style::default()
      }
    )));
    assert!(styles.contains(&(
      "itálico",
      Style {
        italic: true,
        ..Style::default()
      }
    )));
    assert!(styles.contains(&(
      "riscado",
      Style {
        strike: true,
        ..Style::default()
      }
    )));
    assert!(styles.contains(&(
      "código",
      Style {
        code: true,
        ..Style::default()
      }
    )));
  }

  #[test]
  fn reads_nested_numbered_and_task_lists() {
    let blocks =
      parse("- um\n- dois\n  - aninhado\n\n3. três\n4. quatro\n\n- [x] feito\n- [ ] falta");
    let markers: Vec<(usize, ListMarker, String)> = blocks
      .iter()
      .filter_map(|block| match block.kind {
        BlockKind::ListItem { depth, marker } => Some((depth, marker, block.text())),
        _ => None,
      })
      .collect();
    assert_eq!(
      markers,
      [
        (1, ListMarker::Bullet, "um".to_owned()),
        (1, ListMarker::Bullet, "dois".to_owned()),
        (2, ListMarker::Bullet, "aninhado".to_owned()),
        (1, ListMarker::Number(3), "três".to_owned()),
        (1, ListMarker::Number(4), "quatro".to_owned()),
        (1, ListMarker::Task(true), "feito".to_owned()),
        (1, ListMarker::Task(false), "falta".to_owned()),
      ]
    );
  }

  #[test]
  fn keeps_code_blocks_quotes_rules_and_links() {
    let blocks =
      parse("> citação\n\n```\nlinha 1\nlinha 2\n```\n\n---\n\n[site](https://argvus.org)");
    assert_eq!(
      kinds(&blocks),
      [
        BlockKind::Paragraph,
        BlockKind::Code,
        BlockKind::Rule,
        BlockKind::Paragraph
      ]
    );
    assert_eq!(blocks[0].quote, 1);
    assert_eq!(blocks[1].text(), "linha 1\nlinha 2");
    assert_eq!(blocks[1].line_count(), 2);
    assert_eq!(
      blocks[3].inlines[0].link.as_deref(),
      Some("https://argvus.org")
    );
  }

  #[test]
  fn raw_html_stays_literal_text() {
    let blocks = parse("<b>não</b> é markup");
    assert_eq!(plain_text(&blocks), "<b>não</b> é markup");
  }

  #[test]
  fn preview_cuts_at_the_line_limit() {
    let blocks = parse("um\n\ndois\n\n```\na\nb\nc\n```");
    let (shown, cut) = preview(&blocks, 3);
    assert!(cut);
    assert_eq!(plain_text(&shown), "um\ndois\na");
    let (all, cut) = preview(&blocks, 10);
    assert!(!cut);
    assert_eq!(all, blocks);
  }

  #[test]
  fn plain_text_shows_list_markers() {
    let blocks = parse("- a\n  - b\n1. c\n\n- [x] d");
    assert_eq!(plain_text(&blocks), "• a\n  • b\n1. c\n[x] d");
  }

  #[test]
  fn only_web_and_mail_links_are_safe() {
    assert!(is_safe_link("https://argvus.org"));
    assert!(is_safe_link("HTTP://example.com"));
    assert!(is_safe_link("mailto:alguem@example.com"));
    assert!(!is_safe_link("javascript:alert(1)"));
    assert!(!is_safe_link("file:///etc/passwd"));
    assert!(!is_safe_link("relativo"));
  }
}
