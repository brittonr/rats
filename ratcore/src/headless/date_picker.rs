//! Renderer-neutral date-picker interaction model and calendar projection.

use crate::caldate::CalDate;

// r[impl date_picker_model.model]
// r[impl date_picker_model.reducer]
// r[impl date_picker_model.policy]
// r[impl date_picker_model.projection]
// r[impl date_picker_model.boundary]

/// Fixed number of slots in a six-week calendar grid.
pub const DATE_PICKER_SLOT_COUNT: usize = 42;

/// First weekday shown in the calendar projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeekStart {
    /// Monday is column one.
    Monday,
    /// Sunday is column one.
    Sunday,
}

impl WeekStart {
    const fn weekday_index(self) -> u32 {
        match self {
            Self::Monday => 0,
            Self::Sunday => 6,
        }
    }
}

/// Navigation behavior when a candidate crosses accepted bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateBoundsPolicy {
    /// Keep the nearest accepted bound.
    Clamp,
    /// Reject the message and preserve state.
    Reject,
}

/// Synchronization behavior for caller-selected value replacement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalDateSyncPolicy {
    /// Synchronize active and displayed month when the selected value changes.
    ActiveAndDisplay,
    /// Synchronize selected value only.
    SelectedOnly,
}

/// Explicit date-picker interaction policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatePickerPolicy {
    /// Date-boundary navigation behavior.
    pub bounds: DateBoundsPolicy,
    /// Caller-selected value synchronization behavior.
    pub external_sync: ExternalDateSyncPolicy,
    /// Weekday shown in the first calendar column.
    pub week_start: WeekStart,
}

impl Default for DatePickerPolicy {
    fn default() -> Self {
        Self {
            bounds: DateBoundsPolicy::Clamp,
            external_sync: ExternalDateSyncPolicy::ActiveAndDisplay,
            week_start: WeekStart::Monday,
        }
    }
}

/// Atomic caller-supplied date facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatePickerFacts {
    /// Explicit current date. Ratcore never reads a clock.
    pub today: CalDate,
    /// Optional minimum selectable date.
    pub minimum: Option<CalDate>,
    /// Optional maximum selectable date.
    pub maximum: Option<CalDate>,
    /// Caller-controlled accepted selection.
    pub selected: Option<CalDate>,
    /// Monotonic caller input generation.
    pub generation: u64,
}

/// Accepted renderer-neutral date-picker state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatePickerState {
    active: CalDate,
    displayed: CalDate,
    facts: DatePickerFacts,
    policy: DatePickerPolicy,
}

impl DatePickerState {
    /// Validates and accepts initial date-picker facts.
    pub fn new(
        facts: DatePickerFacts,
        policy: DatePickerPolicy,
    ) -> Result<Self, DatePickerDiagnostic> {
        validate_facts(&facts)?;
        let active = facts
            .selected
            .unwrap_or_else(|| clamp_date(&facts, facts.today));
        Ok(Self {
            active,
            displayed: active.first_of_month(),
            facts,
            policy,
        })
    }

    /// Returns the keyboard or pointer active date.
    #[must_use]
    pub const fn active(&self) -> CalDate {
        self.active
    }

    /// Returns the first day of the displayed month.
    #[must_use]
    pub const fn displayed(&self) -> CalDate {
        self.displayed
    }

    /// Returns the caller-controlled selected date.
    #[must_use]
    pub const fn selected(&self) -> Option<CalDate> {
        self.facts.selected
    }

    /// Returns all accepted caller date facts.
    #[must_use]
    pub const fn facts(&self) -> DatePickerFacts {
        self.facts
    }

    /// Returns explicit today.
    #[must_use]
    pub const fn today(&self) -> CalDate {
        self.facts.today
    }

    /// Returns accepted input generation.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.facts.generation
    }

    /// Returns explicit policy.
    #[must_use]
    pub const fn policy(&self) -> DatePickerPolicy {
        self.policy
    }
}

/// Renderer-neutral date-picker message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatePickerMessage {
    /// Move active date one day earlier.
    PreviousDay,
    /// Move active date one day later.
    NextDay,
    /// Move active date one week earlier.
    PreviousWeek,
    /// Move active date one week later.
    NextWeek,
    /// Move active date one month earlier with short-month clamping.
    PreviousMonth,
    /// Move active date one month later with short-month clamping.
    NextMonth,
    /// Move active date to the first day of its month.
    FirstDayOfMonth,
    /// Move active date to the last day of its month.
    LastDayOfMonth,
    /// Focus one adapter-validated date.
    FocusDate {
        /// Stable validated date value.
        date: CalDate,
        /// Generation observed by the adapter.
        generation: u64,
    },
    /// Propose selection of active date.
    Activate,
    /// Accept one caller-controlled selection proposal.
    CommitSelection {
        /// Accepted caller date.
        date: CalDate,
        /// Generation observed by the caller.
        generation: u64,
    },
    /// Propose confirmation of the current selected or active date.
    Confirm,
    /// Propose cancellation and close.
    Cancel,
    /// Atomically replace caller date facts.
    ReplaceFacts(DatePickerFacts),
    /// Replace policy against the current generation.
    ReplacePolicy {
        /// New explicit policy.
        policy: DatePickerPolicy,
        /// Generation observed by the caller.
        generation: u64,
    },
}

/// Typed output requiring caller handling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatePickerIntent {
    /// Ask the caller to validate and commit a date selection.
    SelectionProposed(CalDate),
    /// Notify that the caller-controlled selection was committed.
    SelectionCommitted(CalDate),
    /// Ask the caller to confirm one date.
    Confirmed(CalDate),
    /// Ask the caller to cancel the date picker.
    Cancelled,
    /// Ask the component owner to close after a terminal outcome.
    CloseRequested,
}

/// Transition classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatePickerTransitionKind {
    /// Accepted state or caller output changed.
    Accepted,
    /// Valid message changed no state.
    Ignored,
    /// Invalid message preserved state.
    Rejected,
}

/// Complete deterministic transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatePickerTransition {
    /// Accepted, ignored, or rejected classification.
    pub kind: DatePickerTransitionKind,
    /// Ordered caller outputs.
    pub intents: Vec<DatePickerIntent>,
    /// Deterministic diagnostics.
    pub diagnostics: Vec<DatePickerDiagnostic>,
}

/// Stable date-picker diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DatePickerDiagnosticCode {
    /// Minimum date is later than maximum date.
    ReversedBounds,
    /// A date is outside accepted bounds.
    DateOutOfRange,
    /// Message generation differs from accepted facts.
    StaleGeneration,
    /// Replacement generation is not newer.
    NonMonotonicGeneration,
}

/// One deterministic diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatePickerDiagnostic {
    /// Stable diagnostic code.
    pub code: DatePickerDiagnosticCode,
    /// Bounded field or date subject.
    pub subject: String,
}

impl DatePickerDiagnostic {
    fn new(code: DatePickerDiagnosticCode, subject: &str) -> Self {
        Self {
            code,
            subject: subject.chars().take(64).collect(),
        }
    }
}

/// Applies one semantic date-picker message.
#[must_use]
pub fn reduce_date_picker(
    state: &mut DatePickerState,
    message: DatePickerMessage,
) -> DatePickerTransition {
    match message {
        DatePickerMessage::PreviousDay => navigate(state, state.active.prev_day()),
        DatePickerMessage::NextDay => navigate(state, state.active.next_day()),
        DatePickerMessage::PreviousWeek => navigate(state, state.active.add_days(-7)),
        DatePickerMessage::NextWeek => navigate(state, state.active.add_days(7)),
        DatePickerMessage::PreviousMonth => navigate(state, state.active.prev_month()),
        DatePickerMessage::NextMonth => navigate(state, state.active.next_month()),
        DatePickerMessage::FirstDayOfMonth => navigate(state, state.active.first_of_month()),
        DatePickerMessage::LastDayOfMonth => {
            let date = CalDate::new(
                state.active.year(),
                state.active.month(),
                state.active.days_in_month(),
            )
            .expect("accepted month has a valid final date");
            navigate(state, date)
        }
        DatePickerMessage::FocusDate { date, generation } => {
            if generation != state.generation() {
                return rejected(DatePickerDiagnosticCode::StaleGeneration, &date.format());
            }
            if !in_bounds(&state.facts, date) {
                return rejected(DatePickerDiagnosticCode::DateOutOfRange, &date.format());
            }
            navigate(state, date)
        }
        DatePickerMessage::Activate => {
            accepted(vec![DatePickerIntent::SelectionProposed(state.active)])
        }
        DatePickerMessage::CommitSelection { date, generation } => {
            if generation != state.generation() {
                return rejected(DatePickerDiagnosticCode::StaleGeneration, &date.format());
            }
            if !in_bounds(&state.facts, date) {
                return rejected(DatePickerDiagnosticCode::DateOutOfRange, &date.format());
            }
            state.facts.selected = Some(date);
            if state.policy.external_sync == ExternalDateSyncPolicy::ActiveAndDisplay {
                state.active = date;
                state.displayed = date.first_of_month();
            }
            accepted(vec![DatePickerIntent::SelectionCommitted(date)])
        }
        DatePickerMessage::Confirm => {
            let date = state.selected().unwrap_or(state.active);
            accepted(vec![
                DatePickerIntent::Confirmed(date),
                DatePickerIntent::CloseRequested,
            ])
        }
        DatePickerMessage::Cancel => accepted(vec![
            DatePickerIntent::Cancelled,
            DatePickerIntent::CloseRequested,
        ]),
        DatePickerMessage::ReplaceFacts(facts) => replace_facts(state, facts),
        DatePickerMessage::ReplacePolicy { policy, generation } => {
            if generation != state.generation() {
                return rejected(DatePickerDiagnosticCode::StaleGeneration, "policy");
            }
            if state.policy == policy {
                ignored()
            } else {
                state.policy = policy;
                accepted(vec![])
            }
        }
    }
}

fn navigate(state: &mut DatePickerState, candidate: CalDate) -> DatePickerTransition {
    let next = if in_bounds(&state.facts, candidate) {
        candidate
    } else if state.policy.bounds == DateBoundsPolicy::Reject {
        return rejected(
            DatePickerDiagnosticCode::DateOutOfRange,
            &candidate.format(),
        );
    } else {
        clamp_date(&state.facts, candidate)
    };
    if state.active == next {
        return ignored();
    }
    state.active = next;
    state.displayed = next.first_of_month();
    accepted(vec![])
}

fn replace_facts(state: &mut DatePickerState, facts: DatePickerFacts) -> DatePickerTransition {
    if facts.generation <= state.generation() {
        return rejected(DatePickerDiagnosticCode::NonMonotonicGeneration, "facts");
    }
    if let Err(diagnostic) = validate_facts(&facts) {
        return DatePickerTransition {
            kind: DatePickerTransitionKind::Rejected,
            intents: vec![],
            diagnostics: vec![diagnostic],
        };
    }
    let selected = facts.selected;
    let mut active = state.active;
    if state.policy.external_sync == ExternalDateSyncPolicy::ActiveAndDisplay
        && selected != state.facts.selected
        && let Some(selected) = selected
    {
        active = selected;
    }
    active = clamp_date(&facts, active);
    state.facts = facts;
    state.active = active;
    state.displayed = active.first_of_month();
    accepted(vec![])
}

fn validate_facts(facts: &DatePickerFacts) -> Result<(), DatePickerDiagnostic> {
    if let (Some(minimum), Some(maximum)) = (facts.minimum, facts.maximum)
        && minimum > maximum
    {
        return Err(DatePickerDiagnostic::new(
            DatePickerDiagnosticCode::ReversedBounds,
            "bounds",
        ));
    }
    if let Some(date) = facts.selected
        && !in_bounds(facts, date)
    {
        return Err(DatePickerDiagnostic::new(
            DatePickerDiagnosticCode::DateOutOfRange,
            &date.format(),
        ));
    }
    Ok(())
}

fn in_bounds(facts: &DatePickerFacts, date: CalDate) -> bool {
    facts.minimum.is_none_or(|minimum| date >= minimum)
        && facts.maximum.is_none_or(|maximum| date <= maximum)
}

fn clamp_date(facts: &DatePickerFacts, date: CalDate) -> CalDate {
    let date = facts.minimum.map_or(date, |minimum| date.max(minimum));
    facts.maximum.map_or(date, |maximum| date.min(maximum))
}

fn accepted(intents: Vec<DatePickerIntent>) -> DatePickerTransition {
    DatePickerTransition {
        kind: DatePickerTransitionKind::Accepted,
        intents,
        diagnostics: vec![],
    }
}
fn ignored() -> DatePickerTransition {
    DatePickerTransition {
        kind: DatePickerTransitionKind::Ignored,
        intents: vec![],
        diagnostics: vec![],
    }
}
fn rejected(code: DatePickerDiagnosticCode, subject: &str) -> DatePickerTransition {
    DatePickerTransition {
        kind: DatePickerTransitionKind::Rejected,
        intents: vec![],
        diagnostics: vec![DatePickerDiagnostic::new(code, subject)],
    }
}

/// Complete calendar view and semantic projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatePickerProjection {
    /// Stable calendar root part.
    pub calendar: DatePickerCalendarPart,
    /// Weekday labels in policy order.
    pub weekdays: Vec<DatePickerWeekdayPart>,
    /// Fixed six-week grid slots.
    pub slots: Vec<DatePickerSlotPart>,
    /// Canonical semantic tree from the same slots.
    pub semantics: crate::attention_core::SemanticSnapshot,
}

/// Named calendar root projection part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatePickerCalendarPart {
    /// Stable semantic root identity.
    pub semantic_id: String,
    /// Non-localized English month label.
    pub month_label: String,
    /// Active semantic descendant.
    pub active_descendant: String,
}

/// One weekday header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatePickerWeekdayPart {
    /// Zero-based calendar column.
    pub column: usize,
    /// Stable non-localized short label.
    pub label: String,
}

/// One fixed calendar grid slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatePickerSlotPart {
    /// Zero-based slot index.
    pub index: usize,
    /// One-based row position.
    pub row: u64,
    /// One-based column position.
    pub column: u64,
    /// Current-month day cell, or a leading/trailing blank.
    pub day: Option<DatePickerDayPart>,
}

/// One projected current-month date cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatePickerDayPart {
    /// Validated date.
    pub date: CalDate,
    /// Stable semantic identity.
    pub semantic_id: String,
    /// Day label.
    pub label: String,
    /// True for explicit today.
    pub is_today: bool,
    /// True for caller-controlled selected value.
    pub is_selected: bool,
    /// True for active identity.
    pub is_active: bool,
    /// True when date is outside accepted bounds.
    pub is_disabled: bool,
    /// Eligible semantic actions.
    pub actions: Vec<DatePickerAction>,
}

/// Eligible projected date-cell action.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DatePickerAction {
    /// Focus this date.
    Focus,
    /// Propose this date for selection.
    Select,
    /// Activate this date.
    Activate,
}

/// Projects one fixed calendar grid and semantic tree.
#[must_use]
pub fn project_date_picker(state: &DatePickerState) -> DatePickerProjection {
    let first = state.displayed;
    let leading = (first.weekday() + 7 - state.policy.week_start.weekday_index()) % 7;
    let weekdays = weekday_labels(state.policy.week_start)
        .iter()
        .enumerate()
        .map(|(column, label)| DatePickerWeekdayPart {
            column,
            label: (*label).to_string(),
        })
        .collect();
    let mut slots = Vec::with_capacity(DATE_PICKER_SLOT_COUNT);
    for index in 0..DATE_PICKER_SLOT_COUNT {
        let offset = u32::try_from(index).unwrap_or(u32::MAX);
        let day_number = offset
            .checked_sub(leading)
            .and_then(|value| value.checked_add(1));
        let day = day_number
            .filter(|day| *day <= first.days_in_month())
            .map(|day| {
                let date = CalDate::new(first.year(), first.month(), day)
                    .expect("projection day is inside accepted month");
                let is_disabled = !in_bounds(&state.facts, date);
                DatePickerDayPart {
                    date,
                    semantic_id: semantic_date_id(date),
                    label: day.to_string(),
                    is_today: date == state.today(),
                    is_selected: state.selected() == Some(date),
                    is_active: state.active == date,
                    is_disabled,
                    actions: if is_disabled {
                        vec![]
                    } else {
                        vec![
                            DatePickerAction::Focus,
                            DatePickerAction::Select,
                            DatePickerAction::Activate,
                        ]
                    },
                }
            });
        slots.push(DatePickerSlotPart {
            index,
            row: u64::try_from(index / 7).unwrap_or(u64::MAX) + 1,
            column: u64::try_from(index % 7).unwrap_or(u64::MAX) + 1,
            day,
        });
    }
    let calendar = DatePickerCalendarPart {
        semantic_id: DATE_PICKER_ROOT_ID.to_string(),
        month_label: format!("{} {}", first.month_name(), first.year()),
        active_descendant: semantic_date_id(state.active),
    };
    let semantics = date_picker_semantics(state, &calendar, &slots);
    DatePickerProjection {
        calendar,
        weekdays,
        slots,
        semantics,
    }
}

fn weekday_labels(week_start: WeekStart) -> [&'static str; 7] {
    match week_start {
        WeekStart::Monday => ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
        WeekStart::Sunday => ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"],
    }
}

fn date_picker_semantics(
    state: &DatePickerState,
    calendar: &DatePickerCalendarPart,
    slots: &[DatePickerSlotPart],
) -> crate::attention_core::SemanticSnapshot {
    use crate::attention_core::{
        SemanticAction, SemanticCollection, SemanticFocusLink, SemanticGeneration, SemanticNode,
        SemanticRole, SemanticSnapshot, SemanticStateKind, SemanticSurface,
    };
    let surface_id = "surface.headless-date-picker";
    let mut nodes = vec![SemanticNode::new(
        &calendar.semantic_id,
        surface_id,
        SemanticRole::Grid,
        &calendar.month_label,
    )];
    let mut focus_links = Vec::new();
    for slot in slots {
        let Some(day) = &slot.day else { continue };
        let mut node = SemanticNode::new(
            &day.semantic_id,
            surface_id,
            SemanticRole::GridCell,
            &day.date.format(),
        )
        .child_of(
            &calendar.semantic_id,
            u64::try_from(slot.index).unwrap_or(u64::MAX),
        );
        node.state.selected = Some(day.is_selected);
        node.collection = Some(SemanticCollection {
            level: slot.row,
            position: slot.column,
            set_size: 7,
        });
        if day.is_disabled {
            node.state = node.state.with_flag(SemanticStateKind::Disabled);
        } else {
            node = node
                .with_action(
                    SemanticAction::Focus,
                    crate::nexus_core::ActionId::new(focus_action_id(day.date)),
                )
                .with_action(
                    SemanticAction::Select,
                    crate::nexus_core::ActionId::new(select_action_id(day.date)),
                )
                .with_action(
                    SemanticAction::Activate,
                    crate::nexus_core::ActionId::new(activate_action_id(day.date)),
                );
            focus_links.push(SemanticFocusLink {
                focus: crate::attention_core::FocusNodeId::new(focus_action_id(day.date)),
                semantic: day.semantic_id.clone().into(),
            });
        }
        nodes.push(node);
    }
    let mut snapshot = SemanticSnapshot::new(
        SemanticGeneration::new(state.generation()),
        vec![SemanticSurface::new(surface_id, &calendar.semantic_id)],
        nodes,
    );
    snapshot.focus_links = focus_links;
    snapshot
}

const DATE_PICKER_ROOT_ID: &str = "semantic.headless-date-picker.calendar";
fn semantic_date_id(date: CalDate) -> String {
    format!("semantic.headless-date-picker.date.{}", date.format())
}
fn focus_action_id(date: CalDate) -> String {
    format!("headless-date-picker.focus.{}", date.format())
}
fn select_action_id(date: CalDate) -> String {
    format!("headless-date-picker.select.{}", date.format())
}
fn activate_action_id(date: CalDate) -> String {
    format!("headless-date-picker.activate.{}", date.format())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> CalDate {
        CalDate::new(year, month, day).unwrap()
    }
    fn facts(selected: Option<CalDate>) -> DatePickerFacts {
        DatePickerFacts {
            today: date(2024, 2, 29),
            minimum: Some(date(2024, 1, 15)),
            maximum: Some(date(2026, 12, 15)),
            selected,
            generation: 1,
        }
    }
    fn state(selected: Option<CalDate>) -> DatePickerState {
        DatePickerState::new(facts(selected), DatePickerPolicy::default()).unwrap()
    }

    // r[verify date_picker_model.model.scenario]
    #[test]
    fn invalid_bounds_out_of_range_and_stale_replacement_preserve_state() {
        assert!(CalDate::new(2023, 2, 29).is_err());
        let mut state = state(Some(date(2024, 2, 29)));
        let before = state.clone();
        let invalid = DatePickerFacts {
            minimum: Some(date(2025, 1, 1)),
            maximum: Some(date(2024, 1, 1)),
            generation: 2,
            ..facts(Some(date(2024, 2, 29)))
        };
        let transition = reduce_date_picker(&mut state, DatePickerMessage::ReplaceFacts(invalid));
        assert_eq!(
            transition.diagnostics[0].code,
            DatePickerDiagnosticCode::ReversedBounds
        );
        assert_eq!(state, before);
        let stale = reduce_date_picker(
            &mut state,
            DatePickerMessage::FocusDate {
                date: date(2024, 3, 1),
                generation: 0,
            },
        );
        assert_eq!(
            stale.diagnostics[0].code,
            DatePickerDiagnosticCode::StaleGeneration
        );
        assert_eq!(state, before);
        let out_of_range = reduce_date_picker(
            &mut state,
            DatePickerMessage::FocusDate {
                date: date(2027, 1, 1),
                generation: 1,
            },
        );
        assert_eq!(
            out_of_range.diagnostics[0].code,
            DatePickerDiagnosticCode::DateOutOfRange
        );
        assert_eq!(state, before);
    }

    // r[verify date_picker_model.reducer.scenario]
    // r[verify date_picker_model.boundary.scenario]
    #[test]
    fn navigation_proposal_commit_confirm_and_cancel_have_explicit_order() {
        let mut state = state(Some(date(2024, 2, 29)));
        let _ = reduce_date_picker(&mut state, DatePickerMessage::NextMonth);
        assert_eq!(state.active(), date(2024, 3, 29));
        assert_eq!(state.selected(), Some(date(2024, 2, 29)));
        let proposal = reduce_date_picker(&mut state, DatePickerMessage::Activate);
        assert_eq!(
            proposal.intents,
            vec![DatePickerIntent::SelectionProposed(date(2024, 3, 29))]
        );
        assert_eq!(state.selected(), Some(date(2024, 2, 29)));
        let commit = reduce_date_picker(
            &mut state,
            DatePickerMessage::CommitSelection {
                date: date(2024, 3, 29),
                generation: 1,
            },
        );
        assert_eq!(
            commit.intents,
            vec![DatePickerIntent::SelectionCommitted(date(2024, 3, 29))]
        );
        let confirm = reduce_date_picker(&mut state, DatePickerMessage::Confirm);
        assert_eq!(
            confirm.intents,
            vec![
                DatePickerIntent::Confirmed(date(2024, 3, 29)),
                DatePickerIntent::CloseRequested
            ]
        );
        assert_eq!(
            reduce_date_picker(&mut state, DatePickerMessage::Cancel).intents,
            vec![
                DatePickerIntent::Cancelled,
                DatePickerIntent::CloseRequested
            ]
        );
    }

    #[test]
    fn day_week_month_short_month_year_edge_and_bounds_are_deterministic() {
        let mut navigation = state(Some(date(2024, 1, 31)));
        let _ = reduce_date_picker(&mut navigation, DatePickerMessage::NextMonth);
        assert_eq!(navigation.active(), date(2024, 2, 29));
        let _ = reduce_date_picker(&mut navigation, DatePickerMessage::PreviousDay);
        let _ = reduce_date_picker(&mut navigation, DatePickerMessage::NextWeek);
        assert_eq!(navigation.active(), date(2024, 3, 6));
        let _ = reduce_date_picker(&mut navigation, DatePickerMessage::FirstDayOfMonth);
        assert_eq!(navigation.active(), date(2024, 3, 1));
        let _ = reduce_date_picker(&mut navigation, DatePickerMessage::LastDayOfMonth);
        assert_eq!(navigation.active(), date(2024, 3, 31));

        let mut bounded = state(Some(date(2024, 1, 15)));
        let transition = reduce_date_picker(&mut bounded, DatePickerMessage::PreviousDay);
        assert_eq!(transition.kind, DatePickerTransitionKind::Ignored);
        assert_eq!(bounded.active(), date(2024, 1, 15));

        let edge_policy = DatePickerPolicy::default();
        let mut first_year = DatePickerState::new(
            DatePickerFacts {
                today: date(1, 1, 1),
                minimum: None,
                maximum: None,
                selected: Some(date(1, 1, 1)),
                generation: 1,
            },
            edge_policy,
        )
        .unwrap();
        assert_eq!(
            reduce_date_picker(&mut first_year, DatePickerMessage::PreviousMonth).kind,
            DatePickerTransitionKind::Ignored
        );
        let mut last_year = DatePickerState::new(
            DatePickerFacts {
                today: date(9_999, 12, 31),
                minimum: None,
                maximum: None,
                selected: Some(date(9_999, 12, 31)),
                generation: 1,
            },
            edge_policy,
        )
        .unwrap();
        assert_eq!(
            reduce_date_picker(&mut last_year, DatePickerMessage::NextMonth).kind,
            DatePickerTransitionKind::Ignored
        );
    }

    #[test]
    fn external_replacement_repairs_active_without_silent_commit() {
        let mut state = state(Some(date(2024, 6, 30)));
        let replacement = DatePickerFacts {
            today: date(2025, 1, 1),
            minimum: Some(date(2025, 1, 1)),
            maximum: Some(date(2025, 12, 31)),
            selected: None,
            generation: 2,
        };
        let _ = reduce_date_picker(&mut state, DatePickerMessage::ReplaceFacts(replacement));
        assert_eq!(state.active(), date(2025, 1, 1));
        assert_eq!(state.selected(), None);
    }

    #[test]
    fn unrelated_fact_replacement_preserves_browsing_but_bounds_and_selection_still_apply() {
        let mut state = state(Some(date(2024, 2, 29)));
        let _ = reduce_date_picker(&mut state, DatePickerMessage::NextMonth);
        assert_eq!(state.active(), date(2024, 3, 29));

        let new_today = DatePickerFacts {
            today: date(2024, 3, 1),
            generation: 2,
            ..state.facts()
        };
        let transition = reduce_date_picker(&mut state, DatePickerMessage::ReplaceFacts(new_today));
        assert_eq!(transition.kind, DatePickerTransitionKind::Accepted);
        assert_eq!(state.selected(), Some(date(2024, 2, 29)));
        assert_eq!(state.active(), date(2024, 3, 29));
        assert_eq!(state.displayed(), date(2024, 3, 1));
        let today_cell = project_date_picker(&state)
            .slots
            .into_iter()
            .filter_map(|slot| slot.day)
            .find(|day| day.date == date(2024, 3, 1))
            .expect("today is in the browsed month");
        assert!(today_cell.is_today);

        let narrowed_bounds = DatePickerFacts {
            maximum: Some(date(2024, 3, 15)),
            generation: 3,
            ..state.facts()
        };
        let _ = reduce_date_picker(&mut state, DatePickerMessage::ReplaceFacts(narrowed_bounds));
        assert_eq!(state.active(), date(2024, 3, 15));
        assert_eq!(state.displayed(), date(2024, 3, 1));

        let new_selection = DatePickerFacts {
            selected: Some(date(2024, 2, 20)),
            generation: 4,
            ..state.facts()
        };
        let _ = reduce_date_picker(&mut state, DatePickerMessage::ReplaceFacts(new_selection));
        assert_eq!(state.active(), date(2024, 2, 20));
        assert_eq!(state.displayed(), date(2024, 2, 1));
    }

    // r[verify date_picker_model.projection.scenario]
    #[test]
    fn projection_has_fixed_slots_labels_positions_actions_and_valid_semantics() {
        let state = state(Some(date(2024, 2, 29)));
        let projection = project_date_picker(&state);
        assert_eq!(projection.calendar.month_label, "February 2024");
        assert_eq!(projection.weekdays[0].label, "Mo");
        assert_eq!(projection.slots.len(), DATE_PICKER_SLOT_COUNT);
        let leap_day = projection
            .slots
            .iter()
            .find_map(|slot| {
                slot.day
                    .as_ref()
                    .filter(|day| day.date == date(2024, 2, 29))
            })
            .unwrap();
        assert!(leap_day.is_today && leap_day.is_selected && leap_day.is_active);
        assert_eq!(leap_day.actions.len(), 3);
        assert_eq!(
            projection.semantics.nodes[0].role,
            crate::attention_core::SemanticRole::Grid
        );
        assert!(projection.semantics.nodes.iter().skip(1).all(|node| {
            node.role == crate::attention_core::SemanticRole::GridCell && node.collection.is_some()
        }));
        assert!(
            crate::attention_core::validate_semantic_snapshot(&projection.semantics, None)
                .is_valid()
        );
    }

    #[test]
    fn sunday_start_and_disabled_bounds_use_same_grid_projection() {
        let bounded_facts = DatePickerFacts {
            today: date(2023, 12, 1),
            minimum: Some(date(2024, 2, 15)),
            maximum: Some(date(2024, 12, 15)),
            selected: Some(date(2024, 2, 29)),
            generation: 1,
        };
        let mut state = DatePickerState::new(bounded_facts, DatePickerPolicy::default()).unwrap();
        let _ = reduce_date_picker(
            &mut state,
            DatePickerMessage::ReplacePolicy {
                policy: DatePickerPolicy {
                    week_start: WeekStart::Sunday,
                    ..DatePickerPolicy::default()
                },
                generation: 1,
            },
        );
        let projection = project_date_picker(&state);
        assert_eq!(projection.weekdays[0].label, "Su");
        let first = projection
            .slots
            .iter()
            .find_map(|slot| slot.day.as_ref())
            .unwrap();
        assert_eq!(first.date, date(2024, 2, 1));
        assert!(first.is_disabled);
        assert!(first.actions.is_empty());
    }
}
