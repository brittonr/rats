use rat_outline::{Action, ActionResult, OutlineState, handle_action};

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

fn document(rng: &mut Rng) -> String {
    let mut text = String::new();
    let mut headings = 0usize;
    for _ in 0..rng.below(8) {
        match rng.below(4) {
            0 | 1 => {
                let level = 1 + rng.below(3);
                let stars = "*".repeat(level);
                let keyword = ["", "TODO ", "DONE "][rng.below(3)];
                text.push_str(&format!("{stars} {keyword}heading {headings}\n"));
                headings += 1;
            }
            2 => text.push_str(&format!("body line {}\n", rng.below(100))),
            _ => text.push('\n'),
        }
    }
    if headings == 0 {
        text.push_str("* only heading\n");
    }
    text
}

fn text(state: &OutlineState) -> String {
    state.lines().join("\n")
}

fn levels(state: &OutlineState) -> Vec<(String, usize)> {
    state
        .headings
        .iter()
        .map(|fact| (fact.title.clone(), fact.level.get()))
        .collect()
}

fn set_cursor_to_title(state: &mut OutlineState, title: &str) -> bool {
    let Some(fact) = state.headings.iter().find(|fact| fact.title == title) else {
        return false;
    };
    let line = fact.line.get();
    state.editor.set_cursor(line, 0);
    true
}

/// Titles of the headings in `title`'s subtree, including itself.
fn subtree_titles(state: &OutlineState, title: &str) -> Vec<String> {
    let Some(index) = state.headings.iter().position(|fact| fact.title == title) else {
        return Vec::new();
    };
    let level = state.headings[index].level.get();
    let mut titles = vec![title.to_string()];
    for fact in &state.headings[index + 1..] {
        if fact.level.get() <= level {
            break;
        }
        titles.push(fact.title.clone());
    }
    titles
}

/// Lines with heading markers and one following space removed, so only the markers can differ.
fn marker_stripped(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .map(|line| {
            let trimmed = line.trim_start_matches('*');
            trimmed.strip_prefix(' ').unwrap_or(trimmed).to_string()
        })
        .collect()
}

#[test]
fn structural_actions_move_whole_subtrees_and_round_trip() {
    let mut failures = Vec::new();
    for seed in 1..=300u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let mut state = OutlineState::new();
        state.load_text(&document(&mut rng));
        let line_count = state.lines().len();
        let heading_count = state.headings.len();
        for step in 0..10 {
            let title = state.headings[rng.below(state.headings.len())]
                .title
                .clone();
            if !set_cursor_to_title(&mut state, &title) {
                continue;
            }
            let before = text(&state);
            let before_lines_snapshot = state.lines().to_vec();
            let before_levels = levels(&state);
            let before_stripped = marker_stripped(state.lines());
            let subtree = subtree_titles(&state, &title);
            let action = match rng.below(4) {
                0 => Action::MoveSubtreeUp,
                1 => Action::MoveSubtreeDown,
                2 => Action::Promote,
                _ => Action::Demote,
            };
            let result = handle_action(&mut state, action.clone());
            if state.lines().len() != line_count || state.headings.len() != heading_count {
                failures.push(format!(
                    "seed {seed} step {step} {action:?}: structure size changed"
                ));
                break;
            }
            let moved = matches!(action, Action::MoveSubtreeUp | Action::MoveSubtreeDown);
            let mut after_stripped = marker_stripped(state.lines());
            let mut expected_stripped = before_stripped.clone();
            if moved {
                after_stripped.sort_unstable();
                expected_stripped.sort_unstable();
            }
            if after_stripped != expected_stripped {
                failures.push(format!(
                    "seed {seed} step {step} {action:?}: content besides markers changed\nbefore {before:?}\nafter  {:?}",
                    text(&state)
                ));
                break;
            }
            if result != ActionResult::Handled {
                continue;
            }
            match action {
                Action::MoveSubtreeUp | Action::MoveSubtreeDown => {
                    let mut after_levels = levels(&state);
                    let mut expected_levels = before_levels.clone();
                    after_levels.sort_unstable();
                    expected_levels.sort_unstable();
                    if after_levels != expected_levels {
                        failures.push(format!(
                            "seed {seed} step {step} {action:?}: a move changed heading levels"
                        ));
                    }
                    let mut before_lines = before_lines_snapshot.clone();
                    let mut after_lines = state.lines().to_vec();
                    before_lines.sort_unstable();
                    after_lines.sort_unstable();
                    if before_lines != after_lines {
                        failures.push(format!("seed {seed} step {step} {action:?}: a move changed line order or content"));
                    }
                    let inverse = match action {
                        Action::MoveSubtreeUp => Action::MoveSubtreeDown,
                        _ => Action::MoveSubtreeUp,
                    };
                    if !set_cursor_to_title(&mut state, &title) {
                        failures.push(format!(
                            "seed {seed} step {step} {action:?}: heading vanished"
                        ));
                        break;
                    }
                    if handle_action(&mut state, inverse.clone()) == ActionResult::Handled
                        && text(&state) != before
                    {
                        failures.push(format!(
                            "seed {seed} step {step} {action:?} then {inverse:?} did not restore\nbefore {before:?}\nafter  {:?}",
                            text(&state)
                        ));
                        break;
                    }
                }
                Action::Demote => {
                    let expected: Vec<(String, usize)> = before_levels
                        .iter()
                        .map(|(name, level)| {
                            if subtree.contains(name) {
                                (name.clone(), level + 1)
                            } else {
                                (name.clone(), *level)
                            }
                        })
                        .collect();
                    if levels(&state) != expected {
                        failures.push(format!(
                            "seed {seed} step {step} Demote: levels {:?} != {expected:?}\nbefore {before:?}\nafter  {:?}",
                            levels(&state),
                            text(&state)
                        ));
                        break;
                    }
                    if !set_cursor_to_title(&mut state, &title) {
                        failures.push(format!("seed {seed} step {step} Demote: heading vanished"));
                        break;
                    }
                    if handle_action(&mut state, Action::Promote) == ActionResult::Handled
                        && text(&state) != before
                    {
                        failures.push(format!(
                            "seed {seed} step {step} Demote then Promote did not restore\nbefore {before:?}\nafter  {:?}",
                            text(&state)
                        ));
                        break;
                    }
                }
                Action::Promote => {
                    let expected: Vec<(String, usize)> = before_levels
                        .iter()
                        .map(|(name, level)| {
                            if subtree.contains(name) {
                                (name.clone(), level.saturating_sub(1))
                            } else {
                                (name.clone(), *level)
                            }
                        })
                        .collect();
                    if levels(&state) != expected {
                        failures.push(format!(
                            "seed {seed} step {step} Promote: levels {:?} != {expected:?}\nbefore {before:?}\nafter  {:?}",
                            levels(&state),
                            text(&state)
                        ));
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    assert!(failures.is_empty());
}

#[test]
fn todo_cycling_follows_the_configured_keyword_order() {
    let keywords = vec![
        "TODO".to_string(),
        "IN_PROGRESS".to_string(),
        "DONE".to_string(),
    ];
    let mut failures = Vec::new();
    for start in ["", "TODO ", "IN_PROGRESS ", "DONE ", "WAITING "] {
        let mut state = OutlineState::new();
        state.load_text(&format!("* {start}title\nbody"));
        state.editor.set_cursor(0, 0);
        let mut seen = Vec::new();
        for _ in 0..5 {
            handle_action(&mut state, Action::CycleTodo);
            let heading_line = state.lines()[0].clone();
            seen.push(heading_line);
        }
        // One full cycle returns to the starting line.
        let expected_cycle = match start {
            "" => vec![
                "* TODO title",
                "* IN_PROGRESS title",
                "* DONE title",
                "* title",
                "* TODO title",
            ],
            "TODO " => vec![
                "* IN_PROGRESS title",
                "* DONE title",
                "* title",
                "* TODO title",
                "* IN_PROGRESS title",
            ],
            "IN_PROGRESS " => vec![
                "* DONE title",
                "* title",
                "* TODO title",
                "* IN_PROGRESS title",
                "* DONE title",
            ],
            "DONE " => vec![
                "* title",
                "* TODO title",
                "* IN_PROGRESS title",
                "* DONE title",
                "* title",
            ],
            // "WAITING" is not a configured keyword, so it stays part of the title text.
            _ => vec![
                "* TODO WAITING title",
                "* IN_PROGRESS WAITING title",
                "* DONE WAITING title",
                "* WAITING title",
                "* TODO WAITING title",
            ],
        };
        if seen != expected_cycle {
            failures.push(format!("start {start:?}: {seen:?} != {expected_cycle:?}"));
        }
        if state.lines()[1] != "body" {
            failures.push(format!(
                "start {start:?}: body line changed to {:?}",
                state.lines()[1]
            ));
        }
    }
    for f in failures.iter().take(6) {
        eprintln!("FUZZ {f}");
    }
    assert!(failures.is_empty());
}

#[test]
fn visibility_cycling_follows_folded_children_all() {
    use rat_outline::FoldState;

    let mut state = OutlineState::new();
    state.load_text("* A\n** B\n* C");
    state.editor.set_cursor(0, 0);
    // A loaded heading starts expanded (`All`); the cycle is Folded -> Children -> All -> Folded.
    let mut seen = Vec::new();
    for _ in 0..4 {
        handle_action(&mut state, Action::CycleVisibility);
        seen.push(state.headings[0].fold);
    }
    assert_eq!(
        seen,
        vec![
            FoldState::Folded,
            FoldState::Children,
            FoldState::All,
            FoldState::Folded
        ]
    );
    assert_eq!(state.lines().join("\n"), "* A\n** B\n* C");
}
