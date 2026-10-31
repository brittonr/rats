//! Action-specific compatibility adapter for the production command palette.

/// Applies one command-palette message with the production reducer.
///
/// The existing command model is the authoritative, source-compatible
/// projection during the staged migration, so its transition is returned
/// as is. The shared prompt reducer is held to the behaviour it shares with
/// the palette by the parity tests below; it is not run (or asserted on) in
/// application code, because the two reducers intentionally differ for
/// control characters in a query, movement over disabled rows and matching on
/// the action id, and a debug assertion there crashed development builds on
/// ordinary input.
#[must_use]
pub fn reduce_command_palette_through_prompt(
    model: &crate::command_palette::CommandPaletteModel,
    message: crate::command_palette::CommandPaletteMessage,
) -> crate::command_palette::CommandPaletteTransition {
    crate::command_palette::reduce_command_palette(model, message)
}

/// Runs the shared prompt reducer on the same palette message, for parity tests.
#[cfg(test)]
fn prompt_transition_for(
    model: &crate::command_palette::CommandPaletteModel,
    message: &crate::command_palette::CommandPaletteMessage,
) -> Option<super::state::PromptTransition> {
    let session = prompt_from_palette(model)?;
    apply_palette_message(&session, message)
}

#[cfg(test)]
fn prompt_from_palette(
    model: &crate::command_palette::CommandPaletteModel,
) -> Option<super::state::PromptSession> {
    debug_assert!(model.candidates().len() <= 256);
    debug_assert!(model.query().len() <= 4096);
    let configuration = super::model::PromptConfiguration {
        completion: super::model::PromptCompletionPolicy::Fuzzy,
        movement: match model.navigation_policy() {
            crate::command_palette::CommandPaletteNavigationPolicy::Wrap => {
                super::model::PromptMovementPolicy::Wrap
            }
            crate::command_palette::CommandPaletteNavigationPolicy::Clamp => {
                super::model::PromptMovementPolicy::Clamp
            }
            crate::command_palette::CommandPaletteNavigationPolicy::Reject => {
                super::model::PromptMovementPolicy::Reject
            }
        },
        history: super::model::PromptHistoryPolicy::Disabled,
        acceptance: super::model::PromptAcceptancePolicy::Candidate,
        allow_empty: false,
        trim_on_submit: false,
        max_candidates: 256,
    };
    let initial = super::checks::build_prompt_session(
        super::model::PromptSessionId::new("meteorite.command-palette"),
        "Command palette",
        None,
        configuration,
    )
    .ok()?;
    let reset = super::reducer::reduce_prompt(
        &initial,
        super::state::PromptMessage::Reset {
            input: model.query().to_string(),
            completion: Some(snapshot(
                model.candidates(),
                super::model::PromptGeneration(1),
            )?),
        },
    );
    if !reset.accepted {
        return None;
    }
    let mut prompt = reset.session;
    if let Some(active) = model.active_action_id() {
        let activated = super::reducer::reduce_prompt(
            &prompt,
            super::state::PromptMessage::SetActive(super::model::PromptCandidateId::new(
                active.as_str(),
            )),
        );
        if activated.accepted {
            prompt = activated.session;
        }
    }
    Some(prompt)
}

#[cfg(test)]
fn snapshot(
    candidates: &[crate::command_palette::CommandPaletteCandidate],
    generation: super::model::PromptGeneration,
) -> Option<super::model::PromptCompletionSnapshot> {
    debug_assert!(generation.0 > 0);
    debug_assert!(candidates.len() <= 256);
    if candidates.len() > 256 {
        return None;
    }
    let projected = candidates
        .iter()
        .enumerate()
        .map(|(index, candidate)| {
            let source_order = u32::try_from(index).ok()?;
            Some(candidate.disabled_reason().map_or_else(
                || {
                    super::model::PromptCandidate::enabled(
                        candidate.action_id().as_str(),
                        candidate.label(),
                        source_order,
                    )
                },
                |reason| {
                    super::model::PromptCandidate::disabled(
                        candidate.action_id().as_str(),
                        candidate.label(),
                        reason,
                        source_order,
                    )
                },
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(super::model::PromptCompletionSnapshot {
        generation,
        status: super::model::PromptCompletionStatus::Complete,
        candidates: projected,
    })
}

#[cfg(test)]
fn apply_palette_message(
    session: &super::state::PromptSession,
    message: &crate::command_palette::CommandPaletteMessage,
) -> Option<super::state::PromptTransition> {
    match message {
        crate::command_palette::CommandPaletteMessage::Open => Some(super::reducer::reduce_prompt(
            session,
            super::state::PromptMessage::Reset {
                input: String::new(),
                completion: session.completion().cloned(),
            },
        )),
        crate::command_palette::CommandPaletteMessage::ReplaceQuery(query) => {
            Some(super::reducer::reduce_prompt(
                session,
                super::state::PromptMessage::ReplaceInput {
                    input: query.clone(),
                    expected_revision: session.input_revision(),
                },
            ))
        }
        crate::command_palette::CommandPaletteMessage::ReplaceCandidates(candidates) => {
            let generation = super::model::PromptGeneration(
                session
                    .completion()
                    .map_or(1, |current| current.generation.0.saturating_add(1)),
            );
            Some(super::reducer::reduce_prompt(
                session,
                super::state::PromptMessage::ReplaceCandidates(snapshot(candidates, generation)?),
            ))
        }
        crate::command_palette::CommandPaletteMessage::Move(direction) => {
            let direction = match direction {
                crate::command_palette::CommandPaletteDirection::Previous => {
                    super::state::PromptDirection::Previous
                }
                crate::command_palette::CommandPaletteDirection::Next => {
                    super::state::PromptDirection::Next
                }
            };
            Some(super::reducer::reduce_prompt(
                session,
                super::state::PromptMessage::Move(direction),
            ))
        }
        crate::command_palette::CommandPaletteMessage::Hover(action) => {
            Some(super::reducer::reduce_prompt(
                session,
                super::state::PromptMessage::SetActive(super::model::PromptCandidateId::new(
                    action.as_str(),
                )),
            ))
        }
        crate::command_palette::CommandPaletteMessage::Activate => Some(submit(session)),
        crate::command_palette::CommandPaletteMessage::ActivateAction(action) => {
            let activated = super::reducer::reduce_prompt(
                session,
                super::state::PromptMessage::SetActive(super::model::PromptCandidateId::new(
                    action.as_str(),
                )),
            );
            if activated.accepted {
                Some(submit(&activated.session))
            } else {
                Some(activated)
            }
        }
        crate::command_palette::CommandPaletteMessage::Cancel => Some(
            super::reducer::reduce_prompt(session, super::state::PromptMessage::Cancel),
        ),
    }
}

#[cfg(test)]
fn submit(session: &super::state::PromptSession) -> super::state::PromptTransition {
    super::reducer::reduce_prompt(
        session,
        super::state::PromptMessage::Submit {
            input_revision: session.input_revision(),
            candidate_generation: session.completion().map(|snapshot| snapshot.generation),
        },
    )
}

#[cfg(test)]
fn outputs_agree(
    prompt: Option<&super::state::PromptOutput>,
    palette: Option<&crate::command_palette::CommandPaletteOutput>,
) -> bool {
    match (prompt, palette) {
        (None, None) => true,
        (
            Some(super::state::PromptOutput::Cancelled { .. }),
            Some(crate::command_palette::CommandPaletteOutput::Close),
        ) => true,
        (
            Some(super::state::PromptOutput::Candidate { id, .. }),
            Some(crate::command_palette::CommandPaletteOutput::Select(action)),
        ) => id.as_str() == action.as_str(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command_palette::{
        CommandPaletteCandidate, CommandPaletteDirection, CommandPaletteMessage,
        CommandPaletteModel, CommandPaletteNavigationPolicy, reduce_command_palette,
    };

    fn model(candidates: Vec<CommandPaletteCandidate>) -> CommandPaletteModel {
        CommandPaletteModel::build(candidates, CommandPaletteNavigationPolicy::Wrap, true).model
    }

    fn after(model: &CommandPaletteModel, message: CommandPaletteMessage) -> CommandPaletteModel {
        reduce_command_palette(model, message).model
    }

    #[test]
    fn production_reducer_result_is_returned_for_input_the_prompt_reducer_treats_differently() {
        // A control character is rejected by the palette but not by the prompt.
        let files = model(vec![CommandPaletteCandidate::enabled(
            "action.open",
            "Open file",
        )]);
        let message = CommandPaletteMessage::ReplaceQuery("open\tfile".into());
        let expected = reduce_command_palette(&files, message.clone());
        assert_eq!(
            reduce_command_palette_through_prompt(&files, message),
            expected
        );

        // The palette moves over a disabled row; the prompt finds nothing eligible.
        let disabled = after(
            &model(vec![CommandPaletteCandidate::disabled(
                "action.build",
                "Build project",
                "busy",
            )]),
            CommandPaletteMessage::ReplaceQuery("build".into()),
        );
        let message = CommandPaletteMessage::Move(CommandPaletteDirection::Next);
        let expected = reduce_command_palette(&disabled, message.clone());
        assert_eq!(
            reduce_command_palette_through_prompt(&disabled, message),
            expected
        );

        // The palette also matches on the action id; the prompt only on the label.
        let by_id = after(
            &model(vec![CommandPaletteCandidate::enabled(
                "workspace.save",
                "Save",
            )]),
            CommandPaletteMessage::ReplaceQuery("work".into()),
        );
        let expected = reduce_command_palette(&by_id, CommandPaletteMessage::Activate);
        assert_eq!(
            reduce_command_palette_through_prompt(&by_id, CommandPaletteMessage::Activate),
            expected
        );
    }

    #[test]
    fn shared_prompt_reducer_agrees_with_the_palette_on_enabled_label_matches() {
        let base = model(vec![
            CommandPaletteCandidate::enabled("action.open", "Open file"),
            CommandPaletteCandidate::enabled("action.save", "Save file"),
        ]);
        let queried = after(&base, CommandPaletteMessage::ReplaceQuery("file".into()));
        let cases = [
            (&base, CommandPaletteMessage::Open),
            (&base, CommandPaletteMessage::ReplaceQuery("open".into())),
            (
                &queried,
                CommandPaletteMessage::Move(CommandPaletteDirection::Next),
            ),
            (
                &queried,
                CommandPaletteMessage::Move(CommandPaletteDirection::Previous),
            ),
            (&queried, CommandPaletteMessage::Activate),
            (
                &queried,
                CommandPaletteMessage::ActivateAction("action.save".into()),
            ),
            (&queried, CommandPaletteMessage::Cancel),
        ];

        for (model, message) in cases {
            let prompt = prompt_transition_for(model, &message).expect("prompt projection");
            let palette = reduce_command_palette(model, message.clone());
            assert_eq!(prompt.accepted, palette.accepted, "{message:?}");
            assert!(
                outputs_agree(prompt.output.as_ref(), palette.output.as_ref()),
                "{message:?}"
            );
        }
    }
}
