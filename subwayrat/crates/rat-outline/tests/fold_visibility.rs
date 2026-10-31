//! Seeded property test: the fold projection matches an independently derived visible set.

use rat_outline::{FoldState, OutlineState, visible_lines};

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
const TITLES: &[&str] = &["alpha", "beta", "中文", "gamma", "é"];

fn random_outline(rng: &mut Rng) -> String {
    let mut text = String::new();
    let mut level = 1usize;
    for _ in 0..1 + rng.below(10) {
        level = (level as i32 + rng.below(3) as i32 - 1).clamp(1, 4) as usize;
        text.push_str(&"*".repeat(level));
        text.push(' ');
        text.push_str(TITLES[rng.below(TITLES.len())]);
        text.push('\n');
        for _ in 0..rng.below(3) {
            text.push_str("body\n");
        }
    }
    text
}

/// Independent visibility: walk the real ancestor chain (nearest lower level, then that
/// heading's own ancestors). A folded ancestor hides a heading; a children-folded ancestor
/// hides everything deeper than its direct children, and a direct child of one shows only its
/// heading line. Body text shows under a heading that is fully visible and not folded.
fn oracle(state: &OutlineState) -> Vec<usize> {
    let headings = &state.headings;
    let total = state.line_count();
    let mut ancestors: Vec<Vec<usize>> = Vec::with_capacity(headings.len());
    for index in 0..headings.len() {
        let parent = (0..index)
            .rev()
            .find(|&previous| headings[previous].level < headings[index].level);
        let mut chain = parent
            .map(|parent| ancestors[parent].clone())
            .unwrap_or_default();
        if let Some(parent) = parent {
            chain.push(parent);
        }
        ancestors.push(chain);
    }
    #[derive(Clone, Copy, PartialEq)]
    enum Shown {
        Hidden,
        HeadingOnly,
        Full,
    }
    let mut visibility = Vec::with_capacity(headings.len());
    for (index, heading) in headings.iter().enumerate() {
        let mut shown = Shown::Full;
        for &ancestor in ancestors[index].iter().rev() {
            match headings[ancestor].fold {
                FoldState::Folded => {
                    shown = Shown::Hidden;
                    break;
                }
                FoldState::Children => {
                    if heading.level.get() != headings[ancestor].level.get() + 1 {
                        shown = Shown::Hidden;
                        break;
                    }
                    // A direct child shows its heading line, but higher ancestors still decide.
                    shown = Shown::HeadingOnly;
                }
                FoldState::All => {}
            }
        }
        visibility.push(shown);
    }
    let mut visible = Vec::new();
    for line in 0..total {
        if let Some(index) = headings.iter().position(|h| h.line.get() == line) {
            if visibility[index] != Shown::Hidden {
                visible.push(line);
            }
            continue;
        }
        let owner = headings.iter().rposition(|h| h.line.get() < line);
        let shown = owner.is_some_and(|index| {
            visibility[index] == Shown::Full && headings[index].fold != FoldState::Folded
        });
        if shown {
            visible.push(line);
        }
    }
    visible
}

#[test]
fn the_visible_set_matches_an_independent_oracle() {
    let mut failures = Vec::new();
    for seed in 1..=1000u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let text = random_outline(&mut rng);
        let mut state = OutlineState::new();
        state.load_text(&text);
        for heading in &mut state.headings {
            heading.fold = match rng.below(3) {
                0 => FoldState::All,
                1 => FoldState::Children,
                _ => FoldState::Folded,
            };
        }
        let actual = visible_lines(&state.headings, state.line_count());
        let expected = oracle(&state);
        if actual != expected {
            failures.push(format!(
                "seed {seed}: text {text:?} folds {:?} actual {actual:?} expected {expected:?}",
                state.headings.iter().map(|h| h.fold).collect::<Vec<_>>()
            ));
        }
    }
    assert!(failures.is_empty());
}
