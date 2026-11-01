//! Bounded renderer-neutral tree interaction model and projection.

use std::collections::{BTreeMap, BTreeSet};

// r[impl tree_interaction.model]
// r[impl tree_interaction.reducer]
// r[impl tree_interaction.policy]
// r[impl tree_interaction.projection]
// r[impl tree_interaction.boundary]

const MAX_TREE_NODES: usize = 1_024;
const MAX_TREE_DEPTH: usize = 64;
const MAX_TREE_TEXT_BYTES: usize = 256;

/// Most nodes one tree catalog accepts.
pub const TREE_MAX_NODES: usize = MAX_TREE_NODES;
/// Deepest nesting, counted in ancestors of a node, one tree catalog accepts.
pub const TREE_MAX_DEPTH: usize = MAX_TREE_DEPTH;
/// Longest node id or label, in bytes, one tree catalog accepts.
pub const TREE_MAX_TEXT_BYTES: usize = MAX_TREE_TEXT_BYTES;

semantic_string_id! {
    /// Stable identity of one semantic tree node.
    pub struct TreeNodeId;
}

/// One caller-described tree node without an application payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeNode {
    /// Stable node identity.
    pub id: TreeNodeId,
    /// Stable parent identity, or none for a root.
    pub parent: Option<TreeNodeId>,
    /// Bounded semantic label.
    pub label: String,
    /// Whether focus and activation are unavailable.
    pub is_disabled: bool,
}

/// Atomically validated tree catalog in depth-first sibling order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeCatalog {
    generation: u64,
    nodes: Vec<TreeNode>,
    indexes: BTreeMap<TreeNodeId, usize>,
}

impl TreeCatalog {
    /// Validates one tree catalog generation.
    ///
    /// # Errors
    /// Returns all deterministic identity, parent, order, depth, and bound diagnostics.
    pub fn new(generation: u64, nodes: Vec<TreeNode>) -> Result<Self, Vec<TreeDiagnostic>> {
        let mut diagnostics = Vec::new();
        if nodes.len() > MAX_TREE_NODES {
            diagnostics.push(TreeDiagnostic::new(
                TreeDiagnosticCode::CatalogTooLarge,
                "catalog",
            ));
        }
        let mut indexes = BTreeMap::new();
        for (index, node) in nodes.iter().enumerate() {
            if node.id.is_empty()
                || node.id.as_str().len() > MAX_TREE_TEXT_BYTES
                || node.label.is_empty()
                || node.label.len() > MAX_TREE_TEXT_BYTES
            {
                diagnostics.push(TreeDiagnostic::new(
                    TreeDiagnosticCode::InvalidField,
                    node.id.as_str(),
                ));
            }
            if indexes.insert(node.id.clone(), index).is_some() {
                diagnostics.push(TreeDiagnostic::new(
                    TreeDiagnosticCode::DuplicateNode,
                    node.id.as_str(),
                ));
            }
        }
        for (index, node) in nodes.iter().enumerate() {
            if let Some(parent) = &node.parent {
                match indexes.get(parent) {
                    None => diagnostics.push(TreeDiagnostic::new(
                        TreeDiagnosticCode::MissingParent,
                        node.id.as_str(),
                    )),
                    Some(parent_index) if *parent_index >= index => diagnostics.push(
                        TreeDiagnostic::new(TreeDiagnosticCode::InvalidOrder, node.id.as_str()),
                    ),
                    Some(_) => {}
                }
            }
        }
        for node in &nodes {
            let mut cursor = node.parent.as_ref();
            let mut depth = 0usize;
            let mut seen = BTreeSet::new();
            while let Some(parent) = cursor {
                if !seen.insert(parent.clone()) {
                    diagnostics.push(TreeDiagnostic::new(
                        TreeDiagnosticCode::ParentCycle,
                        node.id.as_str(),
                    ));
                    break;
                }
                depth = depth.saturating_add(1);
                if depth > MAX_TREE_DEPTH {
                    diagnostics.push(TreeDiagnostic::new(
                        TreeDiagnosticCode::DepthExceeded,
                        node.id.as_str(),
                    ));
                    break;
                }
                cursor = indexes
                    .get(parent)
                    .and_then(|index| nodes[*index].parent.as_ref());
            }
        }
        diagnostics.sort();
        diagnostics.dedup();
        if diagnostics.is_empty() {
            Ok(Self {
                generation,
                nodes,
                indexes,
            })
        } else {
            Err(diagnostics)
        }
    }

    /// Returns the catalog generation.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }
    /// Returns nodes in accepted catalog order.
    #[must_use]
    pub fn nodes(&self) -> &[TreeNode] {
        &self.nodes
    }
    /// Returns one node by stable identity.
    #[must_use]
    pub fn node(&self, id: &TreeNodeId) -> Option<&TreeNode> {
        self.indexes.get(id).map(|index| &self.nodes[*index])
    }
    /// Returns whether one accepted node has direct children.
    #[must_use]
    pub fn has_children(&self, id: &TreeNodeId) -> bool {
        self.nodes
            .iter()
            .any(|node| node.parent.as_ref() == Some(id))
    }
    fn children<'a>(&'a self, id: &'a TreeNodeId) -> impl Iterator<Item = &'a TreeNode> + 'a {
        self.nodes
            .iter()
            .filter(move |node| node.parent.as_ref() == Some(id))
    }
    fn roots(&self) -> impl DoubleEndedIterator<Item = &TreeNode> {
        self.nodes.iter().filter(|node| node.parent.is_none())
    }
}

/// Movement behavior at a visible boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeBoundaryPolicy {
    /// Remain at the current boundary.
    Clamp,
    /// Continue at the opposite boundary.
    Wrap,
    /// Reject movement beyond the boundary.
    Reject,
}

/// Active identity repair behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeRepairPolicy {
    /// Prefer the nearest visible eligible ancestor, then the first eligible row.
    AncestorThenFirst,
    /// Select the first eligible row directly.
    FirstEligible,
}

/// Explicit tree interaction policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreePolicy {
    /// Previous and next boundary behavior.
    pub boundary: TreeBoundaryPolicy,
    /// Collapse and replacement repair behavior.
    pub repair: TreeRepairPolicy,
}

impl Default for TreePolicy {
    fn default() -> Self {
        Self {
            boundary: TreeBoundaryPolicy::Clamp,
            repair: TreeRepairPolicy::AncestorThenFirst,
        }
    }
}

/// Accepted tree interaction state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeInteractionState {
    generation: u64,
    catalog: TreeCatalog,
    expanded: BTreeSet<TreeNodeId>,
    active: Option<TreeNodeId>,
    policy: TreePolicy,
}

impl TreeInteractionState {
    /// Constructs accepted tree state.
    ///
    /// # Errors
    /// Returns a diagnostic for an unknown or leaf expanded identity.
    pub fn new(
        catalog: TreeCatalog,
        expanded: BTreeSet<TreeNodeId>,
        policy: TreePolicy,
    ) -> Result<Self, TreeDiagnostic> {
        validate_expanded(&catalog, &expanded)?;
        let active = visible_ids(&catalog, &expanded)
            .into_iter()
            .find(|id| eligible(&catalog, id));
        Ok(Self {
            generation: catalog.generation,
            catalog,
            expanded,
            active,
            policy,
        })
    }
    /// Returns behavior generation.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }
    /// Returns accepted catalog.
    #[must_use]
    pub const fn catalog(&self) -> &TreeCatalog {
        &self.catalog
    }
    /// Returns expanded identities.
    #[must_use]
    pub const fn expanded(&self) -> &BTreeSet<TreeNodeId> {
        &self.expanded
    }
    /// Returns active identity.
    #[must_use]
    pub const fn active(&self) -> Option<&TreeNodeId> {
        self.active.as_ref()
    }
    /// Returns interaction policy.
    #[must_use]
    pub const fn policy(&self) -> TreePolicy {
        self.policy
    }
}

/// Renderer-neutral tree message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeMessage {
    /// Move to the previous eligible visible row.
    Previous,
    /// Move to the next eligible visible row.
    Next,
    /// Move to the first eligible visible row.
    First,
    /// Move to the last eligible visible row.
    Last,
    /// Move to the next eligible visible row whose label starts with this character.
    Typeahead(char),
    /// Move to the nearest eligible parent.
    Parent,
    /// Expand and move to the first eligible direct child.
    FirstChild,
    /// Move to the next eligible sibling.
    NextSibling,
    /// Move to the previous eligible sibling.
    PreviousSibling,
    /// Move backward by a visible-row count.
    PagePrevious(usize),
    /// Move forward by a visible-row count.
    PageNext(usize),
    /// Expand the active branch.
    Expand,
    /// Collapse the active branch.
    Collapse,
    /// Toggle the active branch.
    Toggle,
    /// Focus a stable identity for the current catalog generation.
    FocusNode {
        /// Stable target identity.
        id: TreeNodeId,
        /// Expected accepted catalog generation.
        catalog_generation: u64,
    },
    /// Propose active-node selection.
    Activate,
    /// Emit cancellation without selection or effects.
    Cancel,
    /// Atomically replace catalog and caller-supplied expansion facts.
    ReplaceCatalog {
        /// New validated catalog.
        catalog: TreeCatalog,
        /// Expansion facts for the new catalog.
        expanded: BTreeSet<TreeNodeId>,
    },
    /// Replace expansion facts for the current catalog.
    ReplaceExpanded {
        /// Replacement expansion facts.
        expanded: BTreeSet<TreeNodeId>,
        /// Expected accepted catalog generation.
        catalog_generation: u64,
    },
    /// Replace interaction policy.
    ReplacePolicy(TreePolicy),
}

/// Typed output that requires caller handling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeIntent {
    /// Ask the caller to validate one node selection.
    SelectionProposed(TreeNodeId),
    /// Report cancellation without application authority.
    Cancelled,
}

/// Ordered accepted transition event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeEvent {
    /// Active identity changed.
    ActiveChanged(TreeNodeId),
    /// Expanded identities changed.
    ExpansionChanged,
    /// Selection proposal was emitted.
    SelectionProposed(TreeNodeId),
    /// Cancellation was emitted.
    Cancelled,
    /// Catalog replacement happened before dependent repairs.
    CatalogReplaced,
    /// Policy changed.
    PolicyReplaced,
}

/// Transition classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeTransitionKind {
    /// Accepted state or caller output changed.
    Accepted,
    /// Message was valid and changed no state.
    Ignored,
    /// Message was rejected and preserved state.
    Rejected,
}

/// Complete deterministic transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeTransition {
    /// Transition classification.
    pub kind: TreeTransitionKind,
    /// Typed caller outputs.
    pub intents: Vec<TreeIntent>,
    /// Ordered accepted events.
    pub events: Vec<TreeEvent>,
    /// Stable diagnostics.
    pub diagnostics: Vec<TreeDiagnostic>,
}

/// Stable tree diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TreeDiagnosticCode {
    /// Catalog exceeds the node bound.
    CatalogTooLarge,
    /// Identity or label is invalid.
    InvalidField,
    /// Identity occurs more than once.
    DuplicateNode,
    /// Parent identity is absent.
    MissingParent,
    /// Parent does not precede its child.
    InvalidOrder,
    /// Parent chain contains a cycle.
    ParentCycle,
    /// Parent chain exceeds the depth bound.
    DepthExceeded,
    /// Expanded identity is absent or a leaf.
    InvalidExpansion,
    /// Message catalog generation is stale.
    StaleGeneration,
    /// Message identity is absent, disabled, or not visible.
    IneligibleTarget,
    /// No eligible visible row exists.
    NoEligibleNode,
    /// Movement crossed a rejecting boundary.
    BoundaryRejected,
}

/// One deterministic diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct TreeDiagnostic {
    /// Stable code.
    pub code: TreeDiagnosticCode,
    /// Bounded identity or field subject.
    pub subject: String,
}

impl TreeDiagnostic {
    fn new(code: TreeDiagnosticCode, subject: &str) -> Self {
        Self {
            code,
            subject: subject.chars().take(MAX_TREE_TEXT_BYTES).collect(),
        }
    }
}

/// Applies one semantic message and preserves state on rejection.
#[must_use]
pub fn reduce_tree(state: &mut TreeInteractionState, message: TreeMessage) -> TreeTransition {
    let transition = match message {
        TreeMessage::Previous => move_linear(state, false),
        TreeMessage::Next => move_linear(state, true),
        TreeMessage::First => move_edge(state, false),
        TreeMessage::Last => move_edge(state, true),
        TreeMessage::Typeahead(character) => typeahead(state, character),
        TreeMessage::Parent => move_parent(state),
        TreeMessage::FirstChild => move_first_child(state),
        TreeMessage::NextSibling => move_sibling(state, true),
        TreeMessage::PreviousSibling => move_sibling(state, false),
        TreeMessage::PagePrevious(count) => move_page(state, count, false),
        TreeMessage::PageNext(count) => move_page(state, count, true),
        TreeMessage::Expand => set_active_expansion(state, true),
        TreeMessage::Collapse => set_active_expansion(state, false),
        TreeMessage::Toggle => toggle(state),
        TreeMessage::FocusNode {
            id,
            catalog_generation,
        } => focus(state, id, catalog_generation),
        TreeMessage::Activate => activate(state),
        TreeMessage::Cancel => accepted(vec![TreeIntent::Cancelled], vec![TreeEvent::Cancelled]),
        TreeMessage::ReplaceCatalog { catalog, expanded } => {
            replace_catalog(state, catalog, expanded)
        }
        TreeMessage::ReplaceExpanded {
            expanded,
            catalog_generation,
        } => replace_expanded(state, expanded, catalog_generation),
        TreeMessage::ReplacePolicy(policy) => replace_policy(state, policy),
    };
    if transition.kind == TreeTransitionKind::Accepted {
        state.generation = state
            .generation
            .saturating_add(1)
            .max(state.catalog.generation);
    }
    transition
}

fn move_linear(state: &mut TreeInteractionState, forward: bool) -> TreeTransition {
    let ids = eligible_visible_ids(state);
    if ids.is_empty() {
        return rejected(TreeDiagnosticCode::NoEligibleNode, "active");
    }
    let current = state
        .active
        .as_ref()
        .and_then(|active| ids.iter().position(|id| id == active));
    let boundary = if forward {
        ids.len().saturating_sub(1)
    } else {
        0
    };
    if current == Some(boundary) && state.policy.boundary == TreeBoundaryPolicy::Reject {
        return rejected(TreeDiagnosticCode::BoundaryRejected, "active");
    }
    let index = if forward {
        match current {
            Some(index) if index.saturating_add(1) < ids.len() => index.saturating_add(1),
            Some(_) if state.policy.boundary == TreeBoundaryPolicy::Wrap => 0,
            Some(index) => index,
            None => 0,
        }
    } else {
        match current {
            Some(0) if state.policy.boundary == TreeBoundaryPolicy::Wrap => {
                ids.len().saturating_sub(1)
            }
            Some(index) => index.saturating_sub(1),
            None => 0,
        }
    };
    set_active(state, ids[index].clone())
}

fn move_edge(state: &mut TreeInteractionState, last: bool) -> TreeTransition {
    let ids = eligible_visible_ids(state);
    let Some(id) = (if last { ids.last() } else { ids.first() }).cloned() else {
        return rejected(TreeDiagnosticCode::NoEligibleNode, "active");
    };
    set_active(state, id)
}

fn typeahead(state: &mut TreeInteractionState, character: char) -> TreeTransition {
    let Some(needle) = character.to_lowercase().next() else {
        return ignored();
    };
    if character.is_control() {
        return ignored();
    }
    let ids = eligible_visible_ids(state);
    if ids.is_empty() {
        return rejected(TreeDiagnosticCode::NoEligibleNode, "active");
    }
    let current = state
        .active
        .as_ref()
        .and_then(|active| ids.iter().position(|id| id == active));
    let start = current.map_or(0, |index| index.saturating_add(1));
    let found = (0..ids.len())
        .map(|offset| (start.saturating_add(offset)) % ids.len())
        .find(|&index| {
            state
                .catalog
                .node(&ids[index])
                .is_some_and(|node| node.label.to_lowercase().starts_with(needle))
        });
    let Some(index) = found else {
        return ignored();
    };
    set_active(state, ids[index].clone())
}

fn move_parent(state: &mut TreeInteractionState) -> TreeTransition {
    let Some(active) = state.active.clone() else {
        return rejected(TreeDiagnosticCode::NoEligibleNode, "active");
    };
    let mut parent = state
        .catalog
        .node(&active)
        .and_then(|node| node.parent.clone());
    while let Some(id) = parent {
        if eligible(&state.catalog, &id) {
            return set_active(state, id);
        }
        parent = state.catalog.node(&id).and_then(|node| node.parent.clone());
    }
    ignored()
}

fn move_first_child(state: &mut TreeInteractionState) -> TreeTransition {
    let Some(active) = state.active.clone() else {
        return rejected(TreeDiagnosticCode::NoEligibleNode, "active");
    };
    if !state.catalog.has_children(&active) {
        return ignored();
    }
    let expansion_changed = state.expanded.insert(active.clone());
    let child = state
        .catalog
        .children(&active)
        .find(|node| !node.is_disabled)
        .map(|node| node.id.clone());
    let Some(child) = child else {
        if expansion_changed {
            return accepted(vec![], vec![TreeEvent::ExpansionChanged]);
        }
        return ignored();
    };
    state.active = Some(child.clone());
    let mut events = Vec::new();
    if expansion_changed {
        events.push(TreeEvent::ExpansionChanged);
    }
    events.push(TreeEvent::ActiveChanged(child));
    accepted(vec![], events)
}

fn move_sibling(state: &mut TreeInteractionState, forward: bool) -> TreeTransition {
    let Some(active) = state.active.clone() else {
        return rejected(TreeDiagnosticCode::NoEligibleNode, "active");
    };
    let Some(node) = state.catalog.node(&active) else {
        return rejected(TreeDiagnosticCode::IneligibleTarget, active.as_str());
    };
    let siblings: Vec<_> = state
        .catalog
        .nodes
        .iter()
        .filter(|candidate| candidate.parent == node.parent && !candidate.is_disabled)
        .map(|candidate| candidate.id.clone())
        .collect();
    let Some(index) = siblings.iter().position(|id| id == &active) else {
        return ignored();
    };
    let next = if forward {
        index.saturating_add(1)
    } else {
        index.saturating_sub(1)
    };
    if next >= siblings.len() || next == index {
        ignored()
    } else {
        set_active(state, siblings[next].clone())
    }
}

fn move_page(state: &mut TreeInteractionState, count: usize, forward: bool) -> TreeTransition {
    if count == 0 {
        return ignored();
    }
    let ids = eligible_visible_ids(state);
    if ids.is_empty() {
        return rejected(TreeDiagnosticCode::NoEligibleNode, "active");
    }
    let current = state
        .active
        .as_ref()
        .and_then(|active| ids.iter().position(|id| id == active))
        .unwrap_or(0);
    let index = if forward {
        current
            .saturating_add(count)
            .min(ids.len().saturating_sub(1))
    } else {
        current.saturating_sub(count)
    };
    set_active(state, ids[index].clone())
}

fn set_active_expansion(state: &mut TreeInteractionState, expand: bool) -> TreeTransition {
    let Some(active) = state.active.clone() else {
        return rejected(TreeDiagnosticCode::NoEligibleNode, "active");
    };
    if !state.catalog.has_children(&active) {
        return ignored();
    }
    let changed = if expand {
        state.expanded.insert(active)
    } else {
        state.expanded.remove(&active)
    };
    if changed {
        accepted(vec![], vec![TreeEvent::ExpansionChanged])
    } else {
        ignored()
    }
}

fn toggle(state: &mut TreeInteractionState) -> TreeTransition {
    let Some(active) = state.active.clone() else {
        return rejected(TreeDiagnosticCode::NoEligibleNode, "active");
    };
    if state.expanded.contains(&active) {
        set_active_expansion(state, false)
    } else {
        set_active_expansion(state, true)
    }
}

fn focus(
    state: &mut TreeInteractionState,
    id: TreeNodeId,
    catalog_generation: u64,
) -> TreeTransition {
    if catalog_generation != state.catalog.generation {
        return rejected(TreeDiagnosticCode::StaleGeneration, id.as_str());
    }
    if !eligible(&state.catalog, &id) || !visible_ids(&state.catalog, &state.expanded).contains(&id)
    {
        return rejected(TreeDiagnosticCode::IneligibleTarget, id.as_str());
    }
    set_active(state, id)
}

fn activate(state: &TreeInteractionState) -> TreeTransition {
    let Some(active) = state.active.clone() else {
        return rejected(TreeDiagnosticCode::NoEligibleNode, "active");
    };
    if !eligible(&state.catalog, &active) {
        return rejected(TreeDiagnosticCode::IneligibleTarget, active.as_str());
    }
    accepted(
        vec![TreeIntent::SelectionProposed(active.clone())],
        vec![TreeEvent::SelectionProposed(active)],
    )
}

fn replace_expanded(
    state: &mut TreeInteractionState,
    expanded: BTreeSet<TreeNodeId>,
    catalog_generation: u64,
) -> TreeTransition {
    if catalog_generation != state.catalog.generation {
        return rejected(TreeDiagnosticCode::StaleGeneration, "catalog");
    }
    if let Err(diagnostic) = validate_expanded(&state.catalog, &expanded) {
        return rejected(diagnostic.code, &diagnostic.subject);
    }
    if state.expanded == expanded {
        return ignored();
    }
    let ancestors = active_ancestors(&state.catalog, state.active.as_ref());
    let previous = state.active.clone();
    state.expanded = expanded;
    repair_active(state, &ancestors);
    let mut events = vec![TreeEvent::ExpansionChanged];
    if state.active != previous
        && let Some(active) = &state.active
    {
        events.push(TreeEvent::ActiveChanged(active.clone()));
    }
    accepted(vec![], events)
}

fn replace_catalog(
    state: &mut TreeInteractionState,
    catalog: TreeCatalog,
    expanded: BTreeSet<TreeNodeId>,
) -> TreeTransition {
    if catalog.generation <= state.catalog.generation {
        return rejected(TreeDiagnosticCode::StaleGeneration, "catalog");
    }
    if let Err(diagnostic) = validate_expanded(&catalog, &expanded) {
        return rejected(diagnostic.code, &diagnostic.subject);
    }
    let ancestors = active_ancestors(&state.catalog, state.active.as_ref());
    let previous = state.active.clone();
    let expansion_changed = state.expanded != expanded;
    state.catalog = catalog;
    state.expanded = expanded;
    repair_active(state, &ancestors);
    let mut events = vec![TreeEvent::CatalogReplaced];
    if expansion_changed {
        events.push(TreeEvent::ExpansionChanged);
    }
    if state.active != previous
        && let Some(active) = &state.active
    {
        events.push(TreeEvent::ActiveChanged(active.clone()));
    }
    accepted(vec![], events)
}

fn replace_policy(state: &mut TreeInteractionState, policy: TreePolicy) -> TreeTransition {
    if state.policy == policy {
        return ignored();
    }
    state.policy = policy;
    accepted(vec![], vec![TreeEvent::PolicyReplaced])
}

fn set_active(state: &mut TreeInteractionState, id: TreeNodeId) -> TreeTransition {
    if state.active.as_ref() == Some(&id) {
        ignored()
    } else {
        state.active = Some(id.clone());
        accepted(vec![], vec![TreeEvent::ActiveChanged(id)])
    }
}

fn validate_expanded(
    catalog: &TreeCatalog,
    expanded: &BTreeSet<TreeNodeId>,
) -> Result<(), TreeDiagnostic> {
    for id in expanded {
        if catalog.node(id).is_none() || !catalog.has_children(id) {
            return Err(TreeDiagnostic::new(
                TreeDiagnosticCode::InvalidExpansion,
                id.as_str(),
            ));
        }
    }
    Ok(())
}

fn eligible(catalog: &TreeCatalog, id: &TreeNodeId) -> bool {
    catalog.node(id).is_some_and(|node| !node.is_disabled)
}

fn active_ancestors(catalog: &TreeCatalog, active: Option<&TreeNodeId>) -> Vec<TreeNodeId> {
    let mut result = Vec::new();
    let mut cursor = active
        .and_then(|id| catalog.node(id))
        .and_then(|node| node.parent.clone());
    while let Some(id) = cursor {
        cursor = catalog.node(&id).and_then(|node| node.parent.clone());
        result.push(id);
    }
    result
}

fn repair_active(state: &mut TreeInteractionState, ancestors: &[TreeNodeId]) {
    let visible = visible_ids(&state.catalog, &state.expanded);
    if state
        .active
        .as_ref()
        .is_some_and(|id| visible.contains(id) && eligible(&state.catalog, id))
    {
        return;
    }
    if state.policy.repair == TreeRepairPolicy::AncestorThenFirst
        && let Some(ancestor) = ancestors
            .iter()
            .find(|id| visible.contains(id) && eligible(&state.catalog, id))
    {
        state.active = Some(ancestor.clone());
        return;
    }
    state.active = visible.into_iter().find(|id| eligible(&state.catalog, id));
}

fn eligible_visible_ids(state: &TreeInteractionState) -> Vec<TreeNodeId> {
    visible_ids(&state.catalog, &state.expanded)
        .into_iter()
        .filter(|id| eligible(&state.catalog, id))
        .collect()
}

fn visible_ids(catalog: &TreeCatalog, expanded: &BTreeSet<TreeNodeId>) -> Vec<TreeNodeId> {
    let mut visible = Vec::with_capacity(catalog.nodes.len());
    let mut stack: Vec<_> = catalog.roots().rev().map(|node| node.id.clone()).collect();
    while let Some(id) = stack.pop() {
        visible.push(id.clone());
        if expanded.contains(&id) {
            let children: Vec<_> = catalog.children(&id).map(|node| node.id.clone()).collect();
            stack.extend(children.into_iter().rev());
        }
    }
    visible
}

fn accepted(intents: Vec<TreeIntent>, events: Vec<TreeEvent>) -> TreeTransition {
    TreeTransition {
        kind: TreeTransitionKind::Accepted,
        intents,
        events,
        diagnostics: vec![],
    }
}
fn ignored() -> TreeTransition {
    TreeTransition {
        kind: TreeTransitionKind::Ignored,
        intents: vec![],
        events: vec![],
        diagnostics: vec![],
    }
}
fn rejected(code: TreeDiagnosticCode, subject: &str) -> TreeTransition {
    TreeTransition {
        kind: TreeTransitionKind::Rejected,
        intents: vec![],
        events: vec![],
        diagnostics: vec![TreeDiagnostic::new(code, subject)],
    }
}

/// Shared visual and semantic tree projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeProjection {
    /// Stable root part.
    pub root: TreeRootPart,
    /// Ordered visible rows.
    pub rows: Vec<TreeRowPart>,
    /// Canonical semantic tree snapshot.
    pub semantics: crate::attention_core::SemanticSnapshot,
}

/// Named tree root projection part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeRootPart {
    /// Stable semantic root identity.
    pub semantic_id: String,
    /// Active semantic descendant.
    pub active_descendant: Option<String>,
}

/// One visible projected tree row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeRowPart {
    /// Stable node identity.
    pub id: TreeNodeId,
    /// Stable semantic identity.
    pub semantic_id: String,
    /// Node label.
    pub label: String,
    /// Zero-based depth for drawing.
    pub depth: usize,
    /// One-based level for semantics.
    pub level: u64,
    /// One-based sibling position.
    pub position: u64,
    /// Sibling set size.
    pub set_size: u64,
    /// Whether direct children exist.
    pub has_children: bool,
    /// Whether direct children are visible.
    pub is_expanded: bool,
    /// Whether the row owns active identity.
    pub is_active: bool,
    /// Whether focus and activation are unavailable.
    pub is_disabled: bool,
    /// Whether this is the last sibling.
    pub is_last_sibling: bool,
    /// Last-sibling flags for each ancestor.
    pub ancestors_last: Vec<bool>,
}

/// Projects visible rows and canonical semantic tree output.
#[must_use]
pub fn project_tree(state: &TreeInteractionState) -> TreeProjection {
    let mut rows = Vec::with_capacity(state.catalog.nodes.len());
    let roots: Vec<_> = state.catalog.roots().map(|node| node.id.clone()).collect();
    project_children(state, None, &roots, 0, &[], &mut rows);
    let root = TreeRootPart {
        semantic_id: TREE_ROOT_SEMANTIC_ID.to_string(),
        active_descendant: state.active.as_ref().map(semantic_id),
    };
    let semantics = tree_semantics(state, &rows);
    TreeProjection {
        root,
        rows,
        semantics,
    }
}

fn project_children(
    state: &TreeInteractionState,
    parent: Option<&TreeNodeId>,
    ids: &[TreeNodeId],
    depth: usize,
    ancestors_last: &[bool],
    rows: &mut Vec<TreeRowPart>,
) {
    let set_size = u64::try_from(ids.len()).unwrap_or(u64::MAX);
    for (index, id) in ids.iter().enumerate() {
        let Some(node) = state.catalog.node(id) else {
            continue;
        };
        debug_assert_eq!(node.parent.as_ref(), parent);
        let is_last = index.saturating_add(1) == ids.len();
        let has_children = state.catalog.has_children(id);
        let is_expanded = has_children && state.expanded.contains(id);
        rows.push(TreeRowPart {
            id: id.clone(),
            semantic_id: semantic_id(id),
            label: node.label.clone(),
            depth,
            level: u64::try_from(depth).unwrap_or(u64::MAX).saturating_add(1),
            position: u64::try_from(index).unwrap_or(u64::MAX).saturating_add(1),
            set_size,
            has_children,
            is_expanded,
            is_active: state.active.as_ref() == Some(id),
            is_disabled: node.is_disabled,
            is_last_sibling: is_last,
            ancestors_last: ancestors_last.to_vec(),
        });
        if is_expanded {
            let children: Vec<_> = state
                .catalog
                .children(id)
                .map(|child| child.id.clone())
                .collect();
            let mut child_ancestors = ancestors_last.to_vec();
            child_ancestors.push(is_last);
            project_children(
                state,
                Some(id),
                &children,
                depth.saturating_add(1),
                &child_ancestors,
                rows,
            );
        }
    }
}

fn tree_semantics(
    state: &TreeInteractionState,
    rows: &[TreeRowPart],
) -> crate::attention_core::SemanticSnapshot {
    use crate::attention_core::{
        SemanticAction, SemanticCollection, SemanticFocusLink, SemanticGeneration, SemanticNode,
        SemanticRole, SemanticSnapshot, SemanticStateKind, SemanticSurface,
    };
    let root_id = TREE_ROOT_SEMANTIC_ID;
    let mut nodes = vec![SemanticNode::new(
        root_id,
        "surface.headless-tree",
        SemanticRole::Tree,
        "Tree",
    )];
    nodes.extend(rows.iter().enumerate().map(|(index, row)| {
        let mut node = SemanticNode::new(
            &row.semantic_id,
            "surface.headless-tree",
            SemanticRole::TreeItem,
            &row.label,
        )
        // Every row is a child of the tree root, so the order key must be unique across the
        // whole list and follow what is on screen. `depth * 1024 + position` repeated for
        // first children of different parents and sorted level by level; the row index is
        // both (level, position and set size are carried by `collection`).
        .child_of(
            root_id,
            u64::try_from(index).unwrap_or(u64::MAX).saturating_add(1),
        );
        node.state.selected = Some(row.is_active);
        if row.has_children {
            node.state.expanded = Some(row.is_expanded);
        }
        node.collection = Some(SemanticCollection {
            level: row.level,
            position: row.position,
            set_size: row.set_size,
        });
        if row.is_disabled {
            node.state = node.state.with_flag(SemanticStateKind::Disabled);
        } else {
            node = node
                .with_action(
                    SemanticAction::Focus,
                    crate::nexus_core::ActionId::new(focus_action_id(&row.id)),
                )
                .with_action(
                    SemanticAction::Select,
                    crate::nexus_core::ActionId::new(select_action_id(&row.id)),
                )
                .with_action(
                    SemanticAction::Activate,
                    crate::nexus_core::ActionId::new(activate_action_id(&row.id)),
                );
            if row.has_children {
                node = node.with_action(
                    if row.is_expanded {
                        SemanticAction::Collapse
                    } else {
                        SemanticAction::Expand
                    },
                    crate::nexus_core::ActionId::new(toggle_action_id(&row.id)),
                );
            }
        }
        node
    }));
    let mut snapshot = SemanticSnapshot::new(
        SemanticGeneration::new(state.generation),
        vec![SemanticSurface::new("surface.headless-tree", root_id)],
        nodes,
    );
    snapshot.focus_links = rows
        .iter()
        .filter(|row| !row.is_disabled)
        .map(|row| SemanticFocusLink {
            focus: crate::attention_core::FocusNodeId::new(focus_action_id(&row.id)),
            semantic: row.semantic_id.clone().into(),
        })
        .collect();
    snapshot
}

const TREE_ROOT_SEMANTIC_ID: &str = "semantic.headless-tree.root";

fn semantic_id(id: &TreeNodeId) -> String {
    format!("semantic.headless-tree.node.{}", id.as_str())
}
fn focus_action_id(id: &TreeNodeId) -> String {
    format!("headless-tree.focus.{}", id.as_str())
}
fn select_action_id(id: &TreeNodeId) -> String {
    format!("headless-tree.select.{}", id.as_str())
}
fn activate_action_id(id: &TreeNodeId) -> String {
    format!("headless-tree.activate.{}", id.as_str())
}
fn toggle_action_id(id: &TreeNodeId) -> String {
    format!("headless-tree.toggle.{}", id.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str, parent: Option<&str>, disabled: bool) -> TreeNode {
        TreeNode {
            id: id.into(),
            parent: parent.map(Into::into),
            label: id.to_string(),
            is_disabled: disabled,
        }
    }
    fn catalog(generation: u64) -> TreeCatalog {
        TreeCatalog::new(
            generation,
            vec![
                node("root", None, false),
                node("a", Some("root"), false),
                node("a1", Some("a"), false),
                node("b", Some("root"), true),
            ],
        )
        .unwrap()
    }
    fn state() -> TreeInteractionState {
        TreeInteractionState::new(catalog(1), BTreeSet::new(), TreePolicy::default()).unwrap()
    }

    #[test]
    fn typeahead_moves_to_the_next_matching_visible_row_and_skips_disabled() {
        let mut state = state();
        let _ = reduce_tree(&mut state, TreeMessage::Expand);

        let first = reduce_tree(&mut state, TreeMessage::Typeahead('a'));
        assert_eq!(first.kind, TreeTransitionKind::Accepted);
        assert_eq!(state.active(), Some(&TreeNodeId::new("a")));

        let wrapped = reduce_tree(&mut state, TreeMessage::Typeahead('r'));
        assert_eq!(wrapped.events, [TreeEvent::ActiveChanged("root".into())]);

        let disabled = reduce_tree(&mut state, TreeMessage::Typeahead('b'));
        assert_eq!(disabled.kind, TreeTransitionKind::Ignored);
        assert_eq!(state.active(), Some(&TreeNodeId::new("root")));
    }

    // r[verify tree_interaction.model.scenario]
    #[test]
    fn catalog_rejects_duplicate_missing_parent_order_depth_and_bounds() {
        assert!(
            TreeCatalog::new(1, vec![node("x", None, false), node("x", None, false)])
                .unwrap_err()
                .iter()
                .any(|issue| issue.code == TreeDiagnosticCode::DuplicateNode)
        );
        assert!(
            TreeCatalog::new(1, vec![node("x", Some("missing"), false)])
                .unwrap_err()
                .iter()
                .any(|issue| issue.code == TreeDiagnosticCode::MissingParent)
        );
        assert!(
            TreeCatalog::new(
                1,
                vec![
                    node("child", Some("parent"), false),
                    node("parent", None, false)
                ]
            )
            .unwrap_err()
            .iter()
            .any(|issue| issue.code == TreeDiagnosticCode::InvalidOrder)
        );
        let oversized = (0..=MAX_TREE_NODES)
            .map(|index| node(&format!("n{index}"), None, false))
            .collect();
        assert!(
            TreeCatalog::new(1, oversized)
                .unwrap_err()
                .iter()
                .any(|issue| issue.code == TreeDiagnosticCode::CatalogTooLarge)
        );
        let cycle = TreeCatalog::new(
            1,
            vec![node("a", Some("b"), false), node("b", Some("a"), false)],
        )
        .unwrap_err();
        assert!(
            cycle
                .iter()
                .any(|issue| issue.code == TreeDiagnosticCode::ParentCycle)
        );
        let deep = (0..=MAX_TREE_DEPTH.saturating_add(1))
            .map(|index| {
                let id = format!("d{index}");
                let parent = index.checked_sub(1).map(|value| format!("d{value}"));
                TreeNode {
                    id: id.into(),
                    parent: parent.map(Into::into),
                    label: "depth".to_string(),
                    is_disabled: false,
                }
            })
            .collect();
        assert!(
            TreeCatalog::new(1, deep)
                .unwrap_err()
                .iter()
                .any(|issue| issue.code == TreeDiagnosticCode::DepthExceeded)
        );
    }

    #[test]
    fn disabled_nodes_are_skipped_and_never_offer_actions() {
        let mut state = state();
        let _ = reduce_tree(&mut state, TreeMessage::Expand);
        let _ = reduce_tree(&mut state, TreeMessage::Last);
        assert_eq!(state.active(), Some(&TreeNodeId::new("a")));
        let projection = project_tree(&state);
        let disabled = projection
            .rows
            .iter()
            .find(|row| row.id.as_str() == "b")
            .unwrap();
        assert!(disabled.is_disabled);
        let semantic = projection
            .semantics
            .nodes
            .iter()
            .find(|node| node.id.as_str() == disabled.semantic_id)
            .unwrap();
        assert!(semantic.actions.is_empty());
    }

    // r[verify tree_interaction.reducer.scenario]
    #[test]
    fn navigation_expansion_activation_cancel_and_collapse_are_deterministic() {
        let mut state = state();
        assert_eq!(state.active(), Some(&TreeNodeId::new("root")));
        let _ = reduce_tree(&mut state, TreeMessage::FirstChild);
        assert_eq!(state.active(), Some(&TreeNodeId::new("a")));
        assert!(state.expanded().contains(&TreeNodeId::new("root")));
        let _ = reduce_tree(&mut state, TreeMessage::FirstChild);
        assert_eq!(state.active(), Some(&TreeNodeId::new("a1")));
        let proposal = reduce_tree(&mut state, TreeMessage::Activate);
        assert_eq!(
            proposal.intents,
            vec![TreeIntent::SelectionProposed("a1".into())]
        );
        let cancel = reduce_tree(&mut state, TreeMessage::Cancel);
        assert_eq!(cancel.intents, vec![TreeIntent::Cancelled]);
        let replacement = reduce_tree(
            &mut state,
            TreeMessage::ReplaceExpanded {
                expanded: BTreeSet::from(["root".into()]),
                catalog_generation: 1,
            },
        );
        assert_eq!(state.active(), Some(&TreeNodeId::new("a")));
        assert_eq!(
            replacement.events,
            vec![
                TreeEvent::ExpansionChanged,
                TreeEvent::ActiveChanged("a".into())
            ]
        );
    }

    #[test]
    fn catalog_replacement_reports_expansion_only_when_expanded_set_changes() {
        let mut state = state();
        let _ = reduce_tree(&mut state, TreeMessage::Expand);
        let expanded = state.expanded().clone();
        let unchanged = reduce_tree(
            &mut state,
            TreeMessage::ReplaceCatalog {
                catalog: catalog(2),
                expanded: expanded.clone(),
            },
        );
        assert_eq!(unchanged.events, vec![TreeEvent::CatalogReplaced]);
        assert_eq!(state.expanded(), &expanded);

        let changed = reduce_tree(
            &mut state,
            TreeMessage::ReplaceCatalog {
                catalog: catalog(3),
                expanded: BTreeSet::new(),
            },
        );
        assert_eq!(
            changed.events,
            vec![TreeEvent::CatalogReplaced, TreeEvent::ExpansionChanged]
        );
        assert!(state.expanded().is_empty());
    }

    #[test]
    fn invalid_and_stale_updates_preserve_state() {
        let mut state = state();
        let before = state.clone();
        let stale = reduce_tree(
            &mut state,
            TreeMessage::FocusNode {
                id: "root".into(),
                catalog_generation: 0,
            },
        );
        assert_eq!(stale.kind, TreeTransitionKind::Rejected);
        assert_eq!(state, before);
        let bad = reduce_tree(
            &mut state,
            TreeMessage::ReplaceCatalog {
                catalog: TreeCatalog::new(2, vec![node("leaf", None, false)]).unwrap(),
                expanded: BTreeSet::from(["leaf".into()]),
            },
        );
        assert_eq!(bad.kind, TreeTransitionKind::Rejected);
        assert_eq!(state, before);
    }

    // r[verify tree_interaction.projection.scenario]
    #[test]
    fn projection_order_collection_actions_and_semantics_share_state() {
        let mut state = state();
        let _ = reduce_tree(&mut state, TreeMessage::Expand);
        let projection = project_tree(&state);
        assert_eq!(
            projection
                .rows
                .iter()
                .map(|row| row.id.as_str())
                .collect::<Vec<_>>(),
            vec!["root", "a", "b"]
        );
        assert_eq!(
            projection.root.active_descendant.as_deref(),
            Some("semantic.headless-tree.node.root")
        );
        assert_eq!(projection.rows[1].level, 2);
        assert_eq!(projection.rows[1].position, 1);
        assert_eq!(projection.rows[1].set_size, 2);
        assert!(projection.rows[2].is_disabled);
        assert!(
            crate::attention_core::validate_semantic_snapshot(&projection.semantics, None)
                .is_valid()
        );
    }

    #[test]
    fn semantics_of_sibling_branches_are_valid_and_follow_the_visible_order() {
        // Two branches at the same depth, both expanded: "a1" and "b1" are each the first
        // child of their parent, so a position-based order key would repeat.
        let catalog = TreeCatalog::new(
            1,
            vec![
                node("a", None, false),
                node("a1", Some("a"), false),
                node("b", None, false),
                node("b1", Some("b"), false),
            ],
        )
        .unwrap();
        let expanded = BTreeSet::from(["a".into(), "b".into()]);
        let state = TreeInteractionState::new(catalog, expanded, TreePolicy::default()).unwrap();

        let projection = project_tree(&state);

        let validation =
            crate::attention_core::validate_semantic_snapshot(&projection.semantics, None);
        assert!(validation.is_valid(), "{:?}", validation.issues);
        let mut by_order: Vec<_> = projection
            .semantics
            .nodes
            .iter()
            .filter(|semantic| semantic.parent.is_some())
            .collect();
        by_order.sort_by_key(|semantic| semantic.order);
        let semantic_order: Vec<_> = by_order
            .iter()
            .map(|semantic| semantic.id.clone())
            .collect();
        let visible_order: Vec<_> = projection
            .rows
            .iter()
            .map(|row| crate::attention_core::SemanticNodeId::from(row.semantic_id.clone()))
            .collect();
        assert_eq!(semantic_order, visible_order);
    }

    #[test]
    fn empty_tree_is_explicit_and_movement_is_rejected() {
        let mut state = TreeInteractionState::new(
            TreeCatalog::new(1, vec![]).unwrap(),
            BTreeSet::new(),
            TreePolicy::default(),
        )
        .unwrap();
        assert!(project_tree(&state).rows.is_empty());
        assert_eq!(
            reduce_tree(&mut state, TreeMessage::Next).diagnostics[0].code,
            TreeDiagnosticCode::NoEligibleNode
        );
    }
}
