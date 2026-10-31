//! Seeded property tests: structure operations keep the document shape and move subtrees reversibly.

use rat_outline::{Action, OutlineState, handle_action};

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
const TITLES: &[&str] = &["alpha", "beta", "中文", "gamma", "delta", "epsilon", "é"];

fn random_outline(rng: &mut Rng) -> String {
    let mut text = String::new();
    let mut level = 1usize;
    for _ in 0..1 + rng.below(8) {
        level = (level as i32 + rng.below(3) as i32 - 1).clamp(1, 4) as usize;
        text.push_str(&"*".repeat(level));
        text.push(' ');
        if rng.below(4) == 0 {
            text.push_str("TODO ");
        }
        text.push_str(TITLES[rng.below(TITLES.len())]);
        if rng.below(3) == 0 {
            text.push_str(" :tag:");
        }
        text.push('\n');
        for _ in 0..rng.below(3) {
            text.push_str("body line\n");
        }
    }
    text
}

fn invariants(state: &OutlineState, before: &[String]) -> Result<(), String> {
    if state.lines().len() != before.len() {
        return Err(format!(
            "line count {} -> {}",
            before.len(),
            state.lines().len()
        ));
    }
    if state.headings.is_empty() {
        return Err("no headings".into());
    }
    let mut last = None;
    for heading in &state.headings {
        let level = heading.level.get();
        if !(1..=64).contains(&level) {
            return Err(format!("level {level}"));
        }
        if heading.line.get() >= state.lines().len() {
            return Err("heading past end".into());
        }
        if let Some(last) = last
            && heading.line.get() <= last
        {
            return Err("headings out of order".into());
        }
        last = Some(heading.line.get());
    }
    Ok(())
}

#[test]
fn structure_operations_keep_the_document_shape() {
    let mut failures = Vec::new();
    for seed in 1..=500u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let text = random_outline(&mut rng);
        let mut state = OutlineState::new();
        state.load_text(&text);
        let original = state.lines().to_vec();
        let mut log = Vec::new();
        for _ in 0..12 {
            let action = match rng.below(6) {
                0 => Action::Promote,
                1 => Action::Demote,
                2 => Action::MoveSubtreeUp,
                3 => Action::MoveSubtreeDown,
                4 => Action::CycleVisibility,
                _ => Action::CycleTodo,
            };
            let before = state.lines().to_vec();
            log.push(format!("{action:?}"));
            let _ = handle_action(&mut state, action);
            if let Err(message) = invariants(&state, &before) {
                failures.push(format!("seed {seed} {message}; text {text:?}; ops {log:?}"));
                break;
            }
        }
        if original != state.lines() && state.lines().len() != original.len() {
            failures.push(format!("seed {seed} text changed shape"));
        }
    }
    assert!(failures.is_empty());
}

#[test]
fn move_down_then_up_restores_the_document() {
    let mut failures = Vec::new();
    for seed in 1..=500u64 {
        let mut rng = Rng(seed.wrapping_mul(0xD1B54A32D192ED03) | 1);
        let text = random_outline(&mut rng);
        let mut state = OutlineState::new();
        state.load_text(&text);
        let before = state.lines().to_vec();
        let heading_count = state.headings.len();
        if heading_count < 2 {
            continue;
        }
        let index = rng.below(heading_count);
        let mut lines = before.clone();
        let mut headings = state.headings.clone();
        let Some(moved_to) = rat_outline::move_subtree_down(
            &mut lines,
            &headings,
            rat_outline::HeadingIndex::from_zero_based(index),
        ) else {
            continue;
        };
        // Rebuild the index so the moved heading's new position is authoritative.
        let parser = rat_outline::OrgParser;
        headings = rat_outline::build_heading_index(&lines, &parser, &headings);
        let Some(at) = headings.iter().position(|h| h.line == moved_to) else {
            continue;
        };
        let restored = rat_outline::move_subtree_up(
            &mut lines,
            &headings,
            rat_outline::HeadingIndex::from_zero_based(at),
        );
        if restored.is_none() || lines != before {
            failures.push(format!(
                "seed {seed} index {index}: before {before:?} after {lines:?}"
            ));
        }
    }
    assert!(failures.is_empty());
}
