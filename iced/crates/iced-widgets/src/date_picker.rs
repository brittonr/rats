//! Iced adapter for the shared headless date-picker behavior.
//!
//! [`IcedDatePickerAdapter`] owns one accepted [`DatePickerState`]. Keyboard
//! input arrives as a shared [`LogicalKeystroke`]; pointer input arrives as
//! typed [`IcedDatePickerEvent`] values published by the elements of
//! [`IcedDatePickerAdapter::view`]. Selection stays caller-controlled: a
//! transition may *propose* a date, and the caller commits it with
//! [`IcedDatePickerAdapter::commit_selection`].
//!
//! Every day press carries the generation observed when the view was built, so
//! a press delivered after the caller replaced its facts is rejected by the
//! shared reducer instead of acting on a stale grid. Native events, geometry,
//! and focus execution never enter the shared state, and the adapter
//! recomputes no shared meaning: reduction, projection, bounds, and
//! diagnostics all come from Ratcore.

use iced::widget::{button, column, row, space, text};
use iced::{Color, Element, Length, Point, Theme};
use ratcore::action_registry::{LogicalKey, LogicalKeystroke};
use ratcore::caldate::CalDate;
use ratcore::headless_components::{
    CoreTenFamily, DatePickerAction, DatePickerDiagnostic, DatePickerFacts, DatePickerIntent,
    DatePickerMessage, DatePickerPolicy, DatePickerProjection, DatePickerState,
    DatePickerTransition, DatePickerTransitionKind, TimeCommitPolicy, TimeFieldRole,
    TimeInputIntent, TimeInputPolicy, TimeInputProjection, TimeInputTransitionKind,
    project_date_picker, reduce_date_picker,
};
use ratcore::validated_values::ClockTime;

use crate::look::{ControlLook, ControlState};
use crate::mounted_family::{
    MountedFamilyIcedResult, MountedIcedRun, closed_facts, finish_receipt,
};
use crate::semantics::{IcedSemanticProjection, project_iced_semantics};
use crate::theme::IcedThemeProjection;
use crate::time_input::{IcedTimeInputAdapter, IcedTimeInputEvent};

const COLUMN_COUNT: usize = 7;
const CELL_WIDTH: f32 = 40.0;
const CELL_HEIGHT: f32 = 32.0;
const HEADER_HEIGHT: f32 = 36.0;
const WEEKDAY_HEIGHT: f32 = 24.0;
const FOOTER_HEIGHT: f32 = 36.0;
const VIEW_WIDTH: f32 = CELL_WIDTH * 7.0;

/// Pointer events produced by the elements of [`IcedDatePickerAdapter::view`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcedDatePickerEvent {
    /// The previous-month control was pressed.
    PreviousMonth,
    /// The next-month control was pressed.
    NextMonth,
    /// A visible, enabled day was pressed with the primary button.
    DayPressed {
        /// The validated date of the pressed cell.
        date: CalDate,
        /// The accepted generation observed when the view was built.
        generation: u64,
    },
    /// The confirm control was pressed.
    Confirm,
}

/// Iced-lifetime-owned adapter around accepted Ratcore date-picker behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedDatePickerAdapter {
    state: DatePickerState,
}

impl IcedDatePickerAdapter {
    /// Validates and constructs an adapter without storing native events or geometry.
    ///
    /// # Errors
    ///
    /// Returns the shared diagnostic for reversed bounds or an out-of-range selection.
    pub fn new(
        facts: DatePickerFacts,
        policy: DatePickerPolicy,
    ) -> Result<Self, DatePickerDiagnostic> {
        DatePickerState::new(facts, policy).map(|state| Self { state })
    }

    /// Returns the accepted shared state.
    #[must_use]
    pub const fn state(&self) -> &DatePickerState {
        &self.state
    }

    /// Returns the shared immutable projection consumed by the Iced view.
    #[must_use]
    pub fn projection(&self) -> DatePickerProjection {
        project_date_picker(&self.state)
    }

    /// Returns the Iced projection of the shared semantic snapshot.
    ///
    /// It is shared data for the Iced keyboard path and tests, not native accessibility.
    #[must_use]
    pub fn semantics(&self) -> IcedSemanticProjection {
        project_iced_semantics(&self.projection().semantics)
    }

    /// Normalizes and applies one logical keystroke.
    ///
    /// Returns `None` when the keystroke is not a date-picker key, so the
    /// caller can route it elsewhere.
    #[must_use]
    pub fn handle_keystroke(&mut self, stroke: &LogicalKeystroke) -> Option<DatePickerTransition> {
        let message = normalize_date_keystroke(stroke)?;
        Some(reduce_date_picker(&mut self.state, message))
    }

    /// Applies one event produced by the elements of [`Self::view`].
    ///
    /// A day press focuses the date first and proposes it only if the shared
    /// reducer accepted the focus, so a stale or out-of-range press returns the
    /// shared rejection and proposes nothing.
    #[must_use]
    pub fn handle_event(&mut self, event: IcedDatePickerEvent) -> DatePickerTransition {
        match event {
            IcedDatePickerEvent::PreviousMonth => {
                reduce_date_picker(&mut self.state, DatePickerMessage::PreviousMonth)
            }
            IcedDatePickerEvent::NextMonth => {
                reduce_date_picker(&mut self.state, DatePickerMessage::NextMonth)
            }
            IcedDatePickerEvent::DayPressed { date, generation } => {
                self.handle_day_press(date, generation)
            }
            IcedDatePickerEvent::Confirm => {
                reduce_date_picker(&mut self.state, DatePickerMessage::Confirm)
            }
        }
    }

    fn handle_day_press(&mut self, date: CalDate, generation: u64) -> DatePickerTransition {
        let focus = reduce_date_picker(
            &mut self.state,
            DatePickerMessage::FocusDate { date, generation },
        );
        if focus.kind == DatePickerTransitionKind::Rejected {
            focus
        } else {
            reduce_date_picker(&mut self.state, DatePickerMessage::Activate)
        }
    }

    /// Commits a selection after the caller accepts a typed proposal.
    #[must_use]
    pub fn commit_selection(&mut self, date: CalDate, generation: u64) -> DatePickerTransition {
        reduce_date_picker(
            &mut self.state,
            DatePickerMessage::CommitSelection { date, generation },
        )
    }

    /// Atomically replaces the caller date facts with a newer generation.
    #[must_use]
    pub fn replace_facts(&mut self, facts: DatePickerFacts) -> DatePickerTransition {
        reduce_date_picker(&mut self.state, DatePickerMessage::ReplaceFacts(facts))
    }

    /// Replaces the interaction policy against the generation the caller observed.
    #[must_use]
    pub fn replace_policy(
        &mut self,
        policy: DatePickerPolicy,
        generation: u64,
    ) -> DatePickerTransition {
        reduce_date_picker(
            &mut self.state,
            DatePickerMessage::ReplacePolicy { policy, generation },
        )
    }

    /// Builds the calendar for the current projection.
    ///
    /// Disabled days publish nothing and blank leading or trailing slots are
    /// inert spacers. Layout is fixed so each projected slot has one cell.
    pub fn view<'a, Message>(
        &self,
        theme: &IcedThemeProjection,
        on_event: impl Fn(IcedDatePickerEvent) -> Message,
    ) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let projection = self.projection();
        let generation = self.state.generation();
        let ink = theme.color("text").unwrap_or_default();
        let muted = theme.color("text-muted").unwrap_or_default();

        let header = row![
            control_button(
                theme,
                "<",
                Length::Fixed(CELL_WIDTH),
                HEADER_HEIGHT,
                on_event(IcedDatePickerEvent::PreviousMonth),
            ),
            label(
                projection.calendar.month_label.clone(),
                Length::Fill,
                HEADER_HEIGHT,
                ink,
            ),
            control_button(
                theme,
                ">",
                Length::Fixed(CELL_WIDTH),
                HEADER_HEIGHT,
                on_event(IcedDatePickerEvent::NextMonth),
            ),
        ];
        let weekdays = row(projection.weekdays.iter().map(|weekday| {
            label(
                weekday.label.clone(),
                Length::Fixed(CELL_WIDTH),
                WEEKDAY_HEIGHT,
                muted,
            )
        }));

        let mut children: Vec<Element<'a, Message>> = vec![header.into(), weekdays.into()];
        for week in projection.slots.chunks(COLUMN_COUNT) {
            let cells = week.iter().map(|slot| match &slot.day {
                Some(day) => {
                    let look = ControlLook::new(
                        theme,
                        ControlState {
                            selected: day.is_selected,
                            focused: day.is_active,
                            disabled: day.is_disabled,
                            emphasized: day.is_today,
                            invalid: false,
                        },
                    );
                    let pressable = day.actions.contains(&DatePickerAction::Focus)
                        && day.actions.contains(&DatePickerAction::Activate);
                    let message = pressable.then(|| {
                        on_event(IcedDatePickerEvent::DayPressed {
                            date: day.date,
                            generation,
                        })
                    });
                    Element::from(
                        button(text(day.label.clone()).center())
                            .width(CELL_WIDTH)
                            .height(CELL_HEIGHT)
                            .padding(0)
                            .on_press_maybe(message)
                            .style(move |_: &Theme, status| look.style(status)),
                    )
                }
                None => Element::from(space().width(CELL_WIDTH).height(CELL_HEIGHT)),
            });
            children.push(row(cells).into());
        }
        children.push(control_button(
            theme,
            "Confirm",
            Length::Fill,
            FOOTER_HEIGHT,
            on_event(IcedDatePickerEvent::Confirm),
        ));
        column(children).width(VIEW_WIDTH).into()
    }
}

fn label<'a, Message: 'a>(
    content: String,
    width: Length,
    height: f32,
    color: Color,
) -> Element<'a, Message> {
    text(content)
        .width(width)
        .height(height)
        .center()
        .color(color)
        .into()
}

fn control_button<'a, Message: Clone + 'a>(
    theme: &IcedThemeProjection,
    content: &'static str,
    width: Length,
    height: f32,
    message: Message,
) -> Element<'a, Message> {
    let look = ControlLook::new(theme, ControlState::default());
    button(text(content).center())
        .width(width)
        .height(height)
        .padding(0)
        .on_press(message)
        .style(move |_: &Theme, status| look.style(status))
        .into()
}

/// Maps a shared keystroke to a date-picker message.
///
/// A keystroke carrying any modifier is never a date-picker key: modified
/// strokes belong to shortcut routing.
#[must_use]
pub fn normalize_date_keystroke(stroke: &LogicalKeystroke) -> Option<DatePickerMessage> {
    if !stroke.modifiers().is_empty() {
        return None;
    }
    match stroke.key() {
        LogicalKey::ArrowLeft => Some(DatePickerMessage::PreviousDay),
        LogicalKey::ArrowRight => Some(DatePickerMessage::NextDay),
        LogicalKey::ArrowUp => Some(DatePickerMessage::PreviousWeek),
        LogicalKey::ArrowDown => Some(DatePickerMessage::NextWeek),
        LogicalKey::PageUp => Some(DatePickerMessage::PreviousMonth),
        LogicalKey::PageDown => Some(DatePickerMessage::NextMonth),
        LogicalKey::Home => Some(DatePickerMessage::FirstDayOfMonth),
        LogicalKey::End => Some(DatePickerMessage::LastDayOfMonth),
        LogicalKey::Enter | LogicalKey::Space => Some(DatePickerMessage::Activate),
        LogicalKey::Escape => Some(DatePickerMessage::Cancel),
        _ => None,
    }
}

/// Message produced by the combined mounted date-picker and time-input view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MountedDateTimeMessage {
    /// Date-picker element event.
    Date(IcedDatePickerEvent),
    /// Time-input element event.
    Time(IcedTimeInputEvent),
}

/// Runs the mounted Date/Time scenario on the offscreen tiny-skia surface.
///
/// The scenario paints the production calendar above the production time input,
/// moves and confirms a date, focuses the minute field and commits a time, then
/// presses an out-of-range day. The day is not pressable and must leave the
/// accepted frame byte-identical. It does not claim a validated percentage or
/// text input, which has no Iced surface.
///
/// # Errors
///
/// Returns a bounded failure code when the fixture, paint, input, refusal, or
/// receipt admission does not hold.
pub fn iced_mounted_date_time_receipt() -> MountedFamilyIcedResult {
    const FAMILY: CoreTenFamily = CoreTenFamily::DateTimeValidatedInputs;
    const RECEIPT_HEIGHT: u32 = 416;
    const TIME_TOP: f32 = HEADER_HEIGHT + WEEKDAY_HEIGHT + CELL_HEIGHT * 6.0 + FOOTER_HEIGHT;
    const TIME_FIELD_WIDTH: f32 = 48.0;
    const TIME_FIELD_HEIGHT: f32 = 40.0;
    const TIME_STEP_HEIGHT: f32 = 28.0;
    const TIME_SEPARATOR_WIDTH: f32 = 16.0;
    const TIME_CONTROL_HEIGHT: f32 = 32.0;
    let facts = closed_facts(FAMILY)?;
    let mut date = IcedDatePickerAdapter::new(receipt_facts(), DatePickerPolicy::default())
        .map_err(|_| "catalog-rejected")?;
    let clock = ClockTime::new(9, 5).expect("valid fixture time");
    let mut time = IcedTimeInputAdapter::new(
        clock,
        1,
        TimeInputPolicy {
            commit: TimeCommitPolicy::Explicit,
        },
    );
    let mut run = MountedIcedRun::new(VIEW_WIDTH as u32, RECEIPT_HEIGHT)?;
    let theme = run.theme().clone();

    let capture = run.render(combined_view(&date, &time, &theme));
    if capture
        .rgba()
        .chunks_exact(4)
        .all(|pixel| pixel == [u8::MAX; 4])
    {
        return Err("blank-mount");
    }
    let paint_hash = capture.blake3();

    let before_date = date.state().active();
    let moved = date
        .handle_keystroke(&date_key(LogicalKey::ArrowRight))
        .ok_or("next-day-not-consumed")?;
    if moved.kind != DatePickerTransitionKind::Accepted || date.state().active() == before_date {
        return Err("date-moved");
    }
    let chosen = date.state().active();
    let generation = date.state().generation();

    let confirm = Point::new(
        VIEW_WIDTH / 2.0,
        HEADER_HEIGHT + WEEKDAY_HEIGHT + CELL_HEIGHT * 6.0 + FOOTER_HEIGHT / 2.0,
    );
    let confirmed_messages = run.press(combined_view(&date, &time, &theme), confirm);
    let [MountedDateTimeMessage::Date(IcedDatePickerEvent::Confirm)] =
        confirmed_messages.as_slice()
    else {
        return Err("confirm-not-published");
    };
    let proposed = date.handle_event(IcedDatePickerEvent::Confirm);
    if proposed.kind != DatePickerTransitionKind::Accepted
        || !proposed
            .intents
            .iter()
            .any(|intent| matches!(intent, DatePickerIntent::Confirmed(value) if *value == chosen))
    {
        return Err("date-confirmed");
    }
    let committed_date = date.commit_selection(chosen, generation);
    if committed_date.kind != DatePickerTransitionKind::Accepted
        || date.state().selected() != Some(chosen)
    {
        return Err("date-committed");
    }

    let minute = Point::new(
        TIME_FIELD_WIDTH + TIME_SEPARATOR_WIDTH + TIME_FIELD_WIDTH / 2.0,
        TIME_TOP + TIME_STEP_HEIGHT + TIME_FIELD_HEIGHT / 2.0,
    );
    let focused = run.press(combined_view(&date, &time, &theme), minute);
    let [MountedDateTimeMessage::Time(IcedTimeInputEvent::Focus { field, generation })] =
        focused.as_slice()
    else {
        return Err("minute-focus-not-published");
    };
    if *field != TimeFieldRole::Minute {
        return Err("minute-wrong-target");
    }
    let _ = time.handle_event(IcedTimeInputEvent::Focus {
        field: *field,
        generation: *generation,
    });
    if time.model().active() != TimeFieldRole::Minute {
        return Err("minute-focus-refused");
    }
    let _ = time.handle_keystroke(&time_key(LogicalKey::Character('3')));
    let _ = time.handle_keystroke(&time_key(LogicalKey::Character('0')));
    let TimeInputProjection {
        candidate: Some(candidate),
        ..
    } = time.projection()
    else {
        return Err("time-candidate");
    };
    let commit_point = Point::new(
        (TIME_FIELD_WIDTH * 2.0 + TIME_SEPARATOR_WIDTH) * 3.0 / 4.0,
        TIME_TOP + TIME_STEP_HEIGHT * 2.0 + TIME_FIELD_HEIGHT + TIME_CONTROL_HEIGHT / 2.0,
    );
    let requested = run.press(combined_view(&date, &time, &theme), commit_point);
    let [MountedDateTimeMessage::Time(IcedTimeInputEvent::RequestCommit { generation })] =
        requested.as_slice()
    else {
        return Err("commit-not-published");
    };
    let proposed_time = time.handle_event(IcedTimeInputEvent::RequestCommit {
        generation: *generation,
    });
    if proposed_time.kind != TimeInputTransitionKind::Accepted
        || !proposed_time
            .intents
            .iter()
            .any(|intent| matches!(intent, TimeInputIntent::TimeChangeProposed(value) if *value == candidate))
    {
        return Err("time-proposed");
    }
    let committed_time = time.commit_value(candidate, *generation);
    if committed_time.kind != TimeInputTransitionKind::Accepted
        || time.model().accepted() != candidate
    {
        return Err("time-committed");
    }

    let disabled_day = CalDate::new(2024, 3, 25).expect("valid fixture date");
    let projection = date.projection();
    let slot = projection
        .slots
        .iter()
        .position(|slot| {
            slot.day
                .as_ref()
                .is_some_and(|day| day.date == disabled_day)
        })
        .ok_or("disabled-day-slot")?;
    let day_point = Point::new(
        (slot % 7) as f32 * CELL_WIDTH + CELL_WIDTH / 2.0,
        HEADER_HEIGHT + WEEKDAY_HEIGHT + (slot / 7) as f32 * CELL_HEIGHT + CELL_HEIGHT / 2.0,
    );
    let refusal_before_hash = run.hash(combined_view(&date, &time, &theme));
    let refused = run.press(combined_view(&date, &time, &theme), day_point);
    if !refused.is_empty() {
        return Err("disabled-day-refused");
    }
    let refusal_after_hash = run.hash(combined_view(&date, &time, &theme));
    if refusal_before_hash != refusal_after_hash
        || date.state().selected() != Some(chosen)
        || time.model().accepted() != candidate
    {
        return Err("state-preserved");
    }
    let accepted_hash = refusal_after_hash.clone();

    finish_receipt(
        FAMILY,
        facts,
        &paint_hash,
        &accepted_hash,
        &refusal_before_hash,
        &refusal_after_hash,
    )
}

fn combined_view<'a>(
    date: &IcedDatePickerAdapter,
    time: &IcedTimeInputAdapter,
    theme: &IcedThemeProjection,
) -> iced::Element<'a, MountedDateTimeMessage> {
    iced::widget::column![
        date.view(theme, MountedDateTimeMessage::Date),
        time.view(theme, MountedDateTimeMessage::Time),
    ]
    .into()
}

fn date_key(key: LogicalKey) -> LogicalKeystroke {
    LogicalKeystroke::try_new(key, Vec::new()).expect("unmodified keystroke")
}

fn time_key(key: LogicalKey) -> LogicalKeystroke {
    LogicalKeystroke::try_new(key, Vec::new()).expect("unmodified keystroke")
}

/// Date facts used by the mounted receipt; some March days are out of range.
fn receipt_facts() -> DatePickerFacts {
    DatePickerFacts {
        today: CalDate::new(2024, 3, 15).expect("valid fixture date"),
        minimum: Some(CalDate::new(2024, 3, 10).expect("valid fixture date")),
        maximum: Some(CalDate::new(2024, 3, 20).expect("valid fixture date")),
        selected: None,
        generation: 1,
    }
}

#[cfg(test)]
mod tests {
    use iced::{Event, Point, mouse};
    use ratcore::action_registry::KeyModifier;
    use ratcore::headless_components::{
        DateBoundsPolicy, DatePickerDiagnosticCode, DatePickerIntent, ExternalDateSyncPolicy,
        WeekStart,
    };

    use super::*;
    use crate::headless::HeadlessSurface;
    use crate::theme::built_in_iced_themes;

    const VIEW_HEIGHT: f32 = HEADER_HEIGHT + WEEKDAY_HEIGHT + CELL_HEIGHT * 6.0 + FOOTER_HEIGHT;
    const FIRST_GRID_ROW_Y: f32 = HEADER_HEIGHT + WEEKDAY_HEIGHT;

    fn date(year: i32, month: u32, day: u32) -> CalDate {
        CalDate::new(year, month, day).expect("valid test date")
    }

    fn facts() -> DatePickerFacts {
        DatePickerFacts {
            today: date(2024, 3, 15),
            minimum: Some(date(2024, 3, 5)),
            maximum: Some(date(2024, 3, 25)),
            selected: None,
            generation: 1,
        }
    }

    fn adapter() -> IcedDatePickerAdapter {
        IcedDatePickerAdapter::new(facts(), DatePickerPolicy::default()).expect("fixture facts")
    }

    fn theme() -> IcedThemeProjection {
        built_in_iced_themes().expect("built-in themes")[0].clone()
    }

    fn stroke(key: LogicalKey) -> LogicalKeystroke {
        LogicalKeystroke::try_new(key, Vec::new()).expect("unmodified keystroke")
    }

    fn surface() -> HeadlessSurface {
        let size = |edge: f32| edge.ceil() as u32;
        HeadlessSurface::new(size(VIEW_WIDTH), size(VIEW_HEIGHT), Color::WHITE)
            .expect("headless surface")
    }

    /// Center of the grid cell at a projected slot index.
    fn cell_center(index: usize) -> Point {
        let (row, column) = (index / COLUMN_COUNT, index % COLUMN_COUNT);
        Point::new(
            column as f32 * CELL_WIDTH + CELL_WIDTH / 2.0,
            FIRST_GRID_ROW_Y + row as f32 * CELL_HEIGHT + CELL_HEIGHT / 2.0,
        )
    }

    /// Presses and releases the primary button at a point and returns what the view published.
    fn press_at(
        surface: &mut HeadlessSurface,
        adapter: &IcedDatePickerAdapter,
        point: Point,
    ) -> Vec<IcedDatePickerEvent> {
        let press = [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ];
        surface.dispatch(
            adapter.view(&theme(), |event| event),
            &press,
            mouse::Cursor::Available(point),
        )
    }

    fn render_hash(adapter: &IcedDatePickerAdapter) -> String {
        surface()
            .render(adapter.view(&theme(), |event| event), &Theme::Light)
            .blake3()
    }

    #[test]
    fn keystrokes_normalize_to_shared_messages_without_native_objects() {
        let cases = [
            (LogicalKey::ArrowLeft, Some(DatePickerMessage::PreviousDay)),
            (LogicalKey::ArrowRight, Some(DatePickerMessage::NextDay)),
            (LogicalKey::ArrowUp, Some(DatePickerMessage::PreviousWeek)),
            (LogicalKey::ArrowDown, Some(DatePickerMessage::NextWeek)),
            (LogicalKey::PageUp, Some(DatePickerMessage::PreviousMonth)),
            (LogicalKey::PageDown, Some(DatePickerMessage::NextMonth)),
            (LogicalKey::Home, Some(DatePickerMessage::FirstDayOfMonth)),
            (LogicalKey::End, Some(DatePickerMessage::LastDayOfMonth)),
            (LogicalKey::Enter, Some(DatePickerMessage::Activate)),
            (LogicalKey::Space, Some(DatePickerMessage::Activate)),
            (LogicalKey::Escape, Some(DatePickerMessage::Cancel)),
            (LogicalKey::Tab, None),
            (LogicalKey::Backspace, None),
            (LogicalKey::Character('x'), None),
            (LogicalKey::Function(5), None),
        ];
        for (key, expected) in cases {
            assert_eq!(
                normalize_date_keystroke(&stroke(key.clone())),
                expected,
                "{key:?}"
            );
        }
    }

    #[test]
    fn modified_keystrokes_are_not_date_picker_keys() {
        for modifier in [KeyModifier::Control, KeyModifier::Alt, KeyModifier::Shift] {
            let modified =
                LogicalKeystroke::try_new(LogicalKey::ArrowRight, vec![modifier.clone()])
                    .expect("modified keystroke");
            assert_eq!(normalize_date_keystroke(&modified), None, "{modifier:?}");
            let mut adapter = adapter();
            let before = adapter.clone();
            assert!(adapter.handle_keystroke(&modified).is_none());
            assert_eq!(adapter, before);
        }
    }

    #[test]
    fn the_adapter_applies_exactly_what_the_shared_reducer_applies() {
        let mut adapter = adapter();
        let mut direct = DatePickerState::new(facts(), DatePickerPolicy::default()).unwrap();
        let generation = direct.generation();
        let target = date(2024, 3, 20);
        let script = [
            (
                IcedDatePickerEvent::NextMonth,
                vec![DatePickerMessage::NextMonth],
            ),
            (
                IcedDatePickerEvent::PreviousMonth,
                vec![DatePickerMessage::PreviousMonth],
            ),
            (
                IcedDatePickerEvent::DayPressed {
                    date: target,
                    generation,
                },
                vec![
                    DatePickerMessage::FocusDate {
                        date: target,
                        generation,
                    },
                    DatePickerMessage::Activate,
                ],
            ),
            (
                IcedDatePickerEvent::Confirm,
                vec![DatePickerMessage::Confirm],
            ),
        ];
        for (event, messages) in script {
            let through_adapter = adapter.handle_event(event);
            let mut last = None;
            for message in messages {
                last = Some(reduce_date_picker(&mut direct, message));
            }
            let through_reducer = last.expect("each event maps to at least one message");
            assert_eq!(through_adapter, through_reducer, "{event:?}");
            assert_eq!(adapter.state(), &direct, "{event:?}");
        }
    }

    #[test]
    fn a_day_press_proposes_and_selection_waits_for_the_caller_commit() {
        let mut adapter = adapter();
        let target = date(2024, 3, 20);
        let generation = adapter.state().generation();

        let pressed = adapter.handle_event(IcedDatePickerEvent::DayPressed {
            date: target,
            generation,
        });
        assert_eq!(pressed.kind, DatePickerTransitionKind::Accepted);
        assert_eq!(
            pressed.intents,
            vec![DatePickerIntent::SelectionProposed(target)]
        );
        assert_eq!(
            adapter.state().active(),
            target,
            "focus moves with the press"
        );
        assert_eq!(
            adapter.state().selected(),
            None,
            "the caller has not committed"
        );

        let committed = adapter.commit_selection(target, generation);
        assert_eq!(
            committed.intents,
            vec![DatePickerIntent::SelectionCommitted(target)]
        );
        assert_eq!(adapter.state().selected(), Some(target));
    }

    #[test]
    fn a_press_built_for_an_older_generation_is_rejected_and_preserves_state() {
        let mut adapter = adapter();
        let stale = IcedDatePickerEvent::DayPressed {
            date: date(2024, 3, 20),
            generation: adapter.state().generation(),
        };
        let replaced = adapter.replace_facts(DatePickerFacts {
            generation: 2,
            ..facts()
        });
        assert_eq!(replaced.kind, DatePickerTransitionKind::Accepted);
        let before = adapter.clone();

        let outcome = adapter.handle_event(stale);
        assert_eq!(outcome.kind, DatePickerTransitionKind::Rejected);
        assert!(outcome.intents.is_empty(), "a stale press proposes nothing");
        assert_eq!(
            outcome.diagnostics[0].code,
            DatePickerDiagnosticCode::StaleGeneration
        );
        assert_eq!(adapter, before);
    }

    #[test]
    fn a_press_outside_the_accepted_bounds_is_rejected_and_preserves_state() {
        let mut adapter = adapter();
        let before = adapter.clone();
        let outcome = adapter.handle_event(IcedDatePickerEvent::DayPressed {
            date: date(2024, 3, 1),
            generation: adapter.state().generation(),
        });
        assert_eq!(outcome.kind, DatePickerTransitionKind::Rejected);
        assert_eq!(
            outcome.diagnostics[0].code,
            DatePickerDiagnosticCode::DateOutOfRange
        );
        assert_eq!(adapter, before);
    }

    #[test]
    fn malformed_facts_return_the_shared_diagnostic() {
        let reversed = DatePickerFacts {
            minimum: Some(date(2024, 3, 25)),
            maximum: Some(date(2024, 3, 5)),
            ..facts()
        };
        let error = IcedDatePickerAdapter::new(reversed, DatePickerPolicy::default())
            .expect_err("reversed bounds are rejected");
        assert_eq!(error.code, DatePickerDiagnosticCode::ReversedBounds);

        let mut adapter = adapter();
        let before = adapter.clone();
        let non_monotonic = adapter.replace_facts(facts());
        assert_eq!(non_monotonic.kind, DatePickerTransitionKind::Rejected);
        assert_eq!(
            non_monotonic.diagnostics[0].code,
            DatePickerDiagnosticCode::NonMonotonicGeneration
        );
        assert_eq!(adapter, before);
    }

    #[test]
    fn every_enabled_day_is_reachable_and_nothing_else_publishes() {
        let adapter = adapter();
        let generation = adapter.state().generation();
        let mut surface = surface();
        let mut enabled = 0;
        let mut disabled = 0;
        let mut blank = 0;
        for slot in adapter.projection().slots {
            let published = press_at(&mut surface, &adapter, cell_center(slot.index));
            match slot.day {
                Some(day) if !day.is_disabled => {
                    enabled += 1;
                    assert_eq!(
                        published,
                        vec![IcedDatePickerEvent::DayPressed {
                            date: day.date,
                            generation,
                        }],
                        "slot {}",
                        slot.index
                    );
                }
                Some(_) => {
                    disabled += 1;
                    assert!(published.is_empty(), "disabled slot {}", slot.index);
                }
                None => {
                    blank += 1;
                    assert!(published.is_empty(), "blank slot {}", slot.index);
                }
            }
        }
        assert_eq!(enabled, 21, "March 5 through March 25 are enabled");
        assert_eq!(
            disabled, 10,
            "days outside the bounds are visible but inert"
        );
        assert_eq!(blank, 11, "leading and trailing slots are spacers");
    }

    #[test]
    fn month_and_confirm_controls_publish_their_events() {
        let adapter = adapter();
        let mut surface = surface();
        let header_y = HEADER_HEIGHT / 2.0;
        let footer_y = HEADER_HEIGHT + WEEKDAY_HEIGHT + CELL_HEIGHT * 6.0 + FOOTER_HEIGHT / 2.0;
        assert_eq!(
            press_at(
                &mut surface,
                &adapter,
                Point::new(CELL_WIDTH / 2.0, header_y)
            ),
            vec![IcedDatePickerEvent::PreviousMonth]
        );
        assert_eq!(
            press_at(
                &mut surface,
                &adapter,
                Point::new(VIEW_WIDTH - CELL_WIDTH / 2.0, header_y)
            ),
            vec![IcedDatePickerEvent::NextMonth]
        );
        assert_eq!(
            press_at(
                &mut surface,
                &adapter,
                Point::new(VIEW_WIDTH / 2.0, footer_y)
            ),
            vec![IcedDatePickerEvent::Confirm]
        );
    }

    #[test]
    fn confirm_reports_the_selected_date_then_requests_close() {
        let mut adapter = adapter();
        let target = date(2024, 3, 18);
        let _ = adapter.commit_selection(target, adapter.state().generation());
        let confirmed = adapter.handle_event(IcedDatePickerEvent::Confirm);
        assert_eq!(
            confirmed.intents,
            vec![
                DatePickerIntent::Confirmed(target),
                DatePickerIntent::CloseRequested
            ]
        );
    }

    #[test]
    fn the_view_is_deterministic_and_reflects_active_and_selected() {
        let mut adapter = adapter();
        let base = render_hash(&adapter);
        assert_eq!(base, render_hash(&adapter), "rendering is deterministic");

        let _ = adapter.handle_keystroke(&stroke(LogicalKey::ArrowRight));
        let moved = render_hash(&adapter);
        assert_ne!(base, moved, "the focus ring follows the active date");

        let _ = adapter.commit_selection(date(2024, 3, 22), adapter.state().generation());
        let selected = render_hash(&adapter);
        assert_ne!(moved, selected, "the selected date is filled");
    }

    /// Holds the active and selected date fixed on the 15th and moves only today, so
    /// a difference in pixels can come from nothing but the today outline.
    #[test]
    fn today_is_outlined_where_it_falls_and_only_there() {
        let with_today = |today: CalDate| {
            IcedDatePickerAdapter::new(
                DatePickerFacts {
                    today,
                    selected: Some(date(2024, 3, 15)),
                    ..facts()
                },
                DatePickerPolicy::default(),
            )
            .expect("fixture facts")
        };
        let on_the_eighth = render_hash(&with_today(date(2024, 3, 8)));
        let on_the_ninth = render_hash(&with_today(date(2024, 3, 9)));
        let outside_the_month = render_hash(&with_today(date(2024, 4, 2)));
        assert_ne!(on_the_eighth, on_the_ninth, "the outline follows today");
        assert_ne!(on_the_eighth, outside_the_month, "today in view is marked");
        assert_ne!(on_the_ninth, outside_the_month, "today in view is marked");
    }

    #[test]
    fn policy_changes_reach_the_shared_reducer_and_reshape_the_grid() {
        let mut adapter = adapter();
        let monday = adapter.projection().weekdays[0].label.clone();
        let policy = DatePickerPolicy {
            bounds: DateBoundsPolicy::Reject,
            external_sync: ExternalDateSyncPolicy::SelectedOnly,
            week_start: WeekStart::Sunday,
        };
        let changed = adapter.replace_policy(policy, adapter.state().generation());
        assert_eq!(changed.kind, DatePickerTransitionKind::Accepted);
        assert_ne!(adapter.projection().weekdays[0].label, monday);
        assert_eq!(adapter.state().policy(), policy);

        let stale = adapter.replace_policy(DatePickerPolicy::default(), 99);
        assert_eq!(stale.kind, DatePickerTransitionKind::Rejected);
        assert_eq!(adapter.state().policy(), policy);
    }

    #[test]
    fn the_shared_semantic_snapshot_projects_every_node_by_identity_in_every_state() {
        let mut adapter = adapter();
        for step in 0..2 {
            let shared = adapter.projection().semantics;
            let projected = adapter.semantics();
            assert!(!shared.nodes.is_empty(), "step {step}");
            assert!(
                projected.issues.is_empty(),
                "step {step}: {:?}",
                projected.issues
            );
            assert_eq!(
                projected.nodes,
                ratcore::focus::project_semantic_summary(
                    &shared,
                    ratcore::focus::SemanticRendererTarget::IcedNative
                )
                .nodes,
                "step {step}: the adapter projects its own current snapshot"
            );
            assert_eq!(projected.limitation, crate::semantics::LIMITATION);
            let _ = adapter.handle_keystroke(&stroke(LogicalKey::ArrowRight));
        }
    }
}

#[cfg(test)]
mod target_size_tests {
    use super::*;

    #[test]
    fn date_picker_cells_meet_the_wcag_minimum_target() {
        assert!(CELL_WIDTH >= 24.0, "cell width {CELL_WIDTH}");
        assert!(CELL_HEIGHT >= 24.0, "cell height {CELL_HEIGHT}");
        assert!(WEEKDAY_HEIGHT >= 24.0, "weekday height {WEEKDAY_HEIGHT}");
    }
}
