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
    let today = props.today.unwrap_or_else(|| CalDate::new(2026, 4, 1).expect("fallback date is valid"));
    let initial_facts = DatePickerFacts {
        today,
        minimum: props.minimum,
        maximum: props.maximum,
        selected: props.value,
        generation: 1,
    };
    let initial_policy = DatePickerPolicy {
        week_start: props.week_start,
        ..DatePickerPolicy::default()
    };
    let mut state = use_signal(move || {
        DatePickerState::new(initial_facts, initial_policy).unwrap_or_else(|_| {
            DatePickerState::new(
                DatePickerFacts {
                    today,
                    minimum: props.minimum,
                    maximum: props.maximum,
                    selected: None,
                    generation: 1,
                },
                initial_policy,
            )
            .or_else(|_| {
                DatePickerState::new(
                    DatePickerFacts {
                        today,
                        minimum: None,
                        maximum: None,
                        selected: None,
                        generation: 1,
                    },
                    initial_policy,
                )
            })
            .expect("unbounded fallback facts are valid")
        })
    });

    // The controlled facts are plain props, not signals: without `use_reactive` this effect
    // reran only when `state` changed, so a new `value` or bound was ignored until the next
    // user action wrote the state.
    use_effect(use_reactive(
        (&props.value, &props.minimum, &props.maximum, &props.week_start, &today),
        move |(value, minimum, maximum, week_start, today)| {
            let current = state.peek().facts();
            if current.today != today
                || current.minimum != minimum
                || current.maximum != maximum
                || current.selected != value
            {
                let facts = DatePickerFacts {
                    today,
                    minimum,
                    maximum,
                    selected: value,
                    generation: current.generation.saturating_add(1),
                };
                let _ = reduce_date_picker(&mut state.write(), DatePickerMessage::ReplaceFacts(facts));
            }
            let current_policy = state.peek().policy();
            if current_policy.week_start != week_start {
                let generation = state.peek().generation();
                let _ = reduce_date_picker(
                    &mut state.write(),
                    DatePickerMessage::ReplacePolicy {
                        policy: DatePickerPolicy {
                            week_start,
                            ..current_policy
                        },
                        generation,
                    },
                );
            }
        },
    ));

    let projection = project_date_picker(&state.read());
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
                    let transition = dispatch_browser_message(&mut state.write(), message);
                    emit_outputs(transition, on_change_key, on_confirm_key, on_cancel_key, on_close_key);
                    event.prevent_default();
                }
            },
            div { class: "met-datepicker-header",
                button {
                    class: "met-datepicker-nav",
                    onclick: move |_| { let _ = reduce_date_picker(&mut state.write(), DatePickerMessage::PreviousMonth); },
                    "◂"
                }
                span { class: "met-datepicker-title", "{projection.calendar.month_label}" }
                button {
                    class: "met-datepicker-nav",
                    onclick: move |_| { let _ = reduce_date_picker(&mut state.write(), DatePickerMessage::NextMonth); },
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
                            let generation = state.read().generation();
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
                                        let _ = reduce_date_picker(
                                            &mut state.write(),
                                            DatePickerMessage::FocusDate { date, generation },
                                        );
                                    },
                                    onclick: move |_| {
                                        let transition = dispatch_browser_pointer(
                                            &mut state.write(),
                                            date,
                                            generation,
                                        );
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
                        let transition = reduce_date_picker(&mut state.write(), DatePickerMessage::Confirm);
                        emit_outputs(transition, props.on_change, props.on_confirm, props.on_cancel, props.on_close);
                    },
                    "Confirm"
                }
            }
        }
    }
}

fn dispatch_browser_message(state: &mut DatePickerState, message: DatePickerMessage) -> DatePickerTransition {
    reduce_date_picker(state, message)
}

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
