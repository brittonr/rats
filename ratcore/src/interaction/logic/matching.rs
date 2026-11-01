//! Deterministic filtering, ordering, and stable-identity repair.

pub(crate) fn filtered_indices(session: &super::state::PromptSession) -> Vec<usize> {
    debug_assert!(session.config.max_candidates > 0);
    debug_assert!(session.input.len() <= 4096);
    let Some(snapshot) = &session.completion else {
        return Vec::new();
    };
    let mut matches = Vec::with_capacity(snapshot.candidates.len());
    for (index, candidate) in snapshot.candidates.iter().enumerate() {
        let text = candidate.matching_text();
        let query = session.input.as_str();
        let score = match session.config.completion {
            super::model::PromptCompletionPolicy::None => None,
            super::model::PromptCompletionPolicy::CallerOrder => Some(0),
            super::model::PromptCompletionPolicy::Exact => {
                case_insensitive_eq(text, query).then_some(0)
            }
            super::model::PromptCompletionPolicy::Prefix => {
                case_insensitive_starts_with(text, query).then_some(0)
            }
            super::model::PromptCompletionPolicy::Fuzzy => {
                if query.is_empty() {
                    Some(0)
                } else {
                    crate::fuzzy::fuzzy_score(crate::fuzzy::FuzzyScoreInput { text, query })
                        .map(|matched| matched.score)
                }
            }
        };
        if let Some(score) = score {
            matches.push((index, score, candidate.source_order));
        }
    }
    if session.config.completion == super::model::PromptCompletionPolicy::Fuzzy {
        matches.sort_by(|left, right| right.1.cmp(&left.1).then(left.2.cmp(&right.2)));
    } else {
        matches.sort_by_key(|entry| entry.2);
    }
    matches.into_iter().map(|entry| entry.0).collect()
}

pub(crate) fn repair_active(session: &mut super::state::PromptSession) {
    let indices = filtered_indices(session);
    debug_assert!(indices.len() <= session.config.max_candidates.into());
    debug_assert!(
        session
            .completion
            .as_ref()
            .is_none_or(|snapshot| snapshot.candidates.len() <= 256)
    );
    let is_still_eligible = session.active.as_ref().is_some_and(|active| {
        indices.iter().any(|index| {
            session
                .completion
                .as_ref()
                .and_then(|snapshot| snapshot.candidates.get(*index))
                .is_some_and(|candidate| candidate.enabled && candidate.id == *active)
        })
    });
    if is_still_eligible {
        return;
    }
    session.active = indices.into_iter().find_map(|index| {
        session
            .completion
            .as_ref()
            .and_then(|snapshot| snapshot.candidates.get(index))
            .filter(|candidate| candidate.enabled)
            .map(|candidate| candidate.id.clone())
    });
}

pub(crate) fn candidate<'a>(
    session: &'a super::state::PromptSession,
    id: &super::model::PromptCandidateId,
) -> Option<&'a super::model::PromptCandidate> {
    session
        .completion
        .as_ref()?
        .candidates
        .iter()
        .find(|candidate| candidate.id == *id)
}

pub(crate) fn move_active(
    session: &mut super::state::PromptSession,
    direction: super::state::PromptDirection,
) -> Result<(), super::state::PromptDiagnostic> {
    debug_assert!(session.config.max_candidates > 0);
    debug_assert!(session.lifecycle == super::state::PromptLifecycle::Open);
    // Every visible candidate in order, with whether it can be chosen. The active candidate is
    // located in this full order, not among the enabled ones only: `SetActive` accepts a
    // disabled candidate, and stepping from it must go to the nearest enabled one on that side.
    let visible = filtered_indices(session)
        .into_iter()
        .filter_map(|index| {
            session
                .completion
                .as_ref()
                .and_then(|snapshot| snapshot.candidates.get(index))
                .map(|candidate| (candidate.id.clone(), candidate.enabled))
        })
        .collect::<Vec<_>>();
    let first_enabled = visible.iter().position(|(_, enabled)| *enabled);
    let last_enabled = visible.iter().rposition(|(_, enabled)| *enabled);
    let (Some(first_enabled), Some(last_enabled)) = (first_enabled, last_enabled) else {
        return Err(super::state::PromptDiagnostic::new(
            super::state::PromptDiagnosticCode::NoEligibleCandidate,
            "no eligible completion candidate is available",
        ));
    };
    // With no usable active candidate the move starts from the first enabled one.
    let current = session
        .active
        .as_ref()
        .and_then(|active| visible.iter().position(|(id, _)| id == active))
        .unwrap_or(first_enabled);
    let neighbour = match direction {
        super::state::PromptDirection::Previous => {
            visible[..current].iter().rposition(|(_, enabled)| *enabled)
        }
        super::state::PromptDirection::Next => visible[current + 1..]
            .iter()
            .position(|(_, enabled)| *enabled)
            .map(|offset| current + 1 + offset),
    };
    let next = match neighbour {
        Some(index) => index,
        // No enabled candidate lies that way: this is the boundary.
        None => match (direction, session.config.movement) {
            (_, super::model::PromptMovementPolicy::Reject) => {
                return Err(super::state::PromptDiagnostic::new(
                    super::state::PromptDiagnosticCode::MovementBoundary,
                    "candidate movement reached a rejecting boundary",
                ));
            }
            (super::state::PromptDirection::Previous, super::model::PromptMovementPolicy::Wrap) => {
                last_enabled
            }
            (super::state::PromptDirection::Next, super::model::PromptMovementPolicy::Wrap) => {
                first_enabled
            }
            // Clamp to the edge of the enabled range in the direction of the move.
            (
                super::state::PromptDirection::Previous,
                super::model::PromptMovementPolicy::Clamp,
            ) => first_enabled,
            (super::state::PromptDirection::Next, super::model::PromptMovementPolicy::Clamp) => {
                last_enabled
            }
        },
    };
    session.active = visible.get(next).map(|(id, _)| id.clone());
    Ok(())
}

/// Unicode case-insensitive equality without allocating lowercased copies.
fn case_insensitive_eq(left: &str, right: &str) -> bool {
    left.chars()
        .flat_map(char::to_lowercase)
        .eq(right.chars().flat_map(char::to_lowercase))
}

/// Unicode case-insensitive prefix test without allocating lowercased copies.
fn case_insensitive_starts_with(text: &str, prefix: &str) -> bool {
    let mut text_characters = text.chars().flat_map(char::to_lowercase);
    for prefix_character in prefix.chars().flat_map(char::to_lowercase) {
        if text_characters.next() != Some(prefix_character) {
            return false;
        }
    }
    true
}
