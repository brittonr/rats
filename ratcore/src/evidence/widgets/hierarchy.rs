use super::super::*;

// r[impl tree_interaction.replay]
// r[verify tree_interaction.replay.scenario]

const TARGET_TREE: &str = "tree";
const KEY_ARROW_DOWN: &str = "ArrowDown";
const KEY_ARROW_UP: &str = "ArrowUp";
const KEY_ARROW_RIGHT: &str = "ArrowRight";
const KEY_ARROW_LEFT: &str = "ArrowLeft";
const KEY_ENTER: &str = "Enter";
const KEY_ESCAPE: &str = "Escape";
const FIELD_TREE_KEY: &str = "tree.key";
const FIELD_MOVEMENT: &str = "movement";
const EMPTY_MARKER: &str = "-";
const ID_SEPARATOR: &str = ",";
const DEFAULT_REPLAY_WIDTH: u16 = 80;
const DEFAULT_REPLAY_HEIGHT: u16 = 24;

/// Replay tree node used by renderer-neutral tree fixtures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayTreeNode {
    /// Stable node ID.
    pub id: String,
    /// Child nodes in display order.
    pub children: Vec<ReplayTreeNode>,
}

impl ReplayTreeNode {
    /// Creates a tree node.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
        }
    }

    /// Adds a child node.
    #[must_use]
    pub fn with_child(mut self, child: ReplayTreeNode) -> Self {
        self.children.push(child);
        self
    }
}

/// Pure replay target for tree navigation behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeReplayTarget {
    state: crate::shared_behavior::TreeInteractionState,
    selected_node: Option<String>,
    cancelled: bool,
    width: u16,
    height: u16,
}

impl TreeReplayTarget {
    /// Creates a tree replay target from root nodes.
    ///
    /// # Errors
    ///
    /// Returns the catalog diagnostics when the nodes repeat an identity, carry
    /// an empty or oversized identity, or exceed the tree bounds.
    pub fn new(
        roots: Vec<ReplayTreeNode>,
    ) -> Result<Self, Vec<crate::shared_behavior::TreeDiagnostic>> {
        let catalog = replay_catalog(1, &roots)?;
        let policy = crate::shared_behavior::TreePolicy {
            boundary: crate::shared_behavior::TreeBoundaryPolicy::Reject,
            ..crate::shared_behavior::TreePolicy::default()
        };
        let state = crate::shared_behavior::TreeInteractionState::new(
            catalog,
            std::collections::BTreeSet::new(),
            policy,
        )
        .map_err(|diagnostic| vec![diagnostic])?;
        Ok(Self {
            state,
            selected_node: None,
            cancelled: false,
            width: DEFAULT_REPLAY_WIDTH,
            height: DEFAULT_REPLAY_HEIGHT,
        })
    }

    /// Returns visible node IDs in display order.
    #[must_use]
    pub fn visible_node_ids(&self) -> Vec<String> {
        crate::shared_behavior::project_tree(&self.state)
            .rows
            .into_iter()
            .map(|row| row.id.into_inner())
            .collect()
    }

    /// Returns the active node ID when one is visible.
    #[must_use]
    pub fn active_node_id(&self) -> Option<String> {
        self.state.active().map(|id| id.as_str().to_string())
    }

    /// Applies one renderer-neutral message through production behavior.
    #[must_use]
    pub fn apply_message(
        &mut self,
        message: crate::shared_behavior::TreeMessage,
    ) -> crate::shared_behavior::TreeTransition {
        let transition = crate::shared_behavior::reduce_tree(&mut self.state, message);
        for intent in &transition.intents {
            match intent {
                crate::shared_behavior::TreeIntent::SelectionProposed(id) => {
                    self.selected_node = Some(id.as_str().to_string());
                }
                crate::shared_behavior::TreeIntent::Cancelled => self.cancelled = true,
            }
        }
        transition
    }

    /// Replaces replay tree facts through the production reducer.
    ///
    /// Roots the tree core cannot accept are rejected with its diagnostics and
    /// leave the state unchanged.
    #[must_use]
    pub fn replace_roots(
        &mut self,
        roots: Vec<ReplayTreeNode>,
    ) -> crate::shared_behavior::TreeTransition {
        let generation = self.state.catalog().generation().saturating_add(1);
        let catalog = match replay_catalog(generation, &roots) {
            Ok(catalog) => catalog,
            Err(diagnostics) => {
                return crate::shared_behavior::TreeTransition {
                    kind: crate::shared_behavior::TreeTransitionKind::Rejected,
                    intents: Vec::new(),
                    events: Vec::new(),
                    diagnostics,
                };
            }
        };
        let expanded = self
            .state
            .expanded()
            .iter()
            .filter(|id| catalog.has_children(id))
            .cloned()
            .collect();
        self.apply_message(crate::shared_behavior::TreeMessage::ReplaceCatalog {
            catalog,
            expanded,
        })
    }
}

impl ReplayTarget for TreeReplayTarget {
    fn focus_targets(&self) -> std::collections::BTreeSet<String> {
        [TARGET_TREE.to_string()].into_iter().collect()
    }

    fn focused_target(&self) -> Option<String> {
        Some(TARGET_TREE.to_string())
    }

    fn bounds(&self) -> (u16, u16) {
        (self.width, self.height)
    }

    fn action_known(&self, _action_id: &str) -> bool {
        false
    }

    fn action_enabled(&self, _action_id: &str) -> bool {
        false
    }

    fn validate_event(&self, event: &ReplayEvent) -> Vec<ReplayIssue> {
        match event {
            ReplayEvent::Key { key, .. } => self.validate_key(key),
            ReplayEvent::Text { .. } => vec![ReplayIssue::new(
                ReplayIssueCode::MalformedText,
                FIELD_TREE_KEY,
                "tree replay does not accept text input",
            )],
            _ => Vec::new(),
        }
    }

    fn apply_event(&mut self, event: &ReplayEvent) {
        let message = match event {
            ReplayEvent::Key { key, .. } => tree_message_for_key(key),
            ReplayEvent::Mouse { y, .. } => crate::shared_behavior::project_tree(&self.state)
                .rows
                .get(usize::from(*y))
                .map(|row| crate::shared_behavior::TreeMessage::FocusNode {
                    id: row.id.clone(),
                    catalog_generation: self.state.catalog().generation(),
                }),
            ReplayEvent::Resize { width, height } => {
                self.width = *width;
                self.height = *height;
                None
            }
            _ => None,
        };
        if let Some(message) = message {
            let _ = self.apply_message(message);
        }
    }

    fn snapshot_state(&self) -> std::collections::BTreeMap<String, String> {
        std::collections::BTreeMap::from([
            ("active_node".to_string(), option_id(self.active_node_id())),
            ("cancelled".to_string(), self.cancelled.to_string()),
            (
                "expanded".to_string(),
                join_tree_ids(self.state.expanded().iter()),
            ),
            (
                "selected_node".to_string(),
                option_id(self.selected_node.clone()),
            ),
            ("surface".to_string(), TARGET_TREE.to_string()),
            (
                "visible_rows".to_string(),
                join_ids(self.visible_node_ids().iter()),
            ),
        ])
    }
}

impl TreeReplayTarget {
    fn validate_key(&self, key: &str) -> Vec<ReplayIssue> {
        let Some(message) = tree_message_for_key(key) else {
            return vec![ReplayIssue::new(
                ReplayIssueCode::UnsupportedEvent,
                FIELD_TREE_KEY,
                format!("tree replay does not support key `{key}`"),
            )];
        };
        let mut candidate = self.state.clone();
        let transition = crate::shared_behavior::reduce_tree(&mut candidate, message);
        if transition.diagnostics.iter().any(|diagnostic| {
            diagnostic.code == crate::shared_behavior::TreeDiagnosticCode::BoundaryRejected
        }) {
            vec![ReplayIssue::new(
                ReplayIssueCode::OutOfBoundsMovement,
                FIELD_MOVEMENT,
                "tree replay movement crossed the visible boundary",
            )]
        } else if transition.kind == crate::shared_behavior::TreeTransitionKind::Rejected {
            vec![ReplayIssue::new(
                ReplayIssueCode::UnsupportedEvent,
                FIELD_TREE_KEY,
                "tree replay message was rejected by production tree behavior",
            )]
        } else {
            Vec::new()
        }
    }
}

fn tree_message_for_key(key: &str) -> Option<crate::shared_behavior::TreeMessage> {
    match key {
        KEY_ARROW_DOWN => Some(crate::shared_behavior::TreeMessage::Next),
        KEY_ARROW_UP => Some(crate::shared_behavior::TreeMessage::Previous),
        KEY_ARROW_RIGHT => Some(crate::shared_behavior::TreeMessage::Expand),
        KEY_ARROW_LEFT => Some(crate::shared_behavior::TreeMessage::Collapse),
        KEY_ENTER => Some(crate::shared_behavior::TreeMessage::Activate),
        KEY_ESCAPE => Some(crate::shared_behavior::TreeMessage::Cancel),
        _ => None,
    }
}

/// Returns the committed tree navigation replay fixture.
#[must_use]
pub fn tree_navigation_replay_script() -> ReplayScript {
    ReplayScript::new(ReplayMetadata::new(
        "tree.navigation.baseline",
        "Tree navigation baseline",
        "tree",
    ))
    .with_event(ReplayEvent::Key {
        target: TARGET_TREE.to_string(),
        key: KEY_ARROW_RIGHT.to_string(),
    })
    .with_event(ReplayEvent::Key {
        target: TARGET_TREE.to_string(),
        key: KEY_ARROW_DOWN.to_string(),
    })
    .with_event(ReplayEvent::Key {
        target: TARGET_TREE.to_string(),
        key: KEY_ENTER.to_string(),
    })
    .with_assertion(ReplayAssertion::new("selected_node", "src/lib.rs"))
    .with_assertion(ReplayAssertion::new("expanded", "src"))
    .with_assertion(ReplayAssertion::new(
        "visible_rows",
        "src,src/lib.rs,README.md",
    ))
    .with_snapshot(ReplaySnapshotExpectation::new(
        "state",
        state_snapshot_hash(&accepted_tree_state()),
    ))
}

fn replay_catalog(
    generation: u64,
    roots: &[ReplayTreeNode],
) -> Result<crate::shared_behavior::TreeCatalog, Vec<crate::shared_behavior::TreeDiagnostic>> {
    let mut nodes = Vec::new();
    let mut stack: Vec<_> = roots.iter().rev().map(|node| (node, None)).collect();
    while let Some((node, parent)) = stack.pop() {
        nodes.push(crate::shared_behavior::TreeNode {
            id: node.id.as_str().into(),
            parent: parent.clone(),
            label: node.id.clone(),
            is_disabled: false,
        });
        stack.extend(
            node.children
                .iter()
                .rev()
                .map(|child| (child, Some(node.id.as_str().into()))),
        );
    }
    crate::shared_behavior::TreeCatalog::new(generation, nodes)
}

fn option_id(value: Option<String>) -> String {
    value.unwrap_or_else(|| EMPTY_MARKER.to_string())
}

fn join_ids<'a>(ids: impl Iterator<Item = &'a String>) -> String {
    let joined = ids.cloned().collect::<Vec<_>>().join(ID_SEPARATOR);
    if joined.is_empty() {
        EMPTY_MARKER.to_string()
    } else {
        joined
    }
}

fn join_tree_ids<'a>(ids: impl Iterator<Item = &'a crate::shared_behavior::TreeNodeId>) -> String {
    let joined = ids
        .map(|id| id.as_str())
        .collect::<Vec<_>>()
        .join(ID_SEPARATOR);
    if joined.is_empty() {
        EMPTY_MARKER.to_string()
    } else {
        joined
    }
}

fn accepted_tree_state() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([
        ("active_node".to_string(), "src/lib.rs".to_string()),
        ("cancelled".to_string(), false.to_string()),
        ("expanded".to_string(), "src".to_string()),
        ("selected_node".to_string(), "src/lib.rs".to_string()),
        ("surface".to_string(), TARGET_TREE.to_string()),
        (
            "visible_rows".to_string(),
            "src,src/lib.rs,README.md".to_string(),
        ),
    ])
}

#[cfg(test)]
mod convergence_tests {
    use super::*;

    fn roots() -> Vec<ReplayTreeNode> {
        vec![
            ReplayTreeNode::new("root").with_child(ReplayTreeNode::new("child")),
            ReplayTreeNode::new("other"),
        ]
    }

    // r[verify tree_interaction.replay.scenario]
    #[test]
    fn replay_messages_converge_with_production_reducer() {
        let mut replay = TreeReplayTarget::new(roots()).expect("fixture roots are valid");
        let mut direct = replay.state.clone();
        for (key, message) in [
            (KEY_ARROW_RIGHT, crate::shared_behavior::TreeMessage::Expand),
            (KEY_ARROW_DOWN, crate::shared_behavior::TreeMessage::Next),
            (KEY_ENTER, crate::shared_behavior::TreeMessage::Activate),
        ] {
            replay.apply_event(&ReplayEvent::Key {
                target: TARGET_TREE.to_string(),
                key: key.to_string(),
            });
            let transition = crate::shared_behavior::reduce_tree(&mut direct, message);
            if let Some(crate::shared_behavior::TreeIntent::SelectionProposed(id)) =
                transition.intents.first()
            {
                assert_eq!(replay.selected_node.as_deref(), Some(id.as_str()));
            }
            assert_eq!(
                crate::shared_behavior::project_tree(&replay.state).rows,
                crate::shared_behavior::project_tree(&direct).rows
            );
            assert_eq!(replay.state.active(), direct.active());
        }
    }

    #[test]
    fn replay_rejection_empty_and_replacement_use_production_state() {
        let replay = TreeReplayTarget::new(roots()).expect("fixture roots are valid");
        assert!(!replay.validate_key(KEY_ARROW_UP).is_empty());
        let empty = TreeReplayTarget::new(vec![]).expect("an empty tree is valid");
        assert!(!empty.validate_key(KEY_ARROW_DOWN).is_empty());

        let mut replaced = TreeReplayTarget::new(roots()).expect("fixture roots are valid");
        let transition = replaced.replace_roots(vec![ReplayTreeNode::new("new")]);
        assert_eq!(
            transition.kind,
            crate::shared_behavior::TreeTransitionKind::Accepted
        );
        assert_eq!(replaced.visible_node_ids(), vec!["new".to_string()]);
        assert_eq!(replaced.active_node_id().as_deref(), Some("new"));

        let before = replaced.state.clone();
        let stale = replaced.apply_message(crate::shared_behavior::TreeMessage::FocusNode {
            id: "new".into(),
            catalog_generation: 1,
        });
        assert_eq!(
            stale.kind,
            crate::shared_behavior::TreeTransitionKind::Rejected
        );
        assert_eq!(
            stale.diagnostics[0].code,
            crate::shared_behavior::TreeDiagnosticCode::StaleGeneration
        );
        assert_eq!(replaced.state, before);
    }

    #[test]
    fn replacing_roots_with_an_invalid_catalog_is_rejected_and_preserves_state() {
        let mut replay = TreeReplayTarget::new(roots()).expect("fixture roots are valid");
        let before = replay.state.clone();

        let transition =
            replay.replace_roots(vec![ReplayTreeNode::new("dup"), ReplayTreeNode::new("dup")]);

        assert_eq!(
            transition.kind,
            crate::shared_behavior::TreeTransitionKind::Rejected
        );
        assert_eq!(
            transition.diagnostics[0].code,
            crate::shared_behavior::TreeDiagnosticCode::DuplicateNode
        );
        assert!(transition.intents.is_empty() && transition.events.is_empty());
        assert_eq!(replay.state, before);
    }

    #[test]
    fn construction_rejects_roots_the_tree_core_cannot_accept() {
        let duplicates = vec![ReplayTreeNode::new("dup"), ReplayTreeNode::new("dup")];
        let oversized = vec![ReplayTreeNode::new("x".repeat(257))];

        let duplicate_errors = TreeReplayTarget::new(duplicates).expect_err("duplicate identity");
        let oversized_errors = TreeReplayTarget::new(oversized).expect_err("oversized identity");

        assert_eq!(
            duplicate_errors[0].code,
            crate::shared_behavior::TreeDiagnosticCode::DuplicateNode
        );
        assert_eq!(
            oversized_errors[0].code,
            crate::shared_behavior::TreeDiagnosticCode::InvalidField
        );
    }
}
