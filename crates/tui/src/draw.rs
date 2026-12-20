//! Rendering of the TUI. Reads the `App` state only; no I/O happens here.

use crate::app::{App, BackupRow, BoardRow, Overlay, Page, Pane, ProjectRow, SettingsRow};
use crate::hints;
use crate::markdown::{self, Palette, checkbox_mark};
use argvus_theme::Theme;
use argvus_todo_core::config::Interface;
use argvus_todo_core::prompts;
use argvus_tui::chrome::{centered, draw_help, draw_live_header, draw_too_small};
use argvus_tui::confirm::{ConfirmDialog, draw_confirm};
use argvus_tui::{picker, screen};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
  Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap,
};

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
  let inner = if app.page == Page::Task && app.task_form.is_some() {
    area.inner(Margin::new(1, 0))
  } else {
    screen::draw_frame(frame, area, theme).inner(Margin::new(1, 0))
  };
  let footer_hints = hints::footer(app);
  let footer_labels: Vec<(&str, &str)> = footer_hints
    .iter()
    .map(|(key, label)| (*key, label.as_str()))
    .collect();
  let footer_height = footer_height(&footer_labels, inner.width);
  let status_height = app.status.as_ref().map_or(0, |status| {
    u16::try_from(status.text.lines().count())
      .unwrap_or(1)
      .clamp(1, 3)
  });
  let [header, body, status_area, footer_area] = Layout::vertical([
    Constraint::Length(2),
    Constraint::Fill(1),
    Constraint::Length(status_height),
    Constraint::Length(footer_height),
  ])
  .areas(inner);

  let totals = prompts::counts(&app.texts, app.totals);
  draw_live_header(
    frame,
    header,
    theme,
    &app.texts.tr("app.title"),
    Some(&totals),
  );
  match (app.page, &app.task_form) {
    (Page::Task, Some(form)) => {
      // Keep the editor at column zero for copying text without a margin.
      let wide = Rect {
        x: area.x,
        width: area.width,
        ..body
      };
      crate::task_page::draw(frame, wide, app, form, theme);
    }
    (Page::Main | Page::Task, _) => draw_main(frame, body, app, theme),
    (Page::Backups, _) => draw_backups(frame, body, app, theme),
    (Page::Settings, _) => draw_settings(frame, body, app, theme),
  }
  if let Some(status) = &app.status {
    let color = if status.is_error {
      theme.error
    } else {
      theme.success
    };
    frame.render_widget(
      Paragraph::new(status.text.as_str())
        .style(Style::new().fg(color))
        .wrap(Wrap { trim: true }),
      status_area,
    );
  }
  picker::footer(frame, footer_area, theme, &footer_labels);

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

/// Lines the footer needs once its hints wrap to `width`.
fn footer_height(hints: &[(&str, &str)], width: u16) -> u16 {
  let total: usize = hints
    .iter()
    .map(|(key, label)| {
      argvus_tui::text::display_width(key) + argvus_tui::text::display_width(label) + 5
    })
    .sum();
  let lines = total.div_ceil(usize::from(width.max(1))).clamp(1, 3);
  u16::try_from(lines).unwrap_or(1) + 1
}

pub(crate) fn panel<'a>(theme: &Theme, title: String, focused: bool) -> Block<'a> {
  let border = if focused {
    theme.border_active
  } else {
    theme.border
  };
  Block::new()
    .borders(Borders::TOP)
    .border_style(Style::new().fg(border))
    .title(Span::styled(format!(" {title} "), Style::new().bold()))
}

/// The selected row's style: the shared selection when the list has the
/// keyboard, the accent color otherwise.
fn highlight(theme: &Theme, focused: bool) -> Style {
  if focused {
    picker::selected(theme)
  } else {
    picker::accent(theme)
  }
}

fn draw_main(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let sidebar = (area.width / 3).clamp(22, 36);
  let [projects_area, divider, board_area] = Layout::horizontal([
    Constraint::Length(sidebar),
    Constraint::Length(1),
    Constraint::Fill(1),
  ])
  .areas(area);
  frame.render_widget(
    Block::new()
      .borders(Borders::LEFT)
      .border_style(Style::new().fg(theme.border)),
    divider,
  );
  draw_projects(frame, projects_area, app, theme);
  draw_board(frame, board_area, app, theme);
}

fn draw_projects(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let focused = app.focus == Pane::Projects;
  let width = usize::from(area.width.saturating_sub(6));
  let items: Vec<ListItem> = app
    .project_rows()
    .into_iter()
    .map(|row| match row {
      ProjectRow::Project(id) => {
        let summary = app.projects.iter().find(|summary| summary.project.id == id);
        let (name, pending) = summary.map_or((String::new(), 0), |summary| {
          (summary.project.name.clone(), summary.counts.pending)
        });
        let count = pending.to_string();
        let name_width = width.saturating_sub(count.len() + 1);
        let name = argvus_tui::text::ellipsize(&name, name_width);
        let padding = name_width.saturating_sub(argvus_tui::text::display_width(&name));
        ListItem::new(Line::from(vec![
          Span::raw(format!("{name}{} ", " ".repeat(padding))),
          Span::styled(count, Style::new().fg(theme.muted)),
        ]))
      }
      ProjectRow::New => ListItem::new(Line::styled(
        format!("+ {}", app.texts.tr("project.new")),
        Style::new().fg(theme.accent),
      )),
    })
    .collect();
  let list = List::new(items)
    .block(panel(theme, app.texts.tr("project.list"), focused))
    .highlight_style(highlight(theme, focused))
    .highlight_symbol("› ");
  let mut state = ListState::default().with_selected(Some(app.project_index()));
  frame.render_stateful_widget(list, area, &mut state);
}

fn draw_board(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let focused = app.focus == Pane::Board;
  let Some(view) = &app.view else {
    let hint = if app.projects.is_empty() {
      app.texts.tr("project.empty")
    } else {
      app.texts.tr("project.none_selected")
    };
    frame.render_widget(
      Paragraph::new(hint)
        .style(Style::new().fg(theme.muted))
        .wrap(Wrap { trim: true })
        .block(panel(theme, app.texts.tr("app.title"), focused)),
      area,
    );
    return;
  };
  let block = panel(theme, view.project.name.clone(), focused);
  let inner = block.inner(area);
  frame.render_widget(block, area);
  let [counts_area, rows_area] =
    Layout::vertical([Constraint::Length(2), Constraint::Fill(1)]).areas(inner);
  frame.render_widget(
    Paragraph::new(prompts::counts(&app.texts, view.counts())).style(Style::new().fg(theme.muted)),
    counts_area,
  );
  if view.sections.is_empty() {
    frame.render_widget(
      Paragraph::new(vec![
        Line::styled(app.texts.tr("section.empty"), Style::new().fg(theme.muted)),
        Line::from(""),
        Line::styled(
          format!("+ {}", app.texts.tr("section.new")),
          highlight(theme, focused),
        ),
      ])
      .wrap(Wrap { trim: true }),
      rows_area,
    );
    return;
  }
  let width = usize::from(rows_area.width.saturating_sub(2));
  let items: Vec<ListItem> = app
    .board_rows()
    .into_iter()
    .map(|row| board_item(app, row, theme, width))
    .collect();
  let list = List::new(items)
    .highlight_style(highlight(theme, focused))
    .highlight_symbol("› ");
  let mut state = ListState::default().with_selected(app.board_index());
  frame.render_stateful_widget(list, rows_area, &mut state);
}

fn board_item<'a>(app: &App, row: BoardRow, theme: &Theme, width: usize) -> ListItem<'a> {
  let Some(view) = &app.view else {
    return ListItem::new("");
  };
  let muted = Style::new().fg(theme.muted);
  let fit = |text: &str, used: usize| argvus_tui::text::ellipsize(text, width.saturating_sub(used));
  match row {
    BoardRow::Section(id) => {
      let section = view.section(id);
      let name = section.map_or(String::new(), |section| section.section.name.clone());
      let (pending, completed) = section.map_or((0, 0), |section| {
        (section.active.len(), section.completed.len())
      });
      let counts = app.texts.tr_args(
        "counts.section",
        [
          ("pending", pending.to_string()),
          ("completed", completed.to_string()),
        ],
      );
      let arrow = if section.is_some_and(|section| section.section.collapsed) {
        "▸ "
      } else {
        "▾ "
      };
      let name = fit(&name, 4);
      let used = argvus_tui::text::display_width(&name) + 6;
      ListItem::new(Line::from(vec![
        Span::styled(arrow, Style::new().fg(theme.accent)),
        Span::styled(
          name,
          Style::new().fg(theme.accent).add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!("  {}", fit(&counts, used)), muted),
      ]))
    }
    BoardRow::Task(id) => {
      let task = view.task(id);
      let title = task.map_or(String::new(), |task| task.title.clone());
      let mut lines = vec![Line::raw(format!(
        "  {} {}",
        checkbox_mark(false),
        fit(&title, 6)
      ))];
      // The first line of the description, plain, as the window shows it
      // under the title.
      if let Some(excerpt) = task
        .and_then(|task| task.description.as_deref())
        .and_then(description_excerpt)
      {
        lines.push(Line::styled(format!("    {}", fit(&excerpt, 8)), muted));
      }
      ListItem::new(lines)
    }
    BoardRow::NoPending(_) => ListItem::new(Line::styled(
      format!("  {}", app.texts.tr("section.no_tasks")),
      muted.add_modifier(Modifier::ITALIC),
    )),
    BoardRow::AddTask(_) => ListItem::new(Line::styled(
      format!("  + {}", app.texts.tr("task.new")),
      muted,
    )),
    BoardRow::Completed(id) => {
      let count = view
        .section(id)
        .map_or(0, |section| section.completed.len());
      let arrow = if app.is_completed_shown(id) {
        "▾"
      } else {
        "▸"
      };
      ListItem::new(Line::styled(
        format!(
          "  {arrow} {}",
          app
            .texts
            .tr_args("completed.label", [("count", count.to_string())])
        ),
        muted,
      ))
    }
    BoardRow::CompletedTask(id) => {
      let title = view
        .task(id)
        .map_or(String::new(), |task| task.title.clone());
      ListItem::new(Line::from(vec![
        Span::styled(
          format!("  {} ", checkbox_mark(true)),
          Style::new().fg(theme.accent),
        ),
        Span::styled(fit(&title, 6), muted.add_modifier(Modifier::CROSSED_OUT)),
      ]))
    }
    BoardRow::AddSection => ListItem::new(Line::styled(
      format!("+ {}", app.texts.tr("section.new")),
      muted,
    )),
  }
}

/// The first line of a description with text, without its Markdown marks.
fn description_excerpt(description: &str) -> Option<String> {
  markdown::lines(description, Palette::PLAIN)
    .into_iter()
    .map(|line| {
      line
        .spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect::<String>()
    })
    .map(|text| text.trim().to_owned())
    .find(|text| !text.is_empty())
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
    info_area,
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
    info_area,
  );
}
