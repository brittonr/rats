use ratcore::prompt_completion::{
    PromptCandidate, PromptCompletionPolicy, PromptCompletionSnapshot, PromptCompletionStatus,
    PromptConfiguration, PromptGeneration, PromptMessage, PromptSession, PromptSessionId,
    build_prompt_session, project_prompt, reduce_prompt,
};

fn session(policy: PromptCompletionPolicy) -> PromptSession {
    let configuration = PromptConfiguration {
        completion: policy,
        ..PromptConfiguration {
            completion: PromptCompletionPolicy::Exact,
            movement: ratcore::prompt_completion::PromptMovementPolicy::Wrap,
            history: ratcore::prompt_completion::PromptHistoryPolicy::Enabled,
            acceptance: ratcore::prompt_completion::PromptAcceptancePolicy::Candidate,
            allow_empty: false,
            trim_on_submit: true,
            max_candidates: 8,
        }
    };
    let session = build_prompt_session(
        PromptSessionId::new("test.prompt"),
        "Prompt",
        None,
        configuration,
    )
    .expect("valid session");
    let snapshot = PromptCompletionSnapshot {
        generation: PromptGeneration(1),
        status: PromptCompletionStatus::Complete,
        candidates: vec![PromptCandidate::enabled("x", "Équipe", 0)],
    };
    reduce_prompt(&session, PromptMessage::ReplaceCandidates(snapshot)).session
}

fn query(session: PromptSession, input: &str) -> usize {
    let revision = session.input_revision();
    let session = reduce_prompt(
        &session,
        PromptMessage::ReplaceInput {
            input: input.to_string(),
            expected_revision: revision,
        },
    )
    .session;
    project_prompt(&session).candidates.len()
}

#[test]
fn exact_and_prefix_policies_case_fold_unicode_text() {
    assert_eq!(
        query(session(PromptCompletionPolicy::Exact), "équipe"),
        1,
        "Exact should match Équipe case-insensitively"
    );
    assert_eq!(
        query(session(PromptCompletionPolicy::Prefix), "éq"),
        1,
        "Prefix should match Équipe case-insensitively"
    );
}
