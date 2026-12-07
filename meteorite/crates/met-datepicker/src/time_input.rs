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
    TimeInputModel::new(time, 0, browser_time_input_policy())
}

fn browser_time_input_policy() -> TimeInputPolicy {
    TimeInputPolicy {
        commit: TimeCommitPolicy::ProposeWhenValid,
    }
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
///
/// The component is controlled: `time` is a prop and every accepted change is
/// reported through `on_change`. The only local state is the pair of bounded
/// drafts the user is typing, the focused field, and the accepted value those
/// drafts were produced against; the reducer model is rebuilt from the prop on
/// every render.
#[component]
pub fn TimeInput(props: TimeInputProps) -> Element {
    let initial = props.time;
    let mut interaction = use_signal(move || Interaction::new(initial));
    let external = props.time;
    let model = rebuild_time_input_model(external, &interaction.read());
    let projection = project_time_input(&model);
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
                    let (next, transition) = reduce_interaction(external, &interaction.peek(), |generation| {
                        TimeInputMessage::Focus {
                            field: TimeFieldRole::Hour,
                            expected_generation: generation,
                        }
                    });
                    if transition.kind == TimeInputTransitionKind::Accepted {
                        interaction.set(next);
                    }
                },
                oninput: move |event: FormEvent| {
                    let (next, transition) = reduce_interaction(external, &interaction.peek(), |generation| {
                        TimeInputMessage::ReplaceDraft {
                            field: TimeFieldRole::Hour,
                            draft: event.value(),
                            expected_generation: generation,
                        }
                    });
                    if transition.kind == TimeInputTransitionKind::Accepted {
                        interaction.set(next);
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
                    let (next, transition) = reduce_interaction(external, &interaction.peek(), |generation| {
                        TimeInputMessage::Focus {
                            field: TimeFieldRole::Minute,
                            expected_generation: generation,
                        }
                    });
                    if transition.kind == TimeInputTransitionKind::Accepted {
                        interaction.set(next);
                    }
                },
                oninput: move |event: FormEvent| {
                    let (next, transition) = reduce_interaction(external, &interaction.peek(), |generation| {
                        TimeInputMessage::ReplaceDraft {
                            field: TimeFieldRole::Minute,
                            draft: event.value(),
                            expected_generation: generation,
                        }
                    });
                    if transition.kind == TimeInputTransitionKind::Accepted {
                        interaction.set(next);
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

/// Local state the caller does not own: bounded drafts, the focused field, and
/// the accepted value/generation those drafts were produced against.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Interaction {
    hour_draft: String,
    minute_draft: String,
    active: TimeFieldRole,
    seen: ClockTime,
    generation: u64,
}

impl Interaction {
    fn new(time: ClockTime) -> Self {
        Self {
            hour_draft: format!("{:02}", time.hour()),
            minute_draft: format!("{:02}", time.minute()),
            active: TimeFieldRole::Hour,
            seen: time,
            generation: 0,
        }
    }

    fn from_model(model: &TimeInputModel) -> Self {
        Self {
            hour_draft: model.draft(TimeFieldRole::Hour).to_string(),
            minute_draft: model.draft(TimeFieldRole::Minute).to_string(),
            active: model.active(),
            seen: model.accepted(),
            generation: model.generation(),
        }
    }
}

/// Rebuilds the reducer model from the controlled prop and the local drafts.
///
/// A changed caller value resets both drafts to the accepted value, matching
/// `ReplaceExternal`; an unchanged value replays the local drafts and focus.
fn rebuild_time_input_model(external: ClockTime, interaction: &Interaction) -> TimeInputModel {
    let external_changed = external != interaction.seen;
    let generation = if external_changed {
        interaction.generation.saturating_add(1)
    } else {
        interaction.generation
    };
    let mut model = TimeInputModel::new(external, generation, browser_time_input_policy());
    if !external_changed {
        if interaction.hour_draft != model.draft(TimeFieldRole::Hour) {
            let _ = reduce_time_input(
                &mut model,
                TimeInputMessage::ReplaceDraft {
                    field: TimeFieldRole::Hour,
                    draft: interaction.hour_draft.clone(),
                    expected_generation: generation,
                },
            );
        }
        if interaction.minute_draft != model.draft(TimeFieldRole::Minute) {
            let _ = reduce_time_input(
                &mut model,
                TimeInputMessage::ReplaceDraft {
                    field: TimeFieldRole::Minute,
                    draft: interaction.minute_draft.clone(),
                    expected_generation: generation,
                },
            );
        }
    }
    if interaction.active != TimeFieldRole::Hour {
        let _ = reduce_time_input(
            &mut model,
            TimeInputMessage::Focus {
                field: interaction.active,
                expected_generation: generation,
            },
        );
    }
    model
}

/// Applies one message against the props-derived model and returns the next
/// local interaction plus the transition.
fn reduce_interaction(
    external: ClockTime,
    interaction: &Interaction,
    message: impl FnOnce(u64) -> TimeInputMessage,
) -> (Interaction, TimeInputTransition) {
    let mut model = rebuild_time_input_model(external, interaction);
    let generation = model.generation();
    let transition = reduce_time_input(&mut model, message(generation));
    (Interaction::from_model(&model), transition)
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

    #[test]
    fn a_changed_prop_resets_the_derived_drafts() {
        let interaction = Interaction::new(time(14, 30));
        let model = rebuild_time_input_model(time(9, 15), &interaction);

        assert_eq!(model.accepted(), time(9, 15));
        assert_eq!(model.draft(TimeFieldRole::Hour), "09");
        assert_eq!(model.draft(TimeFieldRole::Minute), "15");
        assert_eq!(model.generation(), 1);
    }

    #[test]
    fn local_drafts_survive_an_unchanged_prop() {
        let interaction = Interaction::new(time(14, 30));
        let (next, transition) =
            reduce_interaction(time(14, 30), &interaction, |generation| TimeInputMessage::ReplaceDraft {
                field: TimeFieldRole::Hour,
                draft: "07".to_string(),
                expected_generation: generation,
            });
        assert_eq!(transition.kind, TimeInputTransitionKind::Accepted);
        assert_eq!(proposed_time(&transition), Some(time(7, 30)));

        let model = rebuild_time_input_model(time(14, 30), &next);
        assert_eq!(model.draft(TimeFieldRole::Hour), "07");
        assert_eq!(model.draft(TimeFieldRole::Minute), "30");
        assert_eq!(model.accepted(), time(14, 30));
    }

    thread_local! {
        static TIME: std::cell::RefCell<Option<Signal<ClockTime>>> = const { std::cell::RefCell::new(None) };
    }

    fn time_harness() -> Element {
        let time_value = use_signal(|| time(14, 30));
        TIME.with(|slot| *slot.borrow_mut() = Some(time_value));
        rsx! { TimeInput { time: time_value(), on_change: move |_| {} } }
    }

    #[test]
    fn a_changed_time_prop_is_applied_without_further_user_input() {
        let mut dom = VirtualDom::new(time_harness);
        dom.rebuild_in_place();
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        for _ in 0..3 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
            let _ = dom.render_immediate_to_vec();
        }
        let mut time_value = TIME.with(|slot| slot.borrow().expect("harness rendered"));

        dom.in_scope(ScopeId::APP, || time_value.set(time(9, 15)));
        let mut edits = String::new();
        for _ in 0..3 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
            edits.push_str(&format!("{:?}", dom.render_immediate_to_vec().edits));
        }

        assert!(edits.contains("09") && edits.contains("15"), "the time input kept projecting the old prop: {edits}");
    }
}
