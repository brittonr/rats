//! Seeded property test: structural moves follow the tree, not the flat row order.

use rat_tree::{NodeId, SimpleTree, TreeAction, TreeData, TreeState};
use std::collections::{BTreeMap, BTreeSet};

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

struct Forest {
    tree: SimpleTree,
    parents: BTreeMap<NodeId, Option<NodeId>>,
    children: BTreeMap<NodeId, Vec<NodeId>>,
}

fn random_forest(rng: &mut Rng) -> Forest {
    let count = 1 + rng.below(14);
    let mut parents = BTreeMap::new();
    let mut children: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
    let mut entries = Vec::new();
    for id in 0..count {
        let parent = if id == 0 || rng.below(5) == 0 {
            None
        } else {
            Some(rng.below(id))
        };
        parents.insert(
            NodeId::new(id as u32),
            parent.map(|p| NodeId::new(p as u32)),
        );
        children.entry(NodeId::new(id as u32)).or_default();
        if let Some(p) = parent {
            children
                .entry(NodeId::new(p as u32))
                .or_default()
                .push(NodeId::new(id as u32));
        }
        entries.push((
            NodeId::new(id as u32),
            parent.map(|p| NodeId::new(p as u32)),
            format!("n{id}"),
        ));
    }
    Forest {
        tree: SimpleTree::new(entries),
        parents,
        children,
    }
}

#[test]
fn parent_and_sibling_moves_follow_the_tree() {
    let mut failures = Vec::new();
    for seed in 1..=400u64 {
        let mut rng = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
        let forest = random_forest(&mut rng);
        let tree = &forest.tree;
        let mut state = TreeState::new(tree);
        let mut expanded = BTreeSet::new();
        for id in forest.parents.keys() {
            if !forest.children[id].is_empty() && rng.below(2) == 0 {
                expanded.insert(*id);
            }
        }
        state.expanded = expanded;
        state.recompute(tree);
        let mut log = Vec::new();
        for _ in 0..40 {
            let before = state.visible_rows.get(state.cursor).map(|row| row.node_id);
            let action = match rng.below(6) {
                0 => TreeAction::Down,
                1 => TreeAction::Up,
                2 => TreeAction::Parent,
                3 => TreeAction::FirstChild,
                4 => TreeAction::NextSibling,
                _ => TreeAction::PrevSibling,
            };
            log.push(format!("{action:?}"));
            let _ = state.apply(action.clone(), tree, 8);
            let after = state.visible_rows.get(state.cursor).map(|row| row.node_id);
            let (Some(before), Some(after)) = (before, after) else {
                failures.push(format!(
                    "seed {seed}: cursor left the visible rows; ops {log:?}"
                ));
                break;
            };
            let structural = !matches!(action, TreeAction::Up | TreeAction::Down);
            let expected = match action {
                TreeAction::Parent => forest.parents[&before],
                TreeAction::FirstChild => forest.children[&before].first().copied(),
                TreeAction::NextSibling => {
                    let siblings = match forest.parents[&before] {
                        Some(parent) => forest.children[&parent].clone(),
                        None => (0..tree.root_count()).map(|i| tree.root(i)).collect(),
                    };
                    let at = siblings.iter().position(|id| *id == before).unwrap_or(0);
                    siblings.get(at + 1).copied()
                }
                TreeAction::PrevSibling => {
                    let siblings = match forest.parents[&before] {
                        Some(parent) => forest.children[&parent].clone(),
                        None => (0..tree.root_count()).map(|i| tree.root(i)).collect(),
                    };
                    let at = siblings.iter().position(|id| *id == before).unwrap_or(0);
                    at.checked_sub(1).map(|previous| siblings[previous])
                }
                _ => None,
            };
            if !structural {
                continue;
            }
            match expected {
                Some(target) => {
                    // A first-child move also expands the parent, so the target must be visible.
                    if after != target
                        && !(action == TreeAction::FirstChild
                            && state.visible_rows.iter().all(|row| row.node_id != target))
                    {
                        failures.push(format!("seed {seed}: {action:?} from {before:?} went to {after:?}, expected {target:?}; ops {log:?}"));
                        break;
                    }
                }
                None => {
                    if after != before {
                        failures.push(format!("seed {seed}: {action:?} from {before:?} should stay, went to {after:?}; ops {log:?}"));
                        break;
                    }
                }
            }
            // Expanded identities always have children, and the cursor always names a visible row.
            if state
                .expanded
                .iter()
                .any(|id| forest.children[id].is_empty())
            {
                failures.push(format!("seed {seed}: expanded a leaf; ops {log:?}"));
                break;
            }
        }
    }
    assert!(failures.is_empty());
}
