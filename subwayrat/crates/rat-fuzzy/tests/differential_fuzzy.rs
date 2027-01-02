//! Differential property tests for `rat-fuzzy` against an independent
//! brute-force case-insensitive subsequence oracle.

use proptest::prelude::*;
use rat_fuzzy::{Action, FuzzyCandidate, FuzzyScoreInput, FuzzyState, fuzzy_score, handle_action};

/// Brute-force case-insensitive per-character subsequence oracle matching
/// `ratcore::fuzzy`'s `char::to_lowercase` equivalence.
fn oracle_subsequence_positions(text: &str, query: &str) -> Option<Vec<usize>> {
    let text_chars: Vec<char> = text.chars().collect();
    let query_chars: Vec<char> = query.chars().collect();
    let mut positions = Vec::with_capacity(query_chars.len());
    let mut cursor = 0usize;

    for q in query_chars {
        let q_lower: Vec<char> = q.to_lowercase().collect();
        let mut found = None;
        for (idx, &t) in text_chars.iter().enumerate().skip(cursor) {
            let t_lower: Vec<char> = t.to_lowercase().collect();
            if t_lower == q_lower {
                found = Some(idx);
                break;
            }
        }
        let idx = found?;
        positions.push(idx);
        cursor = idx + 1;
    }

    Some(positions)
}

fn unicode_text_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        "[a-zA-Z0-9_ /.-]{0,40}",
        prop::collection::vec(
            prop_oneof![
                any::<char>(),
                Just('a'),
                Just('A'),
                Just('z'),
                Just('Z'),
                Just(' '),
                Just('_'),
                Just('/'),
                Just('İ'), // Turkish dotted capital I (expands on to_lowercase)
                Just('i'),
                Just('ß'),
                Just('é'),
                Just('\u{0301}'), // combining acute accent
                Just('中'),
                Just('🚀'),
            ],
            0..32,
        )
        .prop_map(|chars| chars.into_iter().collect::<String>()),
    ]
}

fn unicode_query_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        "[a-zA-Z0-9_ /.-]{0,16}",
        prop::collection::vec(
            prop_oneof![
                Just('a'),
                Just('A'),
                Just('e'),
                Just('s'),
                Just(' '),
                Just('_'),
                Just('İ'),
                Just('i'),
                Just('ß'),
                Just('é'),
                Just('\u{0301}'),
                Just('中'),
                Just('🚀'),
                any::<char>(),
            ],
            0..12,
        )
        .prop_map(|chars| chars.into_iter().collect::<String>()),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// Zero false positives and zero false negatives against the brute-force subsequence oracle.
    #[test]
    fn fuzzy_score_matches_iff_true_case_insensitive_subsequence(
        text in unicode_text_strategy(),
        query in unicode_query_strategy(),
    ) {
        let actual = fuzzy_score(FuzzyScoreInput {
            text: &text,
            query: &query,
        });
        let expected = oracle_subsequence_positions(&text, &query);

        match (actual, expected) {
            (Some(scored), Some(expected_positions)) => {
                let text_chars: Vec<char> = text.chars().collect();
                let query_chars: Vec<char> = query.chars().collect();
                let actual_positions: Vec<usize> =
                    scored.positions.iter().map(|p| p.get()).collect();

                prop_assert_eq!(actual_positions.len(), query_chars.len());
                prop_assert_eq!(actual_positions.clone(), expected_positions);

                // Strictly increasing, in-bounds, case-insensitively equal at every position.
                for window in actual_positions.windows(2) {
                    prop_assert!(window[0] < window[1]);
                }
                for (q_idx, &pos) in actual_positions.iter().enumerate() {
                    prop_assert!(pos < text_chars.len());
                    prop_assert!(
                        text_chars[pos].to_lowercase().eq(query_chars[q_idx].to_lowercase()),
                        "matched char mismatch at query idx {q_idx}, text pos {pos}"
                    );
                }

                if query.is_empty() {
                    prop_assert_eq!(scored.score, 0);
                    prop_assert!(scored.positions.is_empty());
                } else {
                    prop_assert!(scored.score >= 1);
                }
            }
            (None, None) => {}
            (Some(scored), None) => {
                prop_assert!(
                    false,
                    "FALSE POSITIVE: fuzzy_score matched query={query:?} in text={text:?} with {scored:?}"
                );
            }
            (None, Some(expected_positions)) => {
                prop_assert!(
                    false,
                    "FALSE NEGATIVE: fuzzy_score missed query={query:?} in text={text:?}; oracle positions={expected_positions:?}"
                );
            }
        }
    }

    /// Exact match always scores >= any partial/scattered/padded match of the same query.
    #[test]
    fn exact_match_scores_at_least_as_high_as_scattered_and_padded_matches(
        query in "[a-zA-Z0-9]{1,12}",
        prefix in "[a-zA-Z0-9_ ]{0,8}",
        // Disjoint separator gap so the query characters are genuinely non-adjacent.
        gap in "[_ -]{1,6}",
        suffix in "[a-zA-Z0-9_ ]{0,8}",
    ) {
        let exact = fuzzy_score(FuzzyScoreInput {
            text: &query,
            query: &query,
        })
        .expect("exact query always matches itself");

        // Padded candidate containing the query as a substring.
        let padded_text = format!("{prefix}{query}{suffix}");
        let padded = fuzzy_score(FuzzyScoreInput {
            text: &padded_text,
            query: &query,
        })
        .expect("padded text always matches");
        prop_assert!(
            exact.score >= padded.score,
            "exact ({}) < padded ({}) for query={query:?}, padded={padded_text:?}",
            exact.score,
            padded.score
        );

        // Scattered candidate inserting `gap` between every query character.
        let scattered_text: String = query
            .chars()
            .enumerate()
            .map(|(i, c)| if i == 0 { c.to_string() } else { format!("{gap}{c}") })
            .collect();
        let scattered = fuzzy_score(FuzzyScoreInput {
            text: &scattered_text,
            query: &query,
        })
        .expect("scattered text always matches");
        prop_assert!(
            exact.score >= scattered.score,
            "exact ({}) < scattered ({}) for query={query:?}, scattered={scattered_text:?}",
            exact.score,
            scattered.score
        );

        if query.chars().count() >= 2 {
            prop_assert!(
                exact.score > scattered.score,
                "for >=2 chars exact ({}) must strictly beat scattered ({})",
                exact.score,
                scattered.score
            );
        }
    }

    /// Empty query always matches every candidate deterministically with score 0.
    #[test]
    fn empty_query_matches_all_deterministically(text in unicode_text_strategy()) {
        let first = fuzzy_score(FuzzyScoreInput { text: &text, query: "" }).expect("empty matches");
        let second = fuzzy_score(FuzzyScoreInput { text: &text, query: "" }).expect("empty matches");
        prop_assert_eq!(first.score, 0);
        prop_assert_eq!(second.score, 0);
        prop_assert!(first.positions.is_empty());
        prop_assert!(second.positions.is_empty());
    }

    /// Stateful `FuzzyState` filtering agrees with the subsequence oracle and preserves bounds.
    #[test]
    fn fuzzy_state_actions_agree_with_subsequence_oracle(
        labels in prop::collection::vec("[a-zA-Z0-9][a-zA-Z0-9 _.-]{0,19}", 1..25),
        query_chars in prop::collection::vec("[a-zA-Z0-9]", 0..8),
        nav_steps in prop::collection::vec(0u8..4, 0..16),
    ) {
        let source: Vec<FuzzyCandidate> = labels
            .iter()
            .enumerate()
            .map(|(idx, text)| FuzzyCandidate {
                id: format!("cand-{idx}"),
                text: text.clone(),
                context: None,
                icon: None,
            })
            .collect();

        let mut state = FuzzyState::new();
        handle_action(&mut state, Action::Open, &source);
        prop_assert!(state.open);
        prop_assert_eq!(state.result_count(), source.len());

        let mut typed = String::new();
        for ch_str in &query_chars {
            let ch = ch_str.chars().next().expect("non-empty char");
            typed.push(ch);
            handle_action(&mut state, Action::TypeChar(ch), &source);

            prop_assert_eq!(&state.query, &typed);

            // Every returned result must match the oracle, and every oracle match must appear.
            let mut oracle_indices: Vec<usize> = source
                .iter()
                .enumerate()
                .filter(|(_, c)| oracle_subsequence_positions(&c.text, &typed).is_some())
                .map(|(i, _)| i)
                .collect();
            let mut actual_indices: Vec<usize> =
                state.results.iter().map(|m| m.index.get()).collect();
            oracle_indices.sort_unstable();
            actual_indices.sort_unstable();
            prop_assert_eq!(actual_indices, oracle_indices);

            if state.results.is_empty() {
                prop_assert_eq!(state.selected, 0);
            } else {
                prop_assert!(state.selected < state.results.len());
            }
        }

        // Navigate and verify selected index & viewport scroll remain valid.
        state.set_viewport_height(5);
        for step in nav_steps {
            match step {
                0 => { handle_action(&mut state, Action::SelectNext, &source); }
                1 => { handle_action(&mut state, Action::SelectPrev, &source); }
                2 => { handle_action(&mut state, Action::Backspace, &source); }
                _ => { state.update_results(&source); }
            }
            if state.results.is_empty() {
                prop_assert_eq!(state.selected, 0);
            } else {
                prop_assert!(state.selected < state.results.len());
                prop_assert!(state.scroll_offset <= state.selected);
            }
        }
    }
}

#[test]
fn adversarial_long_unicode_and_combining_marks_do_not_panic() {
    let long_text = "a\u{0301}🚀İß中".repeat(500);
    let long_query = "aİ中".repeat(200);
    let result = fuzzy_score(FuzzyScoreInput {
        text: &long_text,
        query: &long_query,
    });
    assert!(result.is_some());
    assert!(oracle_subsequence_positions(&long_text, &long_query).is_some());

    let impossible_query = "x".repeat(2000);
    assert!(
        fuzzy_score(FuzzyScoreInput {
            text: &long_text,
            query: &impossible_query,
        })
        .is_none()
    );
}
