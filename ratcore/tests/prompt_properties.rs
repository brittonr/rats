use ratcore::prompt_completion::{
    PromptCandidate, PromptCompletionPolicy, PromptCompletionSnapshot, PromptCompletionStatus,
    PromptConfiguration, PromptDirection, PromptGeneration, PromptInputRevision, PromptLifecycle,
    PromptMessage, PromptOutput, PromptSessionId, build_prompt_session, reduce_prompt,
};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn configuration() -> PromptConfiguration {
    PromptConfiguration {
        completion: PromptCompletionPolicy::Fuzzy,
        movement: ratcore::prompt_completion::PromptMovementPolicy::Wrap,
        history: ratcore::prompt_completion::PromptHistoryPolicy::Enabled,
        acceptance: ratcore::prompt_completion::PromptAcceptancePolicy::Candidate,
        allow_empty: false,
        trim_on_submit: true,
        max_candidates: 8,
    }
}

fn snapshot(rng: &mut Rng, generation: u64) -> PromptCompletionSnapshot {
    let count = rng.below(5);
    let mut candidates = Vec::new();
    for index in 0..count {
        let id = format!("candidate-{index}");
        let order = u32::try_from(index).expect("bounded index");
        candidates.push(if rng.below(4) == 0 {
            PromptCandidate::disabled(id, format!("label {index}"), "busy", order)
        } else {
            PromptCandidate::enabled(id, format!("label {index}"), order)
        });
    }
    PromptCompletionSnapshot {
        generation: PromptGeneration(generation),
        status: PromptCompletionStatus::Complete,
        candidates,
    }
}

#[test]
fn prompt_transitions_keep_their_invariants() {
    let mut failures = Vec::new();
    for seed in 1..=300u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let mut session = build_prompt_session(
            PromptSessionId::new("test.prompt"),
            "Prompt",
            None,
            configuration(),
        )
        .expect("valid session");
        let mut last_revision = session.input_revision();
        let mut last_generation: Option<u64> = None;
        for step in 0..24 {
            let previous = session.clone();
            let message = match rng.below(9) {
                0 => PromptMessage::ReplaceInput {
                    input: format!("query {}", rng.below(4)),
                    expected_revision: if rng.below(4) == 0 {
                        PromptInputRevision(previous.input_revision().0.saturating_sub(1))
                    } else {
                        previous.input_revision()
                    },
                },
                1 => {
                    let generation = match &last_generation {
                        Some(current) if rng.below(3) != 0 => current + 1,
                        _ => rng.below(3) as u64,
                    };
                    PromptMessage::ReplaceCandidates(snapshot(&mut rng, generation))
                }
                2 => PromptMessage::Move(if rng.below(2) == 0 {
                    PromptDirection::Previous
                } else {
                    PromptDirection::Next
                }),
                3 => PromptMessage::SetActive(ratcore::prompt_completion::PromptCandidateId::new(
                    format!("candidate-{}", rng.below(5)),
                )),
                4 => PromptMessage::Submit {
                    input_revision: previous.input_revision(),
                    candidate_generation: previous
                        .completion()
                        .map(|completion| completion.generation),
                },
                5 => PromptMessage::Submit {
                    input_revision: PromptInputRevision(
                        previous.input_revision().0.saturating_sub(1),
                    ),
                    candidate_generation: None,
                },
                6 => PromptMessage::Cancel,
                7 => PromptMessage::AcknowledgeClose,
                _ => PromptMessage::Reset {
                    input: format!("reset {}", rng.below(3)),
                    completion: {
                        let generation = rng.below(3) as u64;
                        Some(snapshot(&mut rng, generation))
                    },
                },
            };
            let transition = reduce_prompt(&session, message.clone());
            if !transition.accepted {
                if transition.session != previous {
                    failures.push(format!("seed {seed} step {step} {message:?}: rejected transition changed the session"));
                }
                if transition.diagnostics.is_empty() {
                    failures.push(format!(
                        "seed {seed} step {step} {message:?}: rejected without a diagnostic"
                    ));
                }
                continue;
            }
            session = transition.session;
            if matches!(message, PromptMessage::Reset { .. }) {
                // An explicit reset reopens the session with a caller-supplied catalog.
                last_generation = None;
                last_revision = session.input_revision();
            }
            if session.input_revision() < last_revision {
                failures.push(format!(
                    "seed {seed} step {step} {message:?}: revision went backwards"
                ));
            }
            last_revision = session.input_revision();
            if let Some(completion) = session.completion() {
                let generation = completion.generation.0;
                if last_generation.is_some_and(|previous| generation < previous) {
                    failures.push(format!(
                        "seed {seed} step {step} {message:?}: candidate generation went backwards"
                    ));
                }
                last_generation = Some(generation);
                if let Some(active) = session.active_candidate()
                    && !completion
                        .candidates
                        .iter()
                        .any(|candidate| candidate.id == *active)
                {
                    failures.push(format!("seed {seed} step {step} {message:?}: active candidate {active:?} is not in the catalog"));
                }
            } else if session.active_candidate().is_some() {
                failures.push(format!(
                    "seed {seed} step {step} {message:?}: active candidate without a catalog"
                ));
            }
            match &message {
                PromptMessage::ReplaceInput {
                    input,
                    expected_revision,
                } if *expected_revision == previous.input_revision() => {
                    if session.input() != input {
                        failures.push(format!(
                            "seed {seed} step {step}: accepted ReplaceInput stored {:?}",
                            session.input()
                        ));
                    }
                }
                PromptMessage::SetActive(id) => {
                    let present = previous.completion().is_some_and(|completion| {
                        completion
                            .candidates
                            .iter()
                            .any(|candidate| candidate.id == *id)
                    });
                    if present && session.active_candidate() != Some(id) {
                        failures.push(format!(
                            "seed {seed} step {step}: SetActive did not focus {id:?}"
                        ));
                    }
                }
                PromptMessage::Submit { .. } => {
                    if let Some(PromptOutput::Candidate { id, .. }) = &transition.output
                        && previous.active_candidate() != Some(id)
                    {
                        failures.push(format!(
                            "seed {seed} step {step}: submitted {id:?} which was not active"
                        ));
                    }
                }
                PromptMessage::Cancel => {
                    if !matches!(&transition.output, Some(PromptOutput::Cancelled { .. })) {
                        failures.push(format!(
                            "seed {seed} step {step}: accepted Cancel without a Cancelled output"
                        ));
                    }
                }
                _ => {}
            }
            match &transition.output {
                Some(
                    PromptOutput::Candidate { .. }
                    | PromptOutput::FreeText { .. }
                    | PromptOutput::Cancelled { .. },
                ) => {
                    if session.lifecycle() != PromptLifecycle::ClosePending {
                        failures.push(format!(
                            "seed {seed} step {step} {message:?}: output while {:?}",
                            session.lifecycle()
                        ));
                    }
                }
                None => {}
            }
            if let PromptMessage::AcknowledgeClose = message
                && session.lifecycle() != PromptLifecycle::Closed
            {
                failures.push(format!(
                    "seed {seed} step {step}: acknowledge did not close"
                ));
            }
        }
    }
    assert!(failures.is_empty());
}
