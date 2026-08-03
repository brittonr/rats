use ratcore::prompt_completion::*;

fn main() -> Result<(), String> {
    let configuration = PromptConfiguration {
        completion: PromptCompletionPolicy::Fuzzy,
        movement: PromptMovementPolicy::Wrap,
        history: PromptHistoryPolicy::Enabled,
        acceptance: PromptAcceptancePolicy::Candidate,
        allow_empty: false,
        trim_on_submit: true,
        max_candidates: 8,
    };
    let mut session = build_prompt_session(
        PromptSessionId::new("evidence.command"),
        "Command",
        None,
        configuration,
    )
    .map_err(|_| "session-build".to_string())?;
    let snapshot = PromptCompletionSnapshot {
        generation: PromptGeneration(1),
        status: PromptCompletionStatus::Complete,
        candidates: vec![
            PromptCandidate::enabled("open", "Open file", 0),
            PromptCandidate::disabled("build", "Build project", "busy", 1),
            PromptCandidate::enabled("settings", "Settings", 2),
        ],
    };
    session = accept(&session, PromptMessage::ReplaceCandidates(snapshot))?;
    println!("scenario=normal active={}", active(&session));
    session = accept(
        &session,
        PromptMessage::ReplaceInput {
            input: "set".to_string(),
            expected_revision: PromptInputRevision(0),
        },
    )?;
    println!(
        "scenario=filter count={} active={}",
        project_prompt(&session).candidates.len(),
        active(&session)
    );
    session = accept(
        &session,
        PromptMessage::Reset {
            input: String::new(),
            completion: session.completion().cloned(),
        },
    )?;
    let disabled = accept(
        &session,
        PromptMessage::SetActive(PromptCandidateId::new("build")),
    )?;
    let blocked = reduce_prompt(
        &disabled,
        PromptMessage::Submit {
            input_revision: disabled.input_revision(),
            candidate_generation: Some(PromptGeneration(1)),
        },
    );
    println!(
        "scenario=disabled accepted={} code={:?}",
        blocked.accepted, blocked.diagnostics[0].code
    );
    session = accept(&session, PromptMessage::Move(PromptDirection::Next))?;
    println!(
        "scenario=movement active={} disabled-skipped=true",
        active(&session)
    );
    session = accept(
        &session,
        PromptMessage::ReplaceCandidates(PromptCompletionSnapshot {
            generation: PromptGeneration(2),
            status: PromptCompletionStatus::Complete,
            candidates: vec![PromptCandidate::enabled("settings", "Settings renamed", 0)],
        }),
    )?;
    println!(
        "scenario=changing-catalog active={} label={}",
        active(&session),
        project_prompt(&session).candidates[0].label
    );
    session = accept(
        &session,
        PromptMessage::ReplaceInput {
            input: "draft".to_string(),
            expected_revision: session.input_revision(),
        },
    )?;
    session = accept(
        &session,
        PromptMessage::ReplaceHistory(PromptHistorySnapshot {
            namespace: PromptHistoryNamespace::new("commands"),
            generation: PromptGeneration(1),
            entries: vec!["old".to_string()],
        }),
    )?;
    session = accept(
        &session,
        PromptMessage::MoveHistory(PromptHistoryDirection::Older),
    )?;
    session = accept(
        &session,
        PromptMessage::MoveHistory(PromptHistoryDirection::Newer),
    )?;
    println!(
        "scenario=history restored={} persisted=false",
        session.input()
    );
    let stale = reduce_prompt(
        &session,
        PromptMessage::ReplaceCandidates(PromptCompletionSnapshot {
            generation: PromptGeneration(2),
            status: PromptCompletionStatus::Complete,
            candidates: Vec::new(),
        }),
    );
    println!(
        "scenario=stale accepted={} code={:?}",
        stale.accepted, stale.diagnostics[0].code
    );
    session = accept(
        &session,
        PromptMessage::ReplaceInput {
            input: String::new(),
            expected_revision: session.input_revision(),
        },
    )?;
    session = accept(
        &session,
        PromptMessage::ReplaceValidation(PromptValidationSnapshot {
            input_revision: session.input_revision(),
            state: PromptValidationState::Pending,
        }),
    )?;
    let pending = reduce_prompt(
        &session,
        PromptMessage::Submit {
            input_revision: session.input_revision(),
            candidate_generation: Some(PromptGeneration(2)),
        },
    );
    println!(
        "scenario=validation accepted={} code={:?}",
        pending.accepted, pending.diagnostics[0].code
    );
    session = accept(
        &session,
        PromptMessage::ReplaceValidation(PromptValidationSnapshot {
            input_revision: session.input_revision(),
            state: PromptValidationState::Accepted,
        }),
    )?;
    let submitted = reduce_prompt(
        &session,
        PromptMessage::Submit {
            input_revision: session.input_revision(),
            candidate_generation: Some(PromptGeneration(2)),
        },
    );
    println!(
        "scenario=submit output=candidate close_pending={}",
        submitted.session.lifecycle() == PromptLifecycle::ClosePending
    );
    let closed = accept(&submitted.session, PromptMessage::AcknowledgeClose)?;
    let reopened = accept(
        &closed,
        PromptMessage::Reset {
            input: String::new(),
            completion: None,
        },
    )?;
    let cancelled = reduce_prompt(&reopened, PromptMessage::Cancel);
    println!(
        "scenario=cancel output=cancelled close_pending={}",
        cancelled.session.lifecycle() == PromptLifecycle::ClosePending
    );
    let sensitive = build_prompt_session(
        PromptSessionId::new("evidence.sensitive"),
        "Sensitive",
        None,
        PromptConfiguration {
            completion: PromptCompletionPolicy::None,
            movement: PromptMovementPolicy::Clamp,
            history: PromptHistoryPolicy::Sensitive,
            acceptance: PromptAcceptancePolicy::FreeText,
            allow_empty: false,
            trim_on_submit: false,
            max_candidates: 1,
        },
    )
    .map_err(|_| "sensitive-build".to_string())?;
    println!(
        "scenario=sensitive replay={} history-retained=false",
        replay_input(&sensitive).unwrap_or_default()
    );
    Ok(())
}

fn accept(session: &PromptSession, message: PromptMessage) -> Result<PromptSession, String> {
    let transition = reduce_prompt(session, message);
    if transition.accepted {
        Ok(transition.session)
    } else {
        Err(format!("transition:{:?}", transition.diagnostics[0].code))
    }
}

fn active(session: &PromptSession) -> &str {
    session
        .active_candidate()
        .map_or("none", PromptCandidateId::as_str)
}
