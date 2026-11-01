//! CalendarGrid: month view date picker.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, StatefulWidget, Widget};
use ratcore::headless_components::{
    DatePickerFacts, DatePickerIntent, DatePickerMessage, DatePickerPolicy, DatePickerState,
    WeekStart, project_date_picker, reduce_date_picker,
};

use crate::style::CalendarStyle;

pub use ratcore::caldate::CalDate;

// r[impl date_picker_model.adapters]
// r[impl date_picker_model.component_boundary]

/// Calendar grid compatibility state backed by shared interaction behavior.
pub struct CalendarGridState {
    pub selected: CalDate,
    pub display_month: u32,
    pub display_year: i32,
    pub today: CalDate,
    pub week_start: u32,
    shared: DatePickerState,
}

impl CalendarGridState {
    pub fn new(today: CalDate) -> Self {
        let facts = DatePickerFacts {
            today,
            minimum: None,
            maximum: None,
            selected: Some(today),
            generation: 1,
        };
        let shared = DatePickerState::new(facts, DatePickerPolicy::default())
            .expect("validated date creates valid calendar state");
        let mut state = Self {
            selected: today,
            display_month: today.month(),
            display_year: today.year(),
            today,
            week_start: 0,
            shared,
        };
        state.sync_public();
        state
    }

    /// Returns the shared model for semantic adapters and evidence.
    #[must_use]
    pub const fn interaction(&self) -> &DatePickerState {
        &self.shared
    }

    fn sync_shared_from_public(&mut self) {
        if self.shared.selected() != Some(self.selected) || self.shared.today() != self.today {
            let facts = DatePickerFacts {
                today: self.today,
                minimum: None,
                maximum: None,
                selected: Some(self.selected),
                generation: self.shared.generation().saturating_add(1),
            };
            let _ = reduce_date_picker(&mut self.shared, DatePickerMessage::ReplaceFacts(facts));
        }
        let week_start = if self.week_start == 6 {
            WeekStart::Sunday
        } else {
            WeekStart::Monday
        };
        if self.shared.policy().week_start != week_start {
            let generation = self.shared.generation();
            let policy = DatePickerPolicy {
                week_start,
                ..self.shared.policy()
            };
            let _ = reduce_date_picker(
                &mut self.shared,
                DatePickerMessage::ReplacePolicy { policy, generation },
            );
        }
    }

    fn sync_public(&mut self) {
        self.selected = self.shared.selected().unwrap_or(self.shared.active());
        self.display_month = self.shared.displayed().month();
        self.display_year = self.shared.displayed().year();
        self.today = self.shared.today();
        self.week_start = match self.shared.policy().week_start {
            WeekStart::Monday => 0,
            WeekStart::Sunday => 6,
        };
    }

    fn navigate_and_commit(&mut self, message: DatePickerMessage) {
        let _ = reduce_date_picker(&mut self.shared, message);
        let active = self.shared.active();
        let proposal = reduce_date_picker(&mut self.shared, DatePickerMessage::Activate);
        if proposal.intents == vec![DatePickerIntent::SelectionProposed(active)] {
            let generation = self.shared.generation();
            let _ = reduce_date_picker(
                &mut self.shared,
                DatePickerMessage::CommitSelection {
                    date: active,
                    generation,
                },
            );
        }
        self.sync_public();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalendarAction {
    NextDay,
    PrevDay,
    NextWeek,
    PrevWeek,
    NextMonth,
    PrevMonth,
    Confirm,
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalendarResult {
    Handled,
    Confirmed(CalDate),
    Cancelled,
}

pub fn handle_calendar_action(
    state: &mut CalendarGridState,
    action: CalendarAction,
) -> CalendarResult {
    state.sync_shared_from_public();
    match action {
        CalendarAction::NextDay => state.navigate_and_commit(DatePickerMessage::NextDay),
        CalendarAction::PrevDay => state.navigate_and_commit(DatePickerMessage::PreviousDay),
        CalendarAction::NextWeek => state.navigate_and_commit(DatePickerMessage::NextWeek),
        CalendarAction::PrevWeek => state.navigate_and_commit(DatePickerMessage::PreviousWeek),
        CalendarAction::NextMonth => state.navigate_and_commit(DatePickerMessage::NextMonth),
        CalendarAction::PrevMonth => state.navigate_and_commit(DatePickerMessage::PreviousMonth),
        CalendarAction::Confirm => {
            let transition = reduce_date_picker(&mut state.shared, DatePickerMessage::Confirm);
            return transition
                .intents
                .into_iter()
                .find_map(|intent| match intent {
                    DatePickerIntent::Confirmed(date) => Some(CalendarResult::Confirmed(date)),
                    _ => None,
                })
                .unwrap_or(CalendarResult::Handled);
        }
        CalendarAction::Cancel => {
            let _ = reduce_date_picker(&mut state.shared, DatePickerMessage::Cancel);
            return CalendarResult::Cancelled;
        }
    }
    CalendarResult::Handled
}

/// The calendar grid widget.
pub struct CalendarGrid<'a> {
    style: CalendarStyle,
    block: Option<Block<'a>>,
}

impl<'a> CalendarGrid<'a> {
    pub fn new(style: CalendarStyle) -> Self {
        Self { style, block: None }
    }
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }
}

impl CalendarGrid<'_> {
    /// Paints from shared references. The compatibility `StatefulWidget` impl
    /// delegates here; rendering writes nothing.
    pub fn render_ref(&self, area: Rect, buf: &mut Buffer, state: &CalendarGridState) {
        let projection = project_date_picker(&state.shared);
        let inner = if let Some(block) = &self.block {
            let inner = block.inner(area);
            block.clone().render(area, buf);
            inner
        } else {
            area
        };
        if inner.width < 21 || inner.height < 4 {
            return;
        }
        let column_width = inner.width / 7;
        buf.set_line(
            inner.x,
            inner.y,
            &Line::from(Span::styled(
                projection.calendar.month_label,
                self.style.title,
            )),
            inner.width,
        );
        for header in &projection.weekdays {
            let x = inner.x + u16::try_from(header.column).unwrap_or(u16::MAX) * column_width;
            buf.set_line(
                x,
                inner.y + 1,
                &Line::from(Span::styled(&header.label, self.style.weekday_header)),
                column_width,
            );
        }
        for slot in &projection.slots {
            let Some(day) = &slot.day else { continue };
            let x = inner.x
                + u16::try_from(slot.column.saturating_sub(1)).unwrap_or(u16::MAX) * column_width;
            let y = inner.y + 1 + u16::try_from(slot.row).unwrap_or(u16::MAX);
            if y >= inner.y + inner.height {
                continue;
            }
            let style = if day.is_selected {
                self.style.selected
            } else if day.is_today {
                self.style.today
            } else if day.date.weekday() >= 5 {
                self.style.weekend
            } else {
                self.style.body
            };
            buf.set_line(
                x,
                y,
                &Line::from(Span::styled(format!("{:2}", day.date.day()), style)),
                column_width,
            );
        }
    }
}

impl StatefulWidget for CalendarGrid<'_> {
    type State = CalendarGridState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        self.render_ref(area, buf, state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> CalDate {
        CalDate::new(year, month, day).unwrap()
    }

    #[test]
    fn navigate_next_day_across_month() {
        let mut state = CalendarGridState::new(date(2026, 3, 31));
        handle_calendar_action(&mut state, CalendarAction::NextDay);
        assert_eq!(state.selected, date(2026, 4, 1));
        assert_eq!(state.display_month, 4);
    }

    #[test]
    fn navigate_prev_month() {
        let mut state = CalendarGridState::new(date(2026, 3, 31));
        handle_calendar_action(&mut state, CalendarAction::PrevMonth);
        assert_eq!(state.selected, date(2026, 2, 28));
    }

    #[test]
    fn confirm_returns_date() {
        let state_date = date(2026, 6, 15);
        let mut state = CalendarGridState::new(state_date);
        assert_eq!(
            handle_calendar_action(&mut state, CalendarAction::Confirm),
            CalendarResult::Confirmed(state_date)
        );
    }

    #[test]
    fn feb_leap_year() {
        assert_eq!(date(2024, 2, 1).days_in_month(), 29);
        assert_eq!(date(2026, 2, 1).days_in_month(), 28);
        assert!(CalDate::new(2026, 2, 29).is_err());
    }

    // r[verify date_picker_model.adapters.scenario]
    // r[verify date_picker_model.component_boundary.scenario]
    #[test]
    fn terminal_adapter_matches_shared_sequence_and_commits_after_proposal() {
        let initial = date(2024, 1, 31);
        let mut adapter = CalendarGridState::new(initial);
        let mut direct = DatePickerState::new(
            DatePickerFacts {
                today: initial,
                minimum: None,
                maximum: None,
                selected: Some(initial),
                generation: 1,
            },
            DatePickerPolicy::default(),
        )
        .unwrap();
        let _ = handle_calendar_action(&mut adapter, CalendarAction::NextMonth);
        let _ = reduce_date_picker(&mut direct, DatePickerMessage::NextMonth);
        let active = direct.active();
        let proposal = reduce_date_picker(&mut direct, DatePickerMessage::Activate);
        assert_eq!(
            proposal.intents,
            vec![DatePickerIntent::SelectionProposed(active)]
        );
        let _ = reduce_date_picker(
            &mut direct,
            DatePickerMessage::CommitSelection {
                date: active,
                generation: 1,
            },
        );
        assert_eq!(adapter.interaction(), &direct);
        assert_eq!(adapter.selected, date(2024, 2, 29));
    }

    #[test]
    fn terminal_external_value_sync_precedes_navigation_and_cancel_is_typed() {
        let mut adapter = CalendarGridState::new(date(2024, 1, 31));
        adapter.selected = date(2024, 3, 15);
        assert_eq!(
            handle_calendar_action(&mut adapter, CalendarAction::NextDay),
            CalendarResult::Handled
        );
        assert_eq!(adapter.selected, date(2024, 3, 16));
        assert_eq!(adapter.interaction().generation(), 2);
        assert_eq!(
            handle_calendar_action(&mut adapter, CalendarAction::Cancel),
            CalendarResult::Cancelled
        );
    }
}

#[cfg(test)]
mod render_purity {
    use super::*;

    #[test]
    fn rendering_does_not_mutate_calendar_state() {
        let mut state = CalendarGridState::new(CalDate::new(2026, 3, 26).unwrap());
        handle_calendar_action(&mut state, CalendarAction::NextDay);
        let before = (
            state.selected,
            state.display_month,
            state.display_year,
            state.today,
            state.week_start,
            state.shared.selected(),
            state.shared.active(),
        );

        for (width, height) in [(28u16, 8u16), (28, 16)] {
            let area = ratatui::layout::Rect::new(0, 0, width, height);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            ratatui::widgets::StatefulWidget::render(
                CalendarGrid::new(CalendarStyle::default()),
                area,
                &mut buffer,
                &mut state,
            );
        }

        assert_eq!(
            (
                state.selected,
                state.display_month,
                state.display_year,
                state.today,
                state.week_start,
                state.shared.selected(),
                state.shared.active(),
            ),
            before,
            "rendering wrote calendar state"
        );
    }
}
