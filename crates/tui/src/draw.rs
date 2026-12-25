//! Rendering of the TUI. Reads the `App` state only; no I/O happens here.

use crate::app::{App, BackupRow, Overlay, Page, SettingsRow};
use crate::markdown::{self, Palette};
use crate::{board_page, hints};
use argvus_theme::Theme;
use argvus_todo_core::config::Interface;
use argvus_todo_core::prompts;
use argvus_tui::chrome::{centered, draw_help, draw_live_header, draw_too_small};
use argvus_tui::confirm::{ConfirmDialog, draw_confirm};
use argvus_tui::text::display_width;
use argvus_tui::{picker, screen};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
  Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap,
};

/// Most rows the key hints take.
const MAX_FOOTER_ROWS: usize = 3;
/// Hints that stay when not all of them fit: the last ones, such as Help and
/// Quit.
const KEPT_LAST_HINTS: usize = 2;
/// Terminal rows from which an empty row separates the rows of key hints.
/// Shorter terminals keep that space for the page.
const SPACED_FOOTER_ROWS: u16 = 28;

pub fn draw(frame: &mut Frame, app: &App, theme: &Theme) {
  // Filled again by the task page when it is drawn.
  if let Some(form) = &app.task_form {
    form.tails.borrow_mut().clear();
  }
  let area = frame.area();
  frame.render_widget(Block::new().bg(theme.background).fg(theme.foreground), area);
  if area.width < argvus_tui::MIN_WIDTH || area.height < argvus_tui::MIN_HEIGHT {
    draw_too_small(
      frame,
      area,
      theme,
      &app.texts.tr("tui.too_small"),
      &app.texts.tr("tui.minimum"),
      &app.texts.tr("tui.current"),
    );
    return;
  }
  match (app.page, &app.task_form) {
    (Page::Task, Some(form)) => {
      let body = draw_unframed(frame, area, app, theme);
      crate::task_page::draw(frame, body, app, form, theme);
    }
    (Page::Main | Page::Task, _) => {
      let divider = board_page::sidebar_width(area.width.saturating_sub(2));
      let body = draw_framed(frame, area, app, theme, Some(divider));
      board_page::draw(frame, body, app, theme);
    }
    (Page::Backups, _) => {
      let body = draw_framed(frame, area, app, theme, None);
      draw_backups(frame, body, app, theme);
    }
    (Page::Settings, _) => {
      let body = draw_framed(frame, area, app, theme, None);
      draw_settings(frame, body, app, theme);
    }
  }
  draw_overlay(frame, area, app, theme);
}

/// Draws the frame of a page, its header and its footer, with rules that join
/// the frame. `divider` is the column, inside the frame, of a vertical rule
/// between the two. Returns the area left for the page.
fn draw_framed(
  frame: &mut Frame,
  area: Rect,
  app: &App,
  theme: &Theme,
  divider: Option<u16>,
) -> Rect {
  let inner = screen::draw_frame(frame, area, theme);
  let content_width = inner.width.saturating_sub(2);
  let hints = hints::footer(app);
  let footer = footer_rows(&hints, usize::from(content_width));
  let gap = footer_gap(area);
  let [header, body, rule, status, footer_area] = Layout::vertical([
    Constraint::Length(2),
    Constraint::Fill(1),
    Constraint::Length(1),
    Constraint::Length(status_height(app)),
    Constraint::Length(rows_height(&footer, gap)),
  ])
  .areas(inner);
  draw_header(frame, header, app, theme);
  let header_rule = header.bottom().saturating_sub(1);
  for y in [header_rule, rule.y] {
    draw_joined_rule(frame, area, y, theme);
  }
  if let Some(divider) = divider {
    let x = inner.x.saturating_add(divider);
    let style = Style::new().fg(theme.border_active);
    let buffer = frame.buffer_mut();
    buffer.set_string(x, header_rule, "┬", style);
    for y in body.top()..body.bottom() {
      buffer.set_string(x, y, "│", style);
    }
    buffer.set_string(x, rule.y, "┴", style);
  }
  let margin = Margin::new(1, 0);
  draw_status(frame, status.inner(margin), app, theme);
  draw_footer(frame, footer_area.inner(margin), theme, &footer, gap);
  body
}

/// The header and the footer of the task editor, without a frame: its text
/// starts at column zero, for copying it without a margin. Returns the area
/// left for the editor, as wide as the screen.
fn draw_unframed(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) -> Rect {
  let inner = area.inner(Margin::new(1, 0));
  let hints = hints::footer(app);
  let footer = footer_rows(&hints, usize::from(inner.width));
  let gap = footer_gap(area);
  let [header, body, status, footer_area] = Layout::vertical([
    Constraint::Length(2),
    Constraint::Fill(1),
    Constraint::Length(status_height(app)),
    Constraint::Length(rows_height(&footer, gap)),
  ])
  .areas(inner);
  draw_header(frame, header, app, theme);
  draw_status(frame, status, app, theme);
  draw_footer(frame, footer_area, theme, &footer, gap);
  Rect {
    x: area.x,
    width: area.width,
    ..body
  }
}

/// A horizontal rule over row `y` that joins both sides of the frame.
fn draw_joined_rule(frame: &mut Frame, area: Rect, y: u16, theme: &Theme) {
  let rule = "─".repeat(usize::from(area.width.saturating_sub(2)));
  frame.buffer_mut().set_string(
    area.x,
    y,
    format!("├{rule}┤"),
    Style::new().fg(theme.border_active),
  );
}

/// The application's name and, at the right, the counts of every project.
fn draw_header(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let title = app.texts.tr("app.title");
  draw_live_header(frame, area, theme, &title, None);
  // The margins, the ARGVUS badge, the title and the gaps around it.
  let taken = display_width(&title) + 14;
  let room = usize::from(area.width).saturating_sub(taken);
  let counts = board_page::counts_line(&app.texts, theme, app.totals, None, room);
  frame.render_widget(
    counts.right_aligned(),
    Rect { height: 1, ..area }.inner(Margin::new(1, 0)),
  );
}

fn status_height(app: &App) -> u16 {
  app.status.as_ref().map_or(0, |status| {
    u16::try_from(status.text.lines().count())
      .unwrap_or(1)
      .clamp(1, 3)
  })
}

fn draw_status(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let Some(status) = &app.status else { return };
  let color = if status.is_error {
    theme.error
  } else {
    theme.success
  };
  frame.render_widget(
    Paragraph::new(status.text.as_str())
      .style(Style::new().fg(color))
      .wrap(Wrap { trim: true }),
    area,
  );
}

/// The hints in rows of at most `width` cells; a key and its label stay
/// together. Without room for all, the ones before the last go first: `?`
/// lists every key.
fn footer_rows<'a>(
  hints: &'a [(&'static str, String)],
  width: usize,
) -> Vec<Vec<(&'a str, &'a str)>> {
  let mut shown: Vec<(&str, &str)> = hints
    .iter()
    .map(|(key, label)| (*key, label.as_str()))
    .collect();
  loop {
    let rows = pack_hints(&shown, width);
    if rows.len() <= MAX_FOOTER_ROWS || shown.len() <= KEPT_LAST_HINTS {
      return rows;
    }
    shown.remove(shown.len() - KEPT_LAST_HINTS - 1);
  }
}

fn pack_hints<'a>(hints: &[(&'a str, &'a str)], width: usize) -> Vec<Vec<(&'a str, &'a str)>> {
  let mut rows: Vec<Vec<(&str, &str)>> = Vec::new();
  let mut used = 0;
  for &(key, label) in hints {
    // As `picker::footer` draws them: a padded key, a space, the label, and
    // two cells between hints.
    let hint_width = display_width(key) + display_width(label) + 3;
    match rows.last_mut() {
      Some(row) if used + 2 + hint_width <= width => {
        row.push((key, label));
        used += 2 + hint_width;
      }
      _ => {
        rows.push(vec![(key, label)]);
        used = hint_width;
      }
    }
  }
  rows
}

/// Empty rows between two rows of hints: without one, the backgrounds of the
/// keys touch and the rows read as a single block.
fn footer_gap(screen: Rect) -> u16 {
  u16::from(screen.height >= SPACED_FOOTER_ROWS)
}

fn rows_height(rows: &[Vec<(&str, &str)>], gap: u16) -> u16 {
  let rows = u16::try_from(rows.len()).unwrap_or(1).max(1);
  rows + (rows - 1) * gap
}

fn draw_footer(frame: &mut Frame, area: Rect, theme: &Theme, rows: &[Vec<(&str, &str)>], gap: u16) {
  let lines = (area.top()..area.bottom()).step_by(usize::from(gap) + 1);
  for (y, row) in lines.zip(rows) {
    // `picker::footer` trims the padding of the first key of a row: draw that
    // cell here and the rest after it.
    let padding = Rect {
      y,
      height: 1,
      width: 1,
      ..area
    };
    frame.render_widget(Block::new().bg(theme.surface), padding);
    let hints = Rect {
      x: area.x + 1,
      width: area.width.saturating_sub(1),
      ..padding
    };
    picker::footer(frame, hints, theme, row);
  }
}

/// The popup over the page, if any.
fn draw_overlay(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  match &app.overlay {
    Some(Overlay::Edit { editor, .. }) => {
      let hint = if editor.is_multiline() {
        app.texts.tr("tui.editor_hint_multi")
      } else {
        app.texts.tr("tui.editor_hint")
      };
      editor.draw(frame, area, theme, &format!(" {hint} "));
    }
    Some(Overlay::Confirm(confirmation)) => draw_confirm(
      frame,
      area,
      theme,
      ConfirmDialog {
        title: &confirmation.prompt.title,
        message: &confirmation.prompt.message,
        confirm: &confirmation.prompt.confirm,
        cancel: &app.texts.tr("confirm.cancel"),
        danger: confirmation.prompt.danger,
        deadline: None,
      },
      &confirmation.state,
    ),
    Some(Overlay::Help) => draw_help(
      frame,
      area,
      theme,
      &app.texts.tr("tui.help_title"),
      &hints::help_lines(&app.texts),
    ),
    Some(Overlay::Description { task, scroll }) => {
      draw_description(frame, area, app, theme, *task, *scroll);
    }
    None => {}
  }
}

/// The formatted description of `task` in a popup, from line `scroll`.
fn draw_description(
  frame: &mut Frame,
  area: Rect,
  app: &App,
  theme: &Theme,
  task: argvus_todo_core::TaskId,
  scroll: u16,
) {
  let Some(task) = app.view.as_ref().and_then(|view| view.task(task)) else {
    return;
  };
  let palette = Palette {
    accent: theme.accent,
    muted: theme.muted,
  };
  let lines = markdown::lines(task.description.as_deref().unwrap_or_default(), palette);
  let width = area.width.saturating_sub(8).clamp(40, 100);
  let wanted = u16::try_from(lines.len())
    .unwrap_or(u16::MAX)
    .saturating_add(2);
  let height = wanted.clamp(5, area.height.saturating_sub(4).max(5));
  let popup = centered(area, width, height);
  let texts = &app.texts;
  let keys = format!(
    " ↑↓ {} · Enter {} · Esc {} ",
    texts.tr("hint.scroll"),
    texts.tr("hint.edit"),
    texts.tr("hint.close")
  );
  frame.render_widget(Clear, popup);
  frame.render_widget(
    Paragraph::new(lines)
      .wrap(Wrap { trim: false })
      .scroll((scroll, 0))
      .style(Style::new().fg(theme.foreground).bg(theme.background))
      .block(
        Block::bordered()
          .border_type(BorderType::Rounded)
          .border_style(Style::new().fg(theme.border_active))
          .title(format!(
            " {} ",
            argvus_tui::text::ellipsize(&task.title, usize::from(width.saturating_sub(4)))
          ))
          .title_bottom(Line::from(keys).style(Style::new().fg(theme.muted))),
      ),
    popup,
  );
}

/// A titled part of a page: a rule after its title, brighter in the pane that
/// has the keyboard.
pub(crate) fn panel<'a>(theme: &Theme, title: String, focused: bool) -> Block<'a> {
  let border = if focused {
    theme.border_active
  } else {
    theme.border
  };
  Block::new()
    .borders(Borders::TOP)
    .border_style(Style::new().fg(border))
    .title(Span::styled(format!(" {title} "), picker::accent(theme)))
}

fn draw_backups(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let texts = &app.texts;
  let action = |label: &str, detail: &str| {
    ListItem::new(Line::from(vec![
      Span::styled(texts.tr(label), Style::new().bold()),
      Span::styled(
        format!("  {}", texts.tr(detail)),
        Style::new().fg(theme.muted),
      ),
    ]))
  };
  let rows = app.backup_rows();
  let mut items = Vec::new();
  for row in &rows {
    items.push(match row {
      BackupRow::Create => action("backup.create", "backup.create_detail"),
      BackupRow::ExportJson => action("export.json", "export.json_detail"),
      BackupRow::ExportJsonTo => action("export.json_to", "export.json_to_detail"),
      BackupRow::ImportJson => action("import.json", "import.json_detail"),
      BackupRow::RestoreFile => action("backup.restore_file", "backup.restore_file_detail"),
      BackupRow::Backup(index) => {
        let entry = &app.backups[*index];
        ListItem::new(Line::from(vec![
          Span::raw(entry.file_name.clone()),
          Span::styled(
            format!("  {}", prompts::backup_detail(texts, entry)),
            Style::new().fg(theme.muted),
          ),
        ]))
      }
    });
  }
  let title = format!(
    "{} · {}",
    texts.tr("backup.title"),
    texts.tr_args("backup.count", [("count", app.backups.len().to_string())])
  );
  let list = List::new(items)
    .block(panel(theme, title, true))
    .highlight_style(picker::selected(theme))
    .highlight_symbol("› ");
  let mut state = ListState::default().with_selected(Some(app.backup_cursor()));
  let [list_area, info_area] =
    Layout::vertical([Constraint::Fill(1), Constraint::Length(2)]).areas(area);
  frame.render_stateful_widget(list, list_area, &mut state);
  let info = if app.backups.is_empty() {
    texts.tr("backup.empty")
  } else {
    texts.tr("backup.restore_hint")
  };
  frame.render_widget(
    Paragraph::new(info)
      .style(Style::new().fg(theme.muted))
      .wrap(Wrap { trim: true }),
    info_area.inner(Margin::new(1, 0)),
  );
}

fn draw_settings(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let texts = &app.texts;
  let value = |text: String| Span::styled(format!("  {text}"), Style::new().fg(theme.accent));
  let items: Vec<ListItem> = SettingsRow::ALL
    .iter()
    .map(|row| match row {
      SettingsRow::Interface => ListItem::new(Line::from(vec![
        Span::styled(texts.tr("settings.interface"), Style::new().bold()),
        value(texts.tr(match app.config.interface {
          Interface::Gui => "settings.interface_gui",
          Interface::Tui => "settings.interface_tui",
        })),
        Span::styled(
          if app.config.shares_interface() {
            format!("  {}", texts.tr("settings.interface_shared"))
          } else {
            String::new()
          },
          Style::new().fg(theme.muted),
        ),
      ])),
      SettingsRow::ShowCompleted => ListItem::new(Line::from(vec![
        Span::styled(texts.tr("settings.show_completed"), Style::new().bold()),
        value(texts.tr(if app.config.show_completed {
          "settings.on"
        } else {
          "settings.off"
        })),
      ])),
    })
    .collect();
  let block = panel(theme, texts.tr("settings.title"), true);
  let inner = block.inner(area);
  frame.render_widget(block, area);
  let [list_area, info_area] =
    Layout::vertical([Constraint::Length(3), Constraint::Fill(1)]).areas(inner);
  let mut state = ListState::default().with_selected(Some(app.settings_cursor()));
  frame.render_stateful_widget(
    List::new(items)
      .highlight_style(picker::selected(theme))
      .highlight_symbol("› "),
    list_area,
    &mut state,
  );
  frame.render_widget(
    Paragraph::new(vec![
      Line::styled(texts.tr("settings.data"), Style::new().bold()),
      Line::styled(
        app.paths.root().display().to_string(),
        Style::new().fg(theme.link),
      ),
      Line::from(""),
      Line::styled(
        texts.tr("settings.portability"),
        Style::new().fg(theme.muted),
      ),
    ])
    .wrap(Wrap { trim: true }),
    info_area.inner(Margin::new(1, 0)),
  );
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn hints_that_do_not_fit_leave_the_last_ones() {
    let hints: Vec<(&'static str, String)> = ('a'..='l')
      .map(|label| ("k", label.to_string().repeat(10)))
      .collect();
    let rows = footer_rows(&hints, 30);
    assert_eq!(rows.len(), MAX_FOOTER_ROWS);
    let labels: Vec<&str> = rows.concat().iter().map(|(_, label)| *label).collect();
    assert_eq!(
      labels,
      ["a", "b", "c", "d", "k", "l"].map(|label| label.repeat(10))
    );
    assert_eq!(footer_rows(&hints, 500).len(), 1);
  }
}
