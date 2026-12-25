//! The main page: the projects on the left; on the right the open project,
//! with its counts, its progress and its sections in aligned columns.

use crate::app::{App, BoardRow, Pane, ProjectRow};
use crate::draw::panel;
use crate::field;
use crate::markdown::{self, Palette, checkbox_mark};
use crate::task_page::row_line;
use argvus_theme::Theme;
use argvus_todo_core::texts::Texts;
use argvus_todo_core::{Counts, ProjectView};
use argvus_tui::picker;
use argvus_tui::text::{display_width, ellipsize};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Margin, Rect};
use ratatui::style::{Color, Modifier, Style, Styled};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, HighlightSpacing, Paragraph, Row, Table, TableState, Wrap};

/// Before the text of the search bar: the key that goes to it.
const SEARCH_MARK: &str = "/ ";
/// Marks the selected row of a list.
const CURSOR: &str = "› ";
const CURSOR_WIDTH: u16 = 2;
/// Cells between the columns of a table.
const COLUMN_GAP: u16 = 2;
/// Cells between two counts on the same line.
const COUNT_GAP: &str = "   ";
/// Narrowest column of counts: four digits.
const MIN_COUNT_WIDTH: usize = 4;
/// Room the names keep before the titles of the count columns shrink to icons.
const MIN_PROJECT_NAME_WIDTH: u16 = 12;
const MIN_SECTION_NAME_WIDTH: u16 = 24;
/// Below this height the board keeps only its title and the sections.
const FULL_BOARD_HEIGHT: u16 = 14;
/// From this height on, blank rows separate the progress, the search bar and
/// the sections.
const SPACIOUS_BOARD_HEIGHT: u16 = 20;
const MAX_BAR_SEGMENTS: usize = 26;
/// A square two cells wide; its last quarter of a cell is the gap to the next.
const BAR_SEGMENT: &str = "█▊";
const BAR_SEGMENT_WIDTH: usize = 2;

/// Width of the project list inside a page `width` cells wide.
pub(crate) fn sidebar_width(width: u16) -> u16 {
  (width / 4).clamp(20, 32)
}

/// Draws the page; the column between the panes is left for the frame.
pub(crate) fn draw(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let [projects, _, board] = Layout::horizontal([
    Constraint::Length(sidebar_width(area.width)),
    Constraint::Length(1),
    Constraint::Fill(1),
  ])
  .areas(area);
  draw_projects(frame, projects, app, theme);
  draw_board(frame, board, app, theme);
}

/// `Pending 2   Completed 25   Total 27`, each number in the color of its
/// state. The labels take the same color unless `label` gives one. The counts
/// that do not fit in `width` are left out, the last ones first.
pub(crate) fn counts_line(
  texts: &Texts,
  theme: &Theme,
  counts: Counts,
  label: Option<Color>,
  width: usize,
) -> Line<'static> {
  let mut spans = Vec::new();
  let mut used = 0;
  for (key, count, color) in [
    ("counts.pending_label", counts.pending, theme.warning),
    ("counts.completed_label", counts.completed, theme.success),
    ("counts.total_label", counts.total(), theme.foreground),
  ] {
    let name = format!("{} ", texts.tr(key));
    let number = count.to_string();
    let gap = if spans.is_empty() { "" } else { COUNT_GAP };
    used += gap.len() + display_width(&name) + number.len();
    if used > width {
      break;
    }
    let color = if count == 0 { theme.muted } else { color };
    spans.extend([
      Span::raw(gap),
      Span::styled(name, Style::new().fg(label.unwrap_or(color))),
      Span::styled(number, Style::new().fg(color).add_modifier(Modifier::BOLD)),
    ]);
  }
  Line::from(spans)
}

fn progress_line(texts: &Texts, theme: &Theme, counts: Counts, width: usize) -> Line<'static> {
  let label = progress_label(texts, counts);
  let room = width.saturating_sub(display_width(&label) + 2);
  let length = (room / BAR_SEGMENT_WIDTH).min(MAX_BAR_SEGMENTS);
  let done = counts.progress(length).min(length);
  Line::from(vec![
    Span::styled(BAR_SEGMENT.repeat(done), Style::new().fg(theme.accent)),
    Span::styled(
      BAR_SEGMENT.repeat(length - done),
      Style::new().fg(theme.border),
    ),
    Span::raw(format!("  {label}")),
  ])
}

fn progress_label(texts: &Texts, counts: Counts) -> String {
  texts.tr_args(
    "counts.progress",
    [("percent", counts.percent_complete().to_string())],
  )
}

/// The columns of counts at the right of a table.
struct CountColumns<const N: usize> {
  titles: [String; N],
  /// The last column includes one cell of margin.
  widths: [u16; N],
  /// Room left for the names.
  name_width: u16,
}

impl<const N: usize> CountColumns<N> {
  /// Columns titled `labels`, or `icons` when the labels would leave the names
  /// with less than `min_name` cells.
  fn new(width: u16, labels: [String; N], icons: [&str; N], min_name: u16) -> Self {
    let columns = Self::titled(width, labels);
    if columns.name_width >= min_name {
      return columns;
    }
    Self::titled(width, icons.map(str::to_owned))
  }

  fn titled(width: u16, titles: [String; N]) -> Self {
    let mut widths = titles
      .each_ref()
      .map(|title| u16::try_from(display_width(title).max(MIN_COUNT_WIDTH)).unwrap_or(u16::MAX));
    if let Some(last) = widths.last_mut() {
      *last = last.saturating_add(1);
    }
    let taken = widths.iter().fold(CURSOR_WIDTH, |taken, width| {
      taken.saturating_add(*width).saturating_add(COLUMN_GAP)
    });
    Self {
      titles,
      widths,
      name_width: width.saturating_sub(taken),
    }
  }

  fn header(&self, name: &str, theme: &Theme) -> Row<'static> {
    let name = ellipsize(name, usize::from(self.name_width));
    let last = N.saturating_sub(1);
    let titles = self
      .titles
      .iter()
      .enumerate()
      .map(|(index, title)| Cell::from(right_aligned(title.clone(), index == last)));
    Row::new([Cell::from(name)].into_iter().chain(titles)).style(Style::new().fg(theme.muted))
  }

  /// The cells of `counts`, each in its color; zeros are dimmed.
  fn cells(&self, counts: [(usize, Color); N], theme: &Theme) -> [Cell<'static>; N] {
    let mut index = 0;
    counts.map(|(count, color)| {
      index += 1;
      let style = if count == 0 {
        Style::new().fg(theme.muted)
      } else {
        Style::new().fg(color).add_modifier(Modifier::BOLD)
      };
      Cell::from(right_aligned(count.to_string(), index == N).style(style))
    })
  }

  fn constraints(&self) -> Vec<Constraint> {
    [Constraint::Fill(1)]
      .into_iter()
      .chain(self.widths.iter().map(|width| Constraint::Length(*width)))
      .collect()
  }
}

fn right_aligned(text: String, is_last: bool) -> Line<'static> {
  let margin = if is_last { " " } else { "" };
  Line::from(format!("{text}{margin}")).right_aligned()
}

/// The rows of a pane, under the titles of their columns.
struct PaneTable<'a, const N: usize> {
  columns: &'a CountColumns<N>,
  /// Title of the column of names.
  name_title: String,
  rows: Vec<Row<'static>>,
  selected: Option<usize>,
  focused: bool,
  /// Whether a rule separates the titles from the rows.
  has_rule: bool,
}

fn draw_table<const N: usize>(
  frame: &mut Frame,
  area: Rect,
  theme: &Theme,
  table: PaneTable<'_, N>,
) {
  let PaneTable {
    columns,
    name_title,
    mut rows,
    selected,
    focused,
    has_rule,
  } = table;
  // The pane with the keyboard fills its selected row; in the other pane the
  // row only takes the accent color and its counts keep theirs.
  if !focused && let Some(index) = selected.filter(|index| *index < rows.len()) {
    let row = std::mem::take(&mut rows[index]);
    // Patched, so the row keeps the background of its band.
    let style = Styled::style(&row).patch(picker::accent(theme));
    rows[index] = row.style(style);
  }
  let highlight = if focused {
    picker::selected(theme)
  } else {
    Style::new()
  };
  let table = Table::new(rows, columns.constraints())
    .header(
      columns
        .header(&name_title, theme)
        .bottom_margin(u16::from(has_rule)),
    )
    .column_spacing(COLUMN_GAP)
    .highlight_symbol(CURSOR)
    .highlight_spacing(HighlightSpacing::Always)
    .row_highlight_style(highlight);
  let mut state = TableState::default().with_selected(selected);
  frame.render_stateful_widget(table, area, &mut state);
  if has_rule && area.height > 1 {
    frame.render_widget(
      Paragraph::new("─".repeat(usize::from(area.width))).style(Style::new().fg(theme.border)),
      Rect {
        y: area.y + 1,
        height: 1,
        ..area
      },
    );
  }
}

fn draw_projects(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let texts = &app.texts;
  let focused = app.is_pane_focused(Pane::Projects);
  let block = panel(theme, texts.tr("project.list"), focused);
  let inner = block.inner(area);
  frame.render_widget(block, area);
  let columns = CountColumns::new(
    inner.width,
    [texts.tr("counts.pending_label")],
    [checkbox_mark(false)],
    MIN_PROJECT_NAME_WIDTH,
  );
  let rows = app
    .project_rows()
    .into_iter()
    .map(|row| match row {
      ProjectRow::Project(id) => {
        let summary = app.projects.iter().find(|summary| summary.project.id == id);
        let (name, pending) = summary.map_or(("", 0), |summary| {
          (summary.project.name.as_str(), summary.counts.pending)
        });
        let name = ellipsize(name, usize::from(columns.name_width));
        let counts = columns.cells([(pending, theme.warning)], theme);
        Row::new([Cell::from(name)].into_iter().chain(counts))
      }
      ProjectRow::New => Row::new([Cell::from(Line::styled(
        ellipsize(
          &format!("+ {}", texts.tr("project.new")),
          usize::from(inner.width.saturating_sub(CURSOR_WIDTH)),
        ),
        Style::new().fg(theme.accent),
      ))
      .column_span(2)]),
    })
    .collect();
  draw_table(
    frame,
    inner,
    theme,
    PaneTable {
      columns: &columns,
      name_title: texts.tr("project.column"),
      rows,
      selected: Some(app.project_index()),
      focused,
      has_rule: area.height >= FULL_BOARD_HEIGHT,
    },
  );
}

fn draw_board(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let texts = &app.texts;
  let focused = app.is_pane_focused(Pane::Board);
  let Some(view) = &app.view else {
    let hint = if app.projects.is_empty() {
      texts.tr("project.empty")
    } else {
      texts.tr("project.none_selected")
    };
    let block = panel(theme, texts.tr("app.title"), focused);
    let inner = block.inner(area).inner(Margin::new(1, 0));
    frame.render_widget(block, area);
    frame.render_widget(
      Paragraph::new(hint)
        .style(Style::new().fg(theme.muted))
        .wrap(Wrap { trim: true }),
      inner,
    );
    return;
  };
  let is_full = area.height >= FULL_BOARD_HEIGHT;
  let sections = if is_full {
    draw_summary(frame, area, app, view, theme)
  } else {
    // The progress moves to the title.
    let progress = format!(" · {}%", view.counts().percent_complete());
    let room = usize::from(area.width).saturating_sub(display_width(&progress) + 3);
    let title = format!("{}{progress}", ellipsize(&view.project.name, room));
    let block = panel(theme, title, focused);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if app.can_search() {
      let [search, sections] =
        Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).areas(inner);
      draw_search(frame, search, app, theme);
      sections
    } else {
      inner
    }
  };
  if view.sections.is_empty() {
    let add_section = if focused {
      picker::selected(theme)
    } else {
      picker::accent(theme)
    };
    frame.render_widget(
      Paragraph::new(vec![
        Line::styled(texts.tr("section.empty"), Style::new().fg(theme.muted)),
        Line::from(""),
        Line::styled(format!("+ {}", texts.tr("section.new")), add_section),
      ])
      .wrap(Wrap { trim: true }),
      sections.inner(Margin::new(1, 0)),
    );
    return;
  }
  let board_rows = app.board_rows();
  if board_rows.is_empty() {
    let query = app.search.field.text();
    frame.render_widget(
      Paragraph::new(texts.tr_args("search.no_results", [("query", query.trim().to_owned())]))
        .style(Style::new().fg(theme.muted))
        .wrap(Wrap { trim: true }),
      sections.inner(Margin::new(CURSOR_WIDTH, u16::from(is_full))),
    );
    return;
  }
  let columns = CountColumns::new(
    sections.width,
    [
      texts.tr("counts.pending_label"),
      texts.tr("counts.completed_label"),
    ],
    [checkbox_mark(false), checkbox_mark(true)],
    MIN_SECTION_NAME_WIDTH,
  );
  // A section and its tasks share a band, so an open section reads as a group.
  let mut has_band = true;
  let width = usize::from(sections.width.saturating_sub(CURSOR_WIDTH));
  let rows = board_rows
    .into_iter()
    .map(|row| {
      if matches!(row, BoardRow::Section(_) | BoardRow::AddSection) {
        has_band = !has_band;
      }
      let band = if has_band {
        Style::new().bg(theme.surface)
      } else {
        Style::new()
      };
      board_row(app, view, row, &columns, theme, width).style(band)
    })
    .collect();
  draw_table(
    frame,
    sections,
    theme,
    PaneTable {
      columns: &columns,
      name_title: texts.tr("section.column"),
      rows,
      selected: app.board_index(),
      focused,
      has_rule: is_full,
    },
  );
}

/// The search bar: its text, or what it searches while it is empty.
fn draw_search(frame: &mut Frame, area: Rect, app: &App, theme: &Theme) {
  let focused = app.is_search_focused();
  let [mark, input] =
    Layout::horizontal([Constraint::Length(CURSOR_WIDTH), Constraint::Fill(1)]).areas(area);
  let mark_style = if focused || app.is_searching() {
    picker::accent(theme)
  } else {
    Style::new().fg(theme.muted)
  };
  frame.render_widget(Paragraph::new(SEARCH_MARK).style(mark_style), mark);
  let field = &app.search.field;
  let text = field.chars();
  if text.is_empty() {
    let width = usize::from(input.width);
    frame.render_widget(
      Paragraph::new(ellipsize(&app.texts.tr("search.placeholder"), width))
        .style(Style::new().fg(theme.muted)),
      input,
    );
  }
  let cursor = field.cursor();
  let start = field::scrolled_start(text, 0, cursor, usize::from(input.width.max(1)));
  let selection = field.selection().filter(|_| focused);
  if !text.is_empty() {
    frame.render_widget(
      Paragraph::new(row_line(text, start..text.len(), selection.as_ref(), theme)),
      input,
    );
  }
  if focused {
    let column = u16::try_from(field::cells(&text[start..cursor])).unwrap_or(u16::MAX);
    frame.set_cursor_position((input.x.saturating_add(column), input.y));
  }
}

/// Draws the title, the counts and the progress of the project, then the
/// search bar and the title of the sections. Returns the area left for them.
fn draw_summary(
  frame: &mut Frame,
  area: Rect,
  app: &App,
  view: &ProjectView,
  theme: &Theme,
) -> Rect {
  let focused = app.is_pane_focused(Pane::Board);
  let gap = u16::from(area.height >= SPACIOUS_BOARD_HEIGHT);
  let search_height = u16::from(app.can_search());
  let [title, counts_area, bar, _, search, _, sections] = Layout::vertical([
    Constraint::Length(1),
    Constraint::Length(1),
    Constraint::Length(1),
    Constraint::Length(gap),
    Constraint::Length(search_height),
    Constraint::Length(gap * search_height),
    Constraint::Fill(1),
  ])
  .areas(area);
  let name = ellipsize(
    &view.project.name,
    usize::from(area.width.saturating_sub(3)),
  );
  frame.render_widget(panel(theme, name, focused), title);
  let counts = view.counts();
  let margin = Margin::new(1, 0);
  let width = usize::from(area.width.saturating_sub(2));
  frame.render_widget(
    counts_line(&app.texts, theme, counts, Some(theme.muted), width),
    counts_area.inner(margin),
  );
  frame.render_widget(
    progress_line(&app.texts, theme, counts, width),
    bar.inner(margin),
  );
  if app.can_search() {
    draw_search(frame, search, app, theme);
  }
  let block = panel(theme, app.texts.tr("section.list"), focused);
  let inner = block.inner(sections);
  frame.render_widget(block, sections);
  inner
}

/// A row of the board, `width` cells wide. Only sections have counts; the
/// other rows use the whole width.
fn board_row(
  app: &App,
  view: &ProjectView,
  row: BoardRow,
  columns: &CountColumns<2>,
  theme: &Theme,
  width: usize,
) -> Row<'static> {
  let texts = &app.texts;
  let muted = Style::new().fg(theme.muted);
  let accent = Style::new().fg(theme.accent);
  let fit = |text: &str, used: usize| ellipsize(text, width.saturating_sub(used));
  let lines = match row {
    BoardRow::Section(id) => {
      let Some(section) = view.section(id) else {
        return Row::default();
      };
      let arrow = if section.section.collapsed && !app.is_searching() {
        "▸ "
      } else {
        "▾ "
      };
      let name_width = usize::from(columns.name_width).saturating_sub(display_width(arrow));
      let name = Line::from(vec![
        Span::styled(arrow, accent),
        Span::styled(
          ellipsize(&section.section.name, name_width),
          Style::new().add_modifier(Modifier::BOLD),
        ),
      ]);
      let counts = columns.cells(
        [
          (section.active.len(), theme.warning),
          (section.completed.len(), theme.success),
        ],
        theme,
      );
      return Row::new([Cell::from(name)].into_iter().chain(counts));
    }
    BoardRow::Task(id) => {
      let task = view.task(id);
      let title = task.map_or("", |task| task.title.as_str());
      let mut lines = vec![Line::raw(format!(
        "  {} {}",
        checkbox_mark(false),
        fit(title, 6)
      ))];
      // The first line of the description, plain, as the window shows it
      // under the title.
      if let Some(excerpt) = task
        .and_then(|task| task.description.as_deref())
        .and_then(description_excerpt)
      {
        lines.push(Line::styled(format!("    {}", fit(&excerpt, 8)), muted));
      }
      lines
    }
    BoardRow::NoPending(_) => vec![Line::styled(
      format!("  {}", texts.tr("section.no_tasks")),
      muted.add_modifier(Modifier::ITALIC),
    )],
    BoardRow::AddTask(_) => vec![Line::styled(format!("  + {}", texts.tr("task.new")), muted)],
    BoardRow::Completed(id) => {
      let count = view
        .section(id)
        .map_or(0, |section| section.completed.len());
      let arrow = if app.is_completed_shown(id) {
        "▾"
      } else {
        "▸"
      };
      let label = texts.tr_args("completed.label", [("count", count.to_string())]);
      vec![Line::styled(format!("  {arrow} {label}"), muted)]
    }
    BoardRow::CompletedTask(id) => {
      let title = view.task(id).map_or("", |task| task.title.as_str());
      vec![Line::from(vec![
        Span::styled(
          format!("  {} ", checkbox_mark(true)),
          Style::new().fg(theme.success),
        ),
        Span::styled(fit(title, 6), muted.add_modifier(Modifier::CROSSED_OUT)),
      ])]
    }
    BoardRow::AddSection => vec![Line::styled(
      format!("+ {}", texts.tr("section.new")),
      accent,
    )],
  };
  let height = u16::try_from(lines.len()).unwrap_or(1);
  Row::new([Cell::from(lines).column_span(3)]).height(height)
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

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn long_titles_shrink_to_icons_when_names_have_no_room() {
    let titles = |width| {
      CountColumns::new(width, ["Pending".to_owned()], ["o"], MIN_PROJECT_NAME_WIDTH).titles
    };
    assert_eq!(titles(24), ["Pending"]);
    assert_eq!(titles(20), ["o"]);
  }
}
