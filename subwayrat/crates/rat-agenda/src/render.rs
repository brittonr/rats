//! Rendering the agenda widget as a ratatui StatefulWidget.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, StatefulWidget, Widget};

use crate::state::{AgendaState, ViewMode};
use crate::types::{AgendaItem, Date};

const DAYS_PER_WEEK: u32 = 7;

// r[impl agenda_update.renderer_state]
// r[verify agenda_update.renderer_state.scenario]

/// Style for the agenda widget.
#[derive(Debug, Clone)]
pub struct AgendaStyle {
    pub day_header: Style,
    pub time_slot: Style,
    pub priority_a: Style,
    pub priority_b: Style,
    pub priority_c: Style,
    pub todo_style: Style,
    pub done_style: Style,
    pub tags: Style,
    pub today: Style,
    pub selected: Style,
    pub dimmed: Style,
    pub body: Style,
}

impl Default for AgendaStyle {
    fn default() -> Self {
        Self {
            day_header: Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
            time_slot: Style::default().fg(Color::DarkGray),
            priority_a: Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            priority_b: Style::default().fg(Color::Yellow),
            priority_c: Style::default().fg(Color::Green),
            todo_style: Style::default().fg(Color::Red),
            done_style: Style::default().fg(Color::Green),
            tags: Style::default().fg(Color::DarkGray),
            today: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
            selected: Style::default().bg(Color::Rgb(40, 40, 60)),
            dimmed: Style::default().fg(Color::DarkGray),
            body: Style::default(),
        }
    }
}

/// The agenda widget.
pub struct Agenda<'a> {
    style: AgendaStyle,
    block: Option<Block<'a>>,
}

impl<'a> Agenda<'a> {
    pub fn new(style: AgendaStyle) -> Self {
        Self { style, block: None }
    }

    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }
}

impl Agenda<'_> {
    /// Paints from shared references. The compatibility `StatefulWidget` impl
    /// delegates here; rendering writes nothing.
    pub fn render_ref(&self, area: Rect, buf: &mut Buffer, state: &AgendaState) {
        let inner = if let Some(block) = &self.block {
            let inner = block.inner(area);
            block.clone().render(area, buf);
            inner
        } else {
            area
        };

        if inner.width == 0 || inner.height == 0 {
            return;
        }

        match state.view_mode() {
            ViewMode::Day => {
                let offset = day_scroll_offset(state, inner.height);
                render_day_view(inner, buf, state, &self.style, offset);
            }
            ViewMode::Week => render_week_view(inner, buf, state, &self.style),
            ViewMode::Month => render_month_view(inner, buf, state, &self.style),
        }
    }
}

impl StatefulWidget for Agenda<'_> {
    type State = AgendaState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        self.render_ref(area, buf, state);
    }
}

/// Scroll offset (in items) that keeps the selected item inside the rows
/// below the day header, starting from the state's current offset.
///
/// The result belongs to one render pass; the model's offset is caller-owned
/// and is never written back from here.
fn day_scroll_offset(state: &AgendaState, area_height: u16) -> usize {
    let rows = usize::from(area_height.saturating_sub(1));
    let items = state.items_for_date(state.selected_date());
    let mut offset = state.scroll_offset.min(items.len().saturating_sub(rows));
    let selected = items
        .iter()
        .position(|item| state.selected_item() == Some(&item.id));
    if let Some(index) = selected {
        if index < offset {
            offset = index;
        } else if rows > 0 && index >= offset.saturating_add(rows) {
            offset = index.saturating_add(1).saturating_sub(rows);
        }
    }
    offset
}

fn render_day_view(
    area: Rect,
    buf: &mut Buffer,
    state: &AgendaState,
    style: &AgendaStyle,
    offset: usize,
) {
    let date = state.selected_date();
    let is_today = date == state.today();

    // Header
    let header_style = if is_today {
        style.today
    } else {
        style.day_header
    };
    let header = format!(
        "{} {} {} {}",
        date.weekday_name(),
        date.day(),
        date.month_name(),
        date.year()
    );
    let header_line = Line::from(Span::styled(header, header_style));
    buf.set_line(area.x, area.y, &header_line, area.width);

    // Items
    let items = state.items_for_date(date);
    let start_row = area.y + 1;
    for (index, item) in items.iter().skip(offset).enumerate() {
        let y = start_row + index as u16;
        if y >= area.y + area.height {
            break;
        }
        let is_selected = state.selected_item() == Some(&item.id);
        let line = render_item_line(item, style, area.width as usize);

        if is_selected {
            for x in area.x..area.x + area.width {
                buf[(x, y)].set_style(style.selected);
            }
        }
        buf.set_line(area.x, y, &line, area.width);
    }

    if items.is_empty() {
        let y = start_row;
        if y < area.y + area.height {
            let line = Line::from(Span::styled("  (no items)", style.dimmed));
            buf.set_line(area.x, y, &line, area.width);
        }
    }
}

fn render_week_view(area: Rect, buf: &mut Buffer, state: &AgendaState, style: &AgendaStyle) {
    let week_start = state
        .visible_range()
        .map(|range| range.start())
        .unwrap_or_else(|_| state.selected_date().week_start());
    let col_width = area.width / 7;
    if col_width < 4 {
        return;
    }

    for day_offset in 0..7u32 {
        let date = week_start.add_days(day_offset as i32);
        let x = area.x + (day_offset as u16) * col_width;
        let col_area = Rect::new(x, area.y, col_width, area.height);
        let is_today = date == state.today();
        let is_selected = date == state.selected_date();

        // Day header
        let header_style = if is_today {
            style.today
        } else if is_selected {
            style.day_header.add_modifier(Modifier::UNDERLINED)
        } else {
            style.day_header
        };
        let header = format!("{} {}", date.weekday_name(), date.day());
        buf.set_line(
            col_area.x,
            col_area.y,
            &Line::from(Span::styled(header, header_style)),
            col_width,
        );

        // Items for this day
        let items = state.items_for_date(date);
        for (i, item) in items.iter().enumerate() {
            let y = col_area.y + 1 + i as u16;
            if y >= col_area.y + col_area.height {
                break;
            }
            // Compact: just show time + truncated title
            let time_str = item.time_start.map(|t| t.to_string()).unwrap_or_default();
            // A column narrower than the time prefix leaves no room for a title.
            let title_max = (col_width as usize).saturating_sub(time_str.len() + 1);
            let title: String = item.title.chars().take(title_max).collect();
            let line = Line::from(vec![
                Span::styled(time_str, style.time_slot),
                Span::raw(" "),
                Span::styled(title, style.body),
            ]);
            buf.set_line(col_area.x, y, &line, col_width);
        }
    }
}

fn render_month_view(area: Rect, buf: &mut Buffer, state: &AgendaState, style: &AgendaStyle) {
    let first = state.selected_date().first_of_month();
    let dim = first.days_in_month();
    // Weekdays count from Monday = 0; the grid's first column is the model's week start.
    let week_start = u32::from(state.model().week_start().day());
    let column_of = |weekday: u32| (weekday + DAYS_PER_WEEK - week_start) % DAYS_PER_WEEK;
    let first_column = column_of(first.weekday());
    let col_width = area.width / 7;
    if col_width < 3 {
        return;
    }

    // Month/year header
    let header = format!("{} {}", first.month_name(), first.year());
    buf.set_line(
        area.x,
        area.y,
        &Line::from(Span::styled(header, style.day_header)),
        area.width,
    );

    // Day name headers
    let day_names = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
    if area.height > 1 {
        for column in 0..DAYS_PER_WEEK {
            let name = day_names[((column + week_start) % DAYS_PER_WEEK) as usize];
            let x = area.x + (column as u16) * col_width;
            buf.set_line(
                x,
                area.y + 1,
                &Line::from(Span::styled(name, style.day_header)),
                col_width,
            );
        }
    }

    // Day cells
    for day in 1..=dim {
        let date = Date::new(first.year(), first.month(), day)
            .expect("month grid iterates only valid days");
        let wd = date.weekday();
        let week_row = (first_column + day - 1) / DAYS_PER_WEEK;
        let x = area.x + (column_of(wd) as u16) * col_width;
        let y = area.y + 2 + week_row as u16;
        if y >= area.y + area.height {
            break;
        }

        let is_today = date == state.today();
        let is_selected = date == state.selected_date();
        let item_count = state.items_for_date(date).len();

        let cell_style = if is_today {
            style.today
        } else if is_selected {
            style.selected
        } else if wd >= 5 {
            style.dimmed
        } else {
            style.body
        };

        let label = if item_count > 0 {
            format!("{:2}({}) ", day, item_count)
        } else {
            format!("{:2}    ", day)
        };
        buf.set_line(
            x,
            y,
            &Line::from(Span::styled(label, cell_style)),
            col_width,
        );
    }
}

fn render_item_line(item: &AgendaItem, style: &AgendaStyle, _width: usize) -> Line<'static> {
    let mut spans: Vec<Span<'static>> = Vec::new();

    // Time
    if let Some(t) = &item.time_start {
        spans.push(Span::styled(format!("{t} "), style.time_slot));
    } else {
        spans.push(Span::styled("      ", style.time_slot));
    }

    // Priority
    if let Some(p) = item.priority {
        let ps = match p.cookie() {
            'A' => style.priority_a,
            'B' => style.priority_b,
            _ => style.priority_c,
        };
        spans.push(Span::styled(p.format(), ps));
    }

    // Status
    if let Some(ref s) = item.status {
        let ss = if s == "DONE" || s == "CANCELLED" {
            style.done_style
        } else {
            style.todo_style
        };
        spans.push(Span::styled(format!("{} ", s), ss));
    }

    // Title
    spans.push(Span::styled(item.title.clone(), style.body));

    // Tags
    if !item.tags.is_empty() {
        let tag_str = format!(" :{}:", item.tags.join(":"));
        spans.push(Span::styled(tag_str, style.tags));
    }

    Line::from(spans)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::{Action, handle_action};
    use crate::types::{AgendaItemId, Time};
    use crate::update::AgendaMessage;

    const NARROW_WEEK_WIDTH: u16 = 35;
    const NARROW_WEEK_HEIGHT: u16 = 4;
    const DAY_WIDTH: u16 = 40;
    const DAY_HEIGHT: u16 = 3;

    #[test]
    fn week_view_columns_narrower_than_a_time_prefix_do_not_overflow() {
        let today = Date::new(2026, 3, 26).unwrap();
        let mut state = AgendaState::new(today);
        state.update(AgendaMessage::SetView(ViewMode::Week));
        let item = AgendaItem {
            id: AgendaItemId::new("standup".into()).unwrap(),
            title: "Standup".into(),
            status: None,
            priority: None,
            tags: vec![],
            scheduled: Some(today),
            deadline: None,
            time_start: Some(Time::new(9, 0).unwrap()),
            time_end: None,
            source_file: None,
            source_line: None,
        };
        state.refresh(&vec![item]).unwrap();

        // 35 cells / 7 days = 5-cell columns: the "09:00" prefix fills one.
        let area = Rect::new(0, 0, NARROW_WEEK_WIDTH, NARROW_WEEK_HEIGHT);
        let mut buffer = Buffer::empty(area);
        Agenda::new(AgendaStyle::default()).render(area, &mut buffer, &mut state);

        let item_row: String = (0..NARROW_WEEK_WIDTH)
            .map(|x| buffer[(x, 1)].symbol())
            .collect();
        assert!(item_row.contains("09:00"), "item row: {item_row:?}");
    }

    #[test]
    fn day_view_scrolls_to_keep_the_selected_item_visible() {
        let today = Date::new(2026, 3, 26).unwrap();
        let mut state = AgendaState::new(today);
        let items: Vec<AgendaItem> = (1..=5)
            .map(|index| AgendaItem {
                id: AgendaItemId::new(format!("item-{index}")).unwrap(),
                title: format!("item-{index}"),
                status: None,
                priority: None,
                tags: vec![],
                scheduled: Some(today),
                deadline: None,
                time_start: None,
                time_end: None,
                source_file: None,
                source_line: None,
            })
            .collect();
        state.refresh(&items).unwrap();
        for _ in 1..items.len() {
            handle_action(&mut state, Action::SelectNextItem);
        }
        assert_eq!(
            state.selected_item().map(AgendaItemId::as_str),
            Some("item-5")
        );

        // One header row and two item rows: only the last two items fit.
        let area = Rect::new(0, 0, DAY_WIDTH, DAY_HEIGHT);
        let mut buffer = Buffer::empty(area);
        let style = AgendaStyle::default();
        Agenda::new(style.clone()).render(area, &mut buffer, &mut state);

        let row_text =
            |y: u16| -> String { (0..DAY_WIDTH).map(|x| buffer[(x, y)].symbol()).collect() };
        assert!(row_text(1).contains("item-4"), "row 1: {:?}", row_text(1));
        assert!(row_text(2).contains("item-5"), "row 2: {:?}", row_text(2));
        assert_eq!(buffer[(0, 2)].bg, style.selected.bg.unwrap());
    }

    #[test]
    fn day_view_derives_its_scroll_offset_without_writing_state() {
        let today = Date::new(2026, 3, 26).unwrap();
        let mut state = AgendaState::new(today);
        let items: Vec<AgendaItem> = (1..=5)
            .map(|index| AgendaItem {
                id: AgendaItemId::new(format!("item-{index}")).unwrap(),
                title: format!("item-{index}"),
                status: None,
                priority: None,
                tags: vec![],
                scheduled: Some(today),
                deadline: None,
                time_start: None,
                time_end: None,
                source_file: None,
                source_line: None,
            })
            .collect();
        state.refresh(&items).unwrap();
        for _ in 1..items.len() {
            handle_action(&mut state, Action::SelectNextItem);
        }
        let before = state.clone();
        let style = AgendaStyle::default();
        let row_text = |buffer: &Buffer, y: u16| -> String {
            (0..DAY_WIDTH).map(|x| buffer[(x, y)].symbol()).collect()
        };

        // One header row and two item rows: the selection sits on the last row.
        let short = Rect::new(0, 0, DAY_WIDTH, DAY_HEIGHT);
        let mut short_buffer = Buffer::empty(short);
        Agenda::new(style.clone()).render(short, &mut short_buffer, &mut state);
        assert_eq!(
            state, before,
            "rendering must not move the model's scroll offset"
        );
        assert!(
            row_text(&short_buffer, 1).contains("item-4"),
            "short row 1: {:?}",
            row_text(&short_buffer, 1)
        );
        assert!(
            row_text(&short_buffer, 2).contains("item-5"),
            "short row 2: {:?}",
            row_text(&short_buffer, 2)
        );

        // One more item row fits, so the same selection shows one extra item above it.
        let tall = Rect::new(0, 0, DAY_WIDTH, DAY_HEIGHT + 1);
        let mut tall_buffer = Buffer::empty(tall);
        Agenda::new(style).render(tall, &mut tall_buffer, &mut state);
        assert_eq!(
            state, before,
            "a second height must not move the model either"
        );
        assert!(
            row_text(&tall_buffer, 1).contains("item-3"),
            "tall row 1: {:?}",
            row_text(&tall_buffer, 1)
        );
        assert!(
            row_text(&tall_buffer, 2).contains("item-4"),
            "tall row 2: {:?}",
            row_text(&tall_buffer, 2)
        );
        assert!(
            row_text(&tall_buffer, 3).contains("item-5"),
            "tall row 3: {:?}",
            row_text(&tall_buffer, 3)
        );
    }

    #[test]
    fn month_view_in_a_one_row_area_keeps_its_weekday_names_out_of_the_row_below() {
        let mut state = AgendaState::new(Date::new(2026, 3, 26).unwrap());
        state.update(AgendaMessage::SetView(ViewMode::Month));
        let outer = Rect::new(0, 0, 28, 3);
        let mut buffer = Buffer::filled(outer, ratatui::buffer::Cell::new("·"));

        Agenda::new(AgendaStyle::default()).render(Rect::new(0, 0, 28, 1), &mut buffer, &mut state);

        let below: String = (0..outer.width).map(|x| buffer[(x, 1)].symbol()).collect();
        assert_eq!(below, "·".repeat(usize::from(outer.width)));
    }

    #[test]
    fn month_view_starts_its_weeks_on_the_configured_weekday() {
        use crate::update::{AgendaBounds, AgendaModel, WeekStart};

        // 2026-03-01 is a Sunday, so a Sunday-start grid opens with it in the first column.
        let today = Date::new(2026, 3, 26).unwrap();
        let sunday = WeekStart::new(6).unwrap();
        let mut state =
            AgendaState::from_model(AgendaModel::new(today, sunday, AgendaBounds::default()));
        state.update(AgendaMessage::SetView(ViewMode::Month));
        let area = Rect::new(0, 0, 28, 8);
        let mut buffer = Buffer::empty(area);

        Agenda::new(AgendaStyle::default()).render(area, &mut buffer, &mut state);

        let row = |y: u16| -> String { (0..area.width).map(|x| buffer[(x, y)].symbol()).collect() };
        assert!(
            row(1).starts_with("Su  Mo  Tu"),
            "weekday row: {:?}",
            row(1)
        );
        assert!(row(2).starts_with(" 1"), "first week: {:?}", row(2));
        assert!(row(3).starts_with(" 8"), "second week: {:?}", row(3));
    }
}
