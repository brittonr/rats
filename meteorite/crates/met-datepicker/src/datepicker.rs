//! Calendar date picker Dioxus component.

use dioxus::prelude::*;
use ratcore::headless_components::{
    DatePickerFacts, DatePickerIntent, DatePickerMessage, DatePickerPolicy, DatePickerState, DatePickerTransition,
    DatePickerTransitionKind, WeekStart, project_date_picker, reduce_date_picker,
};

use crate::calendar::CalDate;

// r[impl date_picker_model.adapters]
// r[impl date_picker_model.component_boundary]

#[derive(Props, Clone, PartialEq)]
pub struct DatePickerProps {
    /// Caller-controlled selected date.
    #[props(default)]
    pub value: Option<CalDate>,
    /// Called after the reducer proposes an eligible date.
    pub on_change: EventHandler<CalDate>,
    /// Explicit current date. Defaults to a deterministic compatibility value.
    #[props(default)]
    pub today: Option<CalDate>,
    /// Optional minimum selectable date.
    #[props(default)]
    pub minimum: Option<CalDate>,
    /// Optional maximum selectable date.
    #[props(default)]
    pub maximum: Option<CalDate>,
    /// First weekday column.
    #[props(default = WeekStart::Monday)]
    pub week_start: WeekStart,
    /// Optional confirmation callback.
    #[props(default)]
    pub on_confirm: Option<EventHandler<CalDate>>,
    /// Optional cancellation callback.
    #[props(default)]
    pub on_cancel: Option<EventHandler<()>>,
    /// Optional close callback after confirmation or cancellation.
    #[props(default)]
    pub on_close: Option<EventHandler<()>>,
    /// Extra CSS class.
    #[props(default)]
    pub class: String,
}

#[component]
pub fn DatePicker(props: DatePickerProps) -> Element {
    let external = ControlledDateFacts {
        value: props.value,
        minimum: props.minimum,
        maximum: props.maximum,
        week_start: props.week_start,
        today: props.today.unwrap_or_else(|| CalDate::new(2026, 4, 1).expect("fallback date is valid")),
    };
    let mut interaction = use_signal(Interaction::default);
    let current = project_state(external, &interaction.read());
    let projection = project_date_picker(&current);
    let class = format!("met-datepicker {}", props.class);
    let on_change_key = props.on_change;
    let on_confirm_key = props.on_confirm;
    let on_cancel_key = props.on_cancel;
    let on_close_key = props.on_close;

    rsx! {
        div {
            class: "{class}",
            role: "grid",
            "aria-label": projection.calendar.month_label.clone(),
            "aria-activedescendant": projection.calendar.active_descendant.clone(),
            tabindex: "0",
            onkeydown: move |event: KeyboardEvent| {
                let message = match event.key() {
                    Key::ArrowLeft => Some(DatePickerMessage::PreviousDay),
                    Key::ArrowRight => Some(DatePickerMessage::NextDay),
                    Key::ArrowUp => Some(DatePickerMessage::PreviousWeek),
                    Key::ArrowDown => Some(DatePickerMessage::NextWeek),
                    Key::PageUp => Some(DatePickerMessage::PreviousMonth),
                    Key::PageDown => Some(DatePickerMessage::NextMonth),
                    Key::Home => Some(DatePickerMessage::FirstDayOfMonth),
                    Key::End => Some(DatePickerMessage::LastDayOfMonth),
                    Key::Enter => Some(DatePickerMessage::Activate),
                    Key::Character(ref value) if value == " " => Some(DatePickerMessage::Activate),
                    Key::Escape => Some(DatePickerMessage::Cancel),
                    _ => None,
                };
                if let Some(message) = message {
                    let (next, transition) = reduce_interaction(external, &interaction.peek(), |_| message);
                    interaction.set(next);
                    emit_outputs(transition, on_change_key, on_confirm_key, on_cancel_key, on_close_key);
                    event.prevent_default();
                }
            },
            div { class: "met-datepicker-header",
                button {
                    class: "met-datepicker-nav",
                    onclick: move |_| apply_message(external, interaction, DatePickerMessage::PreviousMonth),
                    "◂"
                }
                span { class: "met-datepicker-title", "{projection.calendar.month_label}" }
                button {
                    class: "met-datepicker-nav",
                    onclick: move |_| apply_message(external, interaction, DatePickerMessage::NextMonth),
                    "▸"
                }
            }
            div { class: "met-datepicker-grid",
                for header in projection.weekdays {
                    span { class: "met-datepicker-weekday", role: "columnheader", "{header.label}" }
                }
                for slot in projection.slots {
                    if let Some(day) = slot.day {
                        {
                            let mut cell_class = String::from("met-datepicker-day");
                            if day.is_selected { cell_class.push_str(" met-datepicker-day-selected"); }
                            if day.is_today { cell_class.push_str(" met-datepicker-day-today"); }
                            if day.date.weekday() >= 5 { cell_class.push_str(" met-datepicker-day-weekend"); }
                            if day.is_active { cell_class.push_str(" met-datepicker-day-active"); }
                            let date = day.date;
                            let on_change_pointer = props.on_change;
                            rsx! {
                                button {
                                    id: "{day.semantic_id}",
                                    class: "{cell_class}",
                                    role: "gridcell",
                                    disabled: day.is_disabled,
                                    "aria-rowindex": slot.row,
                                    "aria-colindex": slot.column,
                                    "aria-selected": day.is_selected,
                                    "aria-current": if day.is_today { "date" } else { "false" },
                                    tabindex: if day.is_active { "0" } else { "-1" },
                                    onfocus: move |_| {
                                        let (next, _) = reduce_interaction(external, &interaction.peek(), |generation| {
                                            DatePickerMessage::FocusDate { date, generation }
                                        });
                                        interaction.set(next);
                                    },
                                    onclick: move |_| {
                                        let (next, transition) = reduce_pointer(external, &interaction.peek(), date);
                                        interaction.set(next);
                                        emit_outputs(transition, on_change_pointer, None, None, None);
                                    },
                                    "{day.label}"
                                }
                            }
                        }
                    } else {
                        span { class: "met-datepicker-blank", role: "presentation" }
                    }
                }
            }
            if props.on_confirm.is_some() {
                button {
                    class: "met-datepicker-confirm",
                    onclick: move |_| {
                        let (next, transition) = reduce_interaction(external, &interaction.peek(), |_| DatePickerMessage::Confirm);
                        interaction.set(next);
                        emit_outputs(transition, props.on_change, props.on_confirm, props.on_cancel, props.on_close);
                    },
                    "Confirm"
                }
            }
        }
    }
}

/// The caller-controlled calendar facts, copied out of the props so the same
/// values can be used during render and in event closures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ControlledDateFacts {
    value: Option<CalDate>,
    minimum: Option<CalDate>,
    maximum: Option<CalDate>,
    week_start: WeekStart,
    today: CalDate,
}

/// Local state the caller does not own: the active date and the caller value it
/// was derived against.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Interaction {
    active: Option<CalDate>,
    seen_value: Option<CalDate>,
}

impl Interaction {
    fn from_state(state: &DatePickerState) -> Self {
        Self {
            active: Some(state.active()),
            seen_value: state.selected(),
        }
    }
}

fn controlled_policy(week_start: WeekStart) -> DatePickerPolicy {
    DatePickerPolicy {
        week_start,
        ..DatePickerPolicy::default()
    }
}

fn controlled_facts(
    today: CalDate,
    minimum: Option<CalDate>,
    maximum: Option<CalDate>,
    selected: Option<CalDate>,
) -> DatePickerFacts {
    DatePickerFacts {
        today,
        minimum,
        maximum,
        selected,
        generation: 1,
    }
}

/// Rebuilds the reducer state from the controlled facts and the local active
/// date. A changed caller value moves the active date to that value; an
/// unchanged value keeps the date the user navigated to.
fn project_state(external: ControlledDateFacts, interaction: &Interaction) -> DatePickerState {
    let policy = controlled_policy(external.week_start);
    let mut state = DatePickerState::new(
        controlled_facts(external.today, external.minimum, external.maximum, external.value),
        policy,
    )
    .or_else(|_| {
        DatePickerState::new(controlled_facts(external.today, external.minimum, external.maximum, None), policy)
    })
    .or_else(|_| DatePickerState::new(controlled_facts(external.today, None, None, None), policy))
    .expect("unbounded fallback facts are valid");

    let target_active = if external.value != interaction.seen_value {
        external.value.or(interaction.active)
    } else {
        interaction.active
    };
    if let Some(date) = target_active {
        let generation = state.generation();
        let _ = reduce_date_picker(&mut state, DatePickerMessage::FocusDate { date, generation });
    }
    state
}

/// Applies one message against the props-derived state of this render.
fn reduce_interaction(
    external: ControlledDateFacts,
    interaction: &Interaction,
    message: impl FnOnce(u64) -> DatePickerMessage,
) -> (Interaction, DatePickerTransition) {
    let mut state = project_state(external, interaction);
    let generation = state.generation();
    let transition = reduce_date_picker(&mut state, message(generation));
    (Interaction::from_state(&state), transition)
}

/// Focuses one day and activates it against the props-derived state.
fn reduce_pointer(
    external: ControlledDateFacts,
    interaction: &Interaction,
    date: CalDate,
) -> (Interaction, DatePickerTransition) {
    let mut state = project_state(external, interaction);
    let generation = state.generation();
    let focus = reduce_date_picker(&mut state, DatePickerMessage::FocusDate { date, generation });
    let transition = if focus.kind == DatePickerTransitionKind::Rejected {
        focus
    } else {
        reduce_date_picker(&mut state, DatePickerMessage::Activate)
    };
    (Interaction::from_state(&state), transition)
}

fn apply_message(external: ControlledDateFacts, mut interaction: Signal<Interaction>, message: DatePickerMessage) {
    let (next, _) = reduce_interaction(external, &interaction.peek(), |_| message);
    interaction.set(next);
}

#[cfg(test)]
fn dispatch_browser_message(state: &mut DatePickerState, message: DatePickerMessage) -> DatePickerTransition {
    reduce_date_picker(state, message)
}

#[cfg(test)]
fn dispatch_browser_pointer(state: &mut DatePickerState, date: CalDate, generation: u64) -> DatePickerTransition {
    let focus = dispatch_browser_message(state, DatePickerMessage::FocusDate { date, generation });
    if focus.kind == DatePickerTransitionKind::Rejected {
        focus
    } else {
        dispatch_browser_message(state, DatePickerMessage::Activate)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BrowserDatePickerOutput {
    Change(CalDate),
    Confirm(CalDate),
    Cancel,
    Close,
}

fn browser_outputs(transition: DatePickerTransition) -> Vec<BrowserDatePickerOutput> {
    transition
        .intents
        .into_iter()
        .filter_map(|intent| match intent {
            DatePickerIntent::SelectionProposed(date) => Some(BrowserDatePickerOutput::Change(date)),
            DatePickerIntent::Confirmed(date) => Some(BrowserDatePickerOutput::Confirm(date)),
            DatePickerIntent::Cancelled => Some(BrowserDatePickerOutput::Cancel),
            DatePickerIntent::CloseRequested => Some(BrowserDatePickerOutput::Close),
            DatePickerIntent::SelectionCommitted(_) => None,
        })
        .collect()
}

fn emit_outputs(
    transition: DatePickerTransition,
    on_change: EventHandler<CalDate>,
    on_confirm: Option<EventHandler<CalDate>>,
    on_cancel: Option<EventHandler<()>>,
    on_close: Option<EventHandler<()>>,
) {
    for output in browser_outputs(transition) {
        match output {
            BrowserDatePickerOutput::Change(date) => on_change.call(date),
            BrowserDatePickerOutput::Confirm(date) => {
                if let Some(handler) = on_confirm {
                    handler.call(date);
                }
            }
            BrowserDatePickerOutput::Cancel => {
                if let Some(handler) = on_cancel {
                    handler.call(());
                }
            }
            BrowserDatePickerOutput::Close => {
                if let Some(handler) = on_close {
                    handler.call(());
                }
            }
        }
    }
}

#[cfg(test)]
mod adapter_tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> CalDate {
        CalDate::new(year, month, day).unwrap()
    }

    // r[verify date_picker_model.adapters.scenario]
    // r[verify date_picker_model.component_boundary.scenario]
    #[test]
    fn browser_sequence_navigates_before_proposal_and_waits_for_external_commit() {
        let initial = date(2024, 1, 31);
        let mut state = DatePickerState::new(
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
        let _ = reduce_date_picker(&mut state, DatePickerMessage::NextMonth);
        assert_eq!(state.active(), date(2024, 2, 29));
        assert_eq!(state.selected(), Some(initial));
        let proposal = dispatch_browser_pointer(&mut state, date(2024, 2, 29), 1);
        assert_eq!(proposal.intents, vec![DatePickerIntent::SelectionProposed(date(2024, 2, 29))]);
        assert_eq!(state.selected(), Some(initial));
        let rejected = dispatch_browser_pointer(&mut state, date(2024, 3, 1), 0);
        assert_eq!(rejected.kind, DatePickerTransitionKind::Rejected);
        assert!(browser_outputs(rejected).is_empty());
        assert_eq!(state.selected(), Some(initial));

        let confirm = browser_outputs(reduce_date_picker(&mut state, DatePickerMessage::Confirm));
        assert_eq!(
            confirm,
            vec![
                BrowserDatePickerOutput::Confirm(initial),
                BrowserDatePickerOutput::Close,
            ]
        );
        let cancel = browser_outputs(reduce_date_picker(&mut state, DatePickerMessage::Cancel));
        assert_eq!(cancel, vec![BrowserDatePickerOutput::Cancel, BrowserDatePickerOutput::Close]);
    }

    #[test]
    fn controlled_external_update_repairs_active_and_invalid_pointer_emits_nothing() {
        let initial = date(2024, 1, 31);
        let mut state = DatePickerState::new(
            DatePickerFacts {
                today: initial,
                minimum: Some(date(2024, 1, 1)),
                maximum: Some(date(2024, 12, 31)),
                selected: Some(initial),
                generation: 1,
            },
            DatePickerPolicy::default(),
        )
        .unwrap();
        let replacement = DatePickerFacts {
            selected: Some(date(2024, 3, 15)),
            generation: 2,
            ..state.facts()
        };
        let transition = dispatch_browser_message(&mut state, DatePickerMessage::ReplaceFacts(replacement));
        assert_eq!(transition.kind, DatePickerTransitionKind::Accepted);
        assert_eq!(state.active(), date(2024, 3, 15));
        assert_eq!(state.selected(), Some(date(2024, 3, 15)));
        let rejected = dispatch_browser_pointer(&mut state, date(2025, 1, 1), 2);
        assert_eq!(rejected.kind, DatePickerTransitionKind::Rejected);
        assert!(browser_outputs(rejected).is_empty());
        assert_eq!(state.selected(), Some(date(2024, 3, 15)));
    }

    fn external(value: Option<CalDate>, today: CalDate) -> ControlledDateFacts {
        ControlledDateFacts {
            value,
            minimum: None,
            maximum: None,
            week_start: WeekStart::Monday,
            today,
        }
    }

    #[test]
    fn a_changed_external_value_moves_the_derived_active_date() {
        let interaction = Interaction {
            active: Some(date(2024, 1, 10)),
            seen_value: Some(date(2024, 1, 10)),
        };
        let state = project_state(external(Some(date(2024, 3, 15)), date(2024, 1, 15)), &interaction);

        assert_eq!(state.active(), date(2024, 3, 15));
        assert_eq!(state.selected(), Some(date(2024, 3, 15)));
    }

    #[test]
    fn an_unchanged_external_value_keeps_the_user_navigation() {
        let facts = external(Some(date(2024, 1, 10)), date(2024, 1, 15));
        let interaction = Interaction {
            active: Some(date(2024, 1, 10)),
            seen_value: Some(date(2024, 1, 10)),
        };
        let (next, transition) = reduce_interaction(facts, &interaction, |_| DatePickerMessage::NextMonth);

        assert_eq!(transition.kind, DatePickerTransitionKind::Accepted);
        assert_eq!(next.active, Some(date(2024, 2, 10)));
        let state = project_state(facts, &next);
        assert_eq!(state.active(), date(2024, 2, 10));
    }

    #[test]
    fn clearing_the_external_value_keeps_the_user_navigation() {
        let interaction = Interaction {
            active: Some(date(2024, 2, 10)),
            seen_value: Some(date(2024, 1, 10)),
        };
        let state = project_state(external(None, date(2024, 1, 15)), &interaction);

        assert_eq!(state.active(), date(2024, 2, 10));
        assert_eq!(state.selected(), None);
    }

    thread_local! {
        static VALUE: std::cell::RefCell<Option<Signal<Option<CalDate>>>> = const { std::cell::RefCell::new(None) };
    }

    fn value_harness() -> Element {
        let value = use_signal(|| None::<CalDate>);
        VALUE.with(|slot| *slot.borrow_mut() = Some(value));
        rsx! { DatePicker { value: value(), today: Some(date(2024, 1, 15)), on_change: move |_| {} } }
    }

    #[test]
    fn a_changed_value_prop_is_applied_without_further_user_input() {
        let mut dom = VirtualDom::new(value_harness);
        dom.rebuild_in_place();
        // Let the first effect run happen before the parent changes anything.
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        for _ in 0..3 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
            let _ = dom.render_immediate_to_vec();
        }
        let mut value = VALUE.with(|slot| slot.borrow().expect("harness rendered"));

        dom.in_scope(ScopeId::APP, || value.set(Some(date(2024, 1, 20))));
        let mut edits = String::new();
        for _ in 0..3 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
            edits.push_str(&format!("{:?}", dom.render_immediate_to_vec().edits));
        }

        assert!(
            edits.contains("aria-selected") && edits.contains("Bool(true)"),
            "the picker kept projecting the old facts: {edits}"
        );
    }
}
