//! Controlled Dioxus adapter for the shared validated `HH:MM` model.

use dioxus::prelude::*;
use ratcore::headless_components::{
    TimeCommitPolicy, TimeFieldRole, TimeInputIntent, TimeInputMessage, TimeInputModel, TimeInputPart, TimeInputPolicy,
    TimeInputTransition, TimeInputTransitionKind, project_time_input, reduce_time_input,
};
use ratcore::validated_values::ClockTime;

// r[impl time_input_model.adapters]
// r[impl time_input_model.component_boundary]

/// Properties for the controlled time input.
#[derive(Props, Clone, PartialEq)]
pub struct TimeInputProps {
    /// Current caller-controlled valid 24-hour time.
    #[props(default)]
    pub time: ClockTime,
    /// Called after shared reduction proposes a complete valid time.
    #[props(default)]
    pub on_change: Option<EventHandler<ClockTime>>,
    /// Additional renderer-owned class.
    #[props(default)]
    pub class: String,
}

/// Constructs the browser adapter model.
#[must_use]
pub fn browser_time_input_model(time: ClockTime) -> TimeInputModel {
    TimeInputModel::new(
        time,
        0,
        TimeInputPolicy {
            commit: TimeCommitPolicy::ProposeWhenValid,
        },
    )
}

/// Normalizes one native input value into a bounded shared draft message.
pub fn dispatch_browser_draft(model: &mut TimeInputModel, field: TimeFieldRole, draft: String) -> TimeInputTransition {
    let generation = model.generation();
    reduce_time_input(
        model,
        TimeInputMessage::ReplaceDraft {
            field,
            draft,
            expected_generation: generation,
        },
    )
}

/// Normalizes native focus into one stable field role.
pub fn dispatch_browser_focus(model: &mut TimeInputModel, field: TimeFieldRole) -> TimeInputTransition {
    let generation = model.generation();
    reduce_time_input(
        model,
        TimeInputMessage::Focus {
            field,
            expected_generation: generation,
        },
    )
}

/// Returns the first valid caller proposal in a transition.
#[must_use]
pub fn proposed_time(transition: &TimeInputTransition) -> Option<ClockTime> {
    transition.intents.iter().find_map(|intent| match intent {
        TimeInputIntent::TimeChangeProposed(value) => Some(*value),
        TimeInputIntent::TimeCommitted(_) | TimeInputIntent::FocusRequested(_) | TimeInputIntent::Cancelled => None,
    })
}

/// Renders controlled native inputs from one shared projection.
#[component]
pub fn TimeInput(props: TimeInputProps) -> Element {
    let initial = props.time;
    let mut model = use_signal(move || browser_time_input_model(initial));

    use_effect(use_reactive((&props.time,), {
        move |(external,)| {
            let current = model.peek().clone();
            if current.accepted() != external {
                let Some(generation) = current.generation().checked_add(1) else {
                    return;
                };
                let mut next = current;
                let transition = reduce_time_input(
                    &mut next,
                    TimeInputMessage::ReplaceExternal {
                        value: external,
                        generation,
                    },
                );
                if transition.kind == TimeInputTransitionKind::Accepted {
                    model.set(next);
                }
            }
        }
    }));

    let projection = project_time_input(&model.read());
    let hour = projected_label(&projection.parts, TimeFieldRole::Hour);
    let minute = projected_label(&projection.parts, TimeFieldRole::Minute);
    let class = format!("met-time-input {}", props.class);
    let on_hour_change = props.on_change;
    let on_minute_change = props.on_change;

    rsx! {
        div {
            class: "{class}",
            "data-time-input-generation": "{projection.generation}",
            "data-time-input-candidate": projection.candidate.map(|value| value.to_string()),
            input {
                class: "met-time-input-field met-time-input-hours",
                r#type: "number",
                min: "0",
                max: "23",
                value: "{hour}",
                onfocus: move |_| {
                    let mut next = model.peek().clone();
                    let transition = dispatch_browser_focus(&mut next, TimeFieldRole::Hour);
                    if transition.kind == TimeInputTransitionKind::Accepted {
                        model.set(next);
                    }
                },
                oninput: move |event: FormEvent| {
                    let mut next = model.peek().clone();
                    let transition = dispatch_browser_draft(
                        &mut next,
                        TimeFieldRole::Hour,
                        event.value(),
                    );
                    if transition.kind == TimeInputTransitionKind::Accepted {
                        model.set(next);
                        if let Some(candidate) = proposed_time(&transition)
                            && let Some(ref handler) = on_hour_change
                        {
                            handler.call(candidate);
                        }
                    }
                },
            }
            span { class: "met-time-input-sep", ":" }
            input {
                class: "met-time-input-field met-time-input-minutes",
                r#type: "number",
                min: "0",
                max: "59",
                value: "{minute}",
                onfocus: move |_| {
                    let mut next = model.peek().clone();
                    let transition = dispatch_browser_focus(&mut next, TimeFieldRole::Minute);
                    if transition.kind == TimeInputTransitionKind::Accepted {
                        model.set(next);
                    }
                },
                oninput: move |event: FormEvent| {
                    let mut next = model.peek().clone();
                    let transition = dispatch_browser_draft(
                        &mut next,
                        TimeFieldRole::Minute,
                        event.value(),
                    );
                    if transition.kind == TimeInputTransitionKind::Accepted {
                        model.set(next);
                        if let Some(candidate) = proposed_time(&transition)
                            && let Some(ref handler) = on_minute_change
                        {
                            handler.call(candidate);
                        }
                    }
                },
            }
        }
    }
}

fn projected_label(parts: &[TimeInputPart], role: TimeFieldRole) -> String {
    parts
        .iter()
        .find_map(|part| match part {
            TimeInputPart::Field {
                role: part_role, label, ..
            } if *part_role == role => Some(label.clone()),
            TimeInputPart::Field { .. } | TimeInputPart::Separator { .. } => None,
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratcore::headless_components::{TimeInputDiagnosticCode, TimeInputEvent};

    fn time(hour: u8, minute: u8) -> ClockTime {
        ClockTime::new(hour, minute).unwrap()
    }

    // r[verify time_input_model.adapters.scenario]
    #[test]
    fn browser_and_shared_text_sequences_have_one_transition_policy() {
        let mut model = browser_time_input_model(time(14, 30));
        let transition = dispatch_browser_draft(&mut model, TimeFieldRole::Hour, "09".into());
        assert_eq!(proposed_time(&transition), Some(time(9, 30)));
        assert_eq!(model.accepted(), time(14, 30));
        assert_eq!(model.draft(TimeFieldRole::Hour), "09");
        assert_eq!(
            transition.events,
            vec![
                TimeInputEvent::DraftChanged(TimeFieldRole::Hour, "09".into()),
                TimeInputEvent::CandidateProposed(time(9, 30)),
            ]
        );
    }

    // r[verify time_input_model.component_boundary.scenario]
    #[test]
    fn callback_candidate_precedes_controlled_external_commit() {
        let mut model = browser_time_input_model(time(14, 30));
        let transition = dispatch_browser_draft(&mut model, TimeFieldRole::Minute, "45".into());
        let proposal = proposed_time(&transition).unwrap();
        assert_eq!(proposal, time(14, 45));
        assert_eq!(model.accepted(), time(14, 30));

        let replacement = reduce_time_input(
            &mut model,
            TimeInputMessage::ReplaceExternal {
                value: proposal,
                generation: 1,
            },
        );
        assert_eq!(replacement.kind, TimeInputTransitionKind::Accepted);
        assert_eq!(model.accepted(), time(14, 45));
    }

    #[test]
    fn partial_invalid_and_stale_browser_values_do_not_commit() {
        let mut model = browser_time_input_model(time(14, 30));
        let partial = dispatch_browser_draft(&mut model, TimeFieldRole::Minute, String::new());
        assert_eq!(proposed_time(&partial), None);
        assert_eq!(model.accepted(), time(14, 30));

        let invalid = dispatch_browser_draft(&mut model, TimeFieldRole::Hour, "99".into());
        assert_eq!(proposed_time(&invalid), None);
        assert_eq!(invalid.diagnostics[0].code, TimeInputDiagnosticCode::DraftOutOfRange);
        assert_eq!(model.accepted(), time(14, 30));

        let before = model.clone();
        let stale = reduce_time_input(
            &mut model,
            TimeInputMessage::ReplaceExternal {
                value: time(8, 5),
                generation: 0,
            },
        );
        assert_eq!(stale.kind, TimeInputTransitionKind::Rejected);
        assert_eq!(model, before);
    }
}
