//! Task descriptions shown with their Markdown formatting.
//!
//! The core reads the Markdown into blocks; this module writes them as Pango
//! markup for a `gtk::Label`. Every piece of text is escaped, so a description
//! can never inject markup of its own, and only web and mail links become
//! links.

use argvus_todo_core::markdown::{self, Block, BlockKind, Inline};
use gtk::glib;
use gtk::prelude::*;

/// Lines of a description shown under a task in the board.
pub const BOARD_LINES: usize = 4;

/// A wrapping label for formatted descriptions. Its links open in the
/// default application.
pub fn label(class: &str) -> gtk::Label {
  let label = gtk::Label::builder()
    .xalign(0.0)
    .wrap(true)
    .wrap_mode(gtk::pango::WrapMode::WordChar)
    .use_markup(true)
    .css_classes([class])
    .build();
  label.set_focus_on_click(false);
  label
}

/// Shows `text` formatted in `label`, cut to `max_lines` lines when given; the
/// whole text, without formatting, becomes the tooltip.
pub fn show(label: &gtk::Label, text: &str, max_lines: Option<usize>) {
  let blocks = markdown::parse(text);
  let (shown, cut) = match max_lines {
    Some(lines) => markdown::preview(&blocks, lines),
    None => (blocks.clone(), false),
  };
  let mut markup = markup(&shown, max_lines.is_none());
  if cut {
    markup.push_str(" …");
  }
  label.set_markup(&markup);
  if let Some(lines) = max_lines {
    label.set_lines(i32::try_from(lines).unwrap_or(i32::MAX));
    label.set_ellipsize(gtk::pango::EllipsizeMode::End);
  }
  let plain = markdown::plain_text(&blocks);
  label.set_tooltip_text(max_lines.and(Some(plain.as_str())));
  label.update_property(&[gtk::accessible::Property::Label(&plain)]);
}

/// Pango markup of `blocks`, one block per line; `spaced` leaves an empty
/// line between blocks, except between items of the same list.
pub fn markup(blocks: &[Block], spaced: bool) -> String {
  let mut out = String::new();
  let mut previous: Option<&Block> = None;
  for block in blocks {
    if let Some(previous) = previous {
      out.push('\n');
      let in_list = |block: &Block| matches!(block.kind, BlockKind::ListItem { .. });
      if spaced && !(in_list(previous) && in_list(block)) {
        out.push('\n');
      }
    }
    out.push_str(&block_markup(block));
    previous = Some(block);
  }
  out
}

fn block_markup(block: &Block) -> String {
  let quote = if block.quote > 0 {
    format!("<span fgalpha=\"55%\">{}</span>", "▎ ".repeat(block.quote))
  } else {
    String::new()
  };
  let content: String = block.inlines.iter().map(inline_markup).collect();
  let body = match block.kind {
    BlockKind::Heading(1) => format!("<span weight=\"bold\" size=\"large\">{content}</span>"),
    BlockKind::Heading(_) => format!("<b>{content}</b>"),
    BlockKind::ListItem { depth, marker } => format!(
      "{}{}{content}",
      "    ".repeat(depth.saturating_sub(1)),
      escape(&markdown::marker_text(marker))
    ),
    BlockKind::Rule => "<span fgalpha=\"45%\">──────────</span>".to_owned(),
    BlockKind::Paragraph | BlockKind::Code => {
      format!("{}{content}", "    ".repeat(block.indent))
    }
  };
  if block.quote > 0 {
    format!("{quote}<i>{body}</i>")
  } else {
    body
  }
}

fn inline_markup(inline: &Inline) -> String {
  let mut text = escape(&inline.text);
  let style = inline.style;
  if style.code {
    text = format!("<tt>{text}</tt>");
  }
  if style.strike {
    text = format!("<s>{text}</s>");
  }
  if style.italic {
    text = format!("<i>{text}</i>");
  }
  if style.bold {
    text = format!("<b>{text}</b>");
  }
  match &inline.link {
    Some(target) if markdown::is_safe_link(target) => {
      format!("<a href=\"{}\">{text}</a>", escape(target.trim()))
    }
    _ => text,
  }
}

fn escape(text: &str) -> String {
  glib::markup_escape_text(text).to_string()
}

#[cfg(test)]
mod tests {
  use super::*;

  fn render(text: &str) -> String {
    markup(&markdown::parse(text), false)
  }

  #[test]
  fn formats_emphasis_code_and_lists() {
    assert_eq!(
      render("**negrito** e *itálico* com `x`"),
      "<b>negrito</b> e <i>itálico</i> com <tt>x</tt>"
    );
    assert_eq!(render("- um\n  - dois"), "• um\n    • dois");
    assert_eq!(render("- [x] feito"), "[x] feito");
  }

  #[test]
  fn escapes_text_so_it_cannot_inject_markup() {
    assert_eq!(
      render("<span color=\"red\">a & b</span>"),
      "&lt;span color=&quot;red&quot;&gt;a &amp; b&lt;/span&gt;"
    );
    assert_eq!(render("`<b>`"), "<tt>&lt;b&gt;</tt>");
  }

  #[test]
  fn links_only_to_web_and_mail() {
    assert_eq!(
      render("[site](https://argvus.org/?a=1&b=2)"),
      "<a href=\"https://argvus.org/?a=1&amp;b=2\">site</a>"
    );
    assert_eq!(render("[x](javascript:alert(1))"), "x");
  }

  #[test]
  fn spaced_markup_separates_blocks_but_not_list_items() {
    let blocks = markdown::parse("# T\n\ntexto\n\n- a\n- b");
    assert_eq!(
      markup(&blocks, true),
      "<span weight=\"bold\" size=\"large\">T</span>\n\ntexto\n\n• a\n• b"
    );
  }
}
