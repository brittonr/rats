//! Mutable tree state: cursor, scroll, expand/collapse tracking.

use std::collections::BTreeSet;

use crate::keymap::TreeAction;
use crate::model::{NodeId, TreeData, VisibleRow};
use ratcore::headless_components::{
    TREE_MAX_DEPTH, TREE_MAX_NODES, TREE_MAX_TEXT_BYTES, TreeCatalog, TreeIntent,
    TreeInteractionState, TreeMessage, TreeNode, TreeNodeId, TreePolicy, project_tree, reduce_tree,
};

// r[impl tree_interaction.adapters]
// r[verify tree_interaction.adapters.scenario]

/// Mutable state for a tree widget.
///
/// Tracks which nodes are expanded, the cursor position (index into the flat
/// visible-row list), and the scroll offset for viewport clipping.
#[derive(Debug, Clone)]
pub struct TreeState {
    /// Cursor index into `visible_rows`.
    pub cursor: usize,
    /// First visible row in the viewport.
    pub scroll_offset: usize,
    /// Set of expanded node ids.
    pub expanded: BTreeSet<NodeId>,
    /// Cached flat list of visible rows, recomputed on expand/collapse.
    pub visible_rows: Vec<VisibleRow>,
    /// Pane height in rows the application last reported; zero until it reports
    /// one. The model keeps the cursor inside this viewport so that rendering
    /// never has to.
    viewport_height: usize,
    shared: TreeInteractionState,
}

impl TreeState {
    /// Create initial state with all nodes collapsed.
    pub fn new(data: &dyn TreeData) -> Self {
        let catalog = tree_catalog(data, 1);
        let shared = TreeInteractionState::new(catalog, BTreeSet::new(), TreePolicy::default())
            .expect("TreeData must describe a valid bounded tree");
        let mut state = Self {
            cursor: 0,
            scroll_offset: 0,
            expanded: BTreeSet::new(),
            visible_rows: Vec::new(),
            viewport_height: 0,
            shared,
        };
        state.sync_public();
        state
    }

    /// Recompute the cached visible rows from the data and expand state.
    pub fn recompute(&mut self, data: &dyn TreeData) {
        self.sync_shared_from_public();
        let generation = self.shared.catalog().generation().saturating_add(1);
        let catalog = tree_catalog(data, generation);
        let expanded = self
            .expanded
            .iter()
            .map(|id| shared_id(*id))
            .filter(|id| catalog.has_children(id))
            .collect();
        let _ = reduce_tree(
            &mut self.shared,
            TreeMessage::ReplaceCatalog { catalog, expanded },
        );
        self.sync_public();
        self.ensure_cursor_visible(self.viewport_height);
    }

    /// Expand the node under the cursor. No-op if it's a leaf or already expanded.
    pub fn expand(&mut self, _data: &dyn TreeData) {
        self.dispatch(TreeMessage::Expand);
    }

    /// Collapse the node under the cursor. No-op if it's a leaf or already collapsed.
    pub fn collapse(&mut self, _data: &dyn TreeData) {
        self.dispatch(TreeMessage::Collapse);
    }

    /// Toggle expand/collapse on the node under the cursor.
    pub fn toggle(&mut self, _data: &dyn TreeData) {
        self.dispatch(TreeMessage::Toggle);
    }

    // ── Cursor navigation ───────────────────────────────────────────────

    /// Move cursor down one row, clamped at the last row.
    pub fn move_down(&mut self) {
        self.dispatch(TreeMessage::Next);
    }

    /// Move cursor up one row, clamped at row 0.
    pub fn move_up(&mut self) {
        self.dispatch(TreeMessage::Previous);
    }

    /// Jump cursor to the first row.
    pub fn jump_first(&mut self) {
        self.dispatch(TreeMessage::First);
    }

    /// Jump cursor to the last row.
    pub fn jump_last(&mut self) {
        self.dispatch(TreeMessage::Last);
    }

    /// Move cursor to the parent of the current node.
    pub fn navigate_parent(&mut self, _data: &dyn TreeData) {
        self.dispatch(TreeMessage::Parent);
    }

    /// Move cursor to the first child of the current node.
    /// Auto-expands if the node is collapsed.
    pub fn navigate_first_child(&mut self, _data: &dyn TreeData) {
        self.dispatch(TreeMessage::FirstChild);
    }

    /// Move cursor to the next sibling (same parent, next in order).
    pub fn next_sibling(&mut self, _data: &dyn TreeData) {
        self.dispatch(TreeMessage::NextSibling);
    }

    /// Move cursor to the previous sibling (same parent, previous in order).
    pub fn prev_sibling(&mut self, _data: &dyn TreeData) {
        self.dispatch(TreeMessage::PreviousSibling);
    }

    /// Move cursor down by page_size rows.
    pub fn page_down(&mut self, page_size: usize) {
        self.dispatch(TreeMessage::PageNext(page_size));
    }

    /// Move cursor up by page_size rows.
    pub fn page_up(&mut self, page_size: usize) {
        self.dispatch(TreeMessage::PagePrevious(page_size));
    }

    // ── Scroll ──────────────────────────────────────────────────────────

    /// Pane height in rows the application last reported, or zero when it has
    /// not reported one.
    #[must_use]
    pub fn viewport_height(&self) -> usize {
        self.viewport_height
    }

    /// Records the pane height the application will draw into and pulls the
    /// scroll offset far enough to keep the cursor inside it.
    pub fn set_viewport_height(&mut self, viewport_height: usize) {
        self.viewport_height = viewport_height;
        self.ensure_cursor_visible(viewport_height);
    }

    /// Adjust scroll_offset so the cursor is visible within the viewport.
    pub fn ensure_cursor_visible(&mut self, viewport_height: usize) {
        if viewport_height == 0 {
            return;
        }
        if self.cursor < self.scroll_offset {
            self.scroll_offset = self.cursor;
        } else if self.cursor >= self.scroll_offset + viewport_height {
            self.scroll_offset = self.cursor + 1 - viewport_height;
        }
    }

    // ── Action dispatch ─────────────────────────────────────────────────

    /// Apply a `TreeAction` to this state. Returns `Some(node_id)` for
    /// `TreeAction::Select`, `None` otherwise.
    pub fn apply(
        &mut self,
        action: TreeAction,
        data: &dyn TreeData,
        viewport_height: usize,
    ) -> Option<NodeId> {
        self.set_viewport_height(viewport_height);
        let mut selected = None;
        match action {
            TreeAction::Up => self.move_up(),
            TreeAction::Down => self.move_down(),
            TreeAction::First => self.jump_first(),
            TreeAction::Last => self.jump_last(),
            TreeAction::Expand => self.expand(data),
            TreeAction::Collapse => self.collapse(data),
            TreeAction::Toggle => self.toggle(data),
            TreeAction::Parent => self.navigate_parent(data),
            TreeAction::FirstChild => self.navigate_first_child(data),
            TreeAction::NextSibling => self.next_sibling(data),
            TreeAction::PrevSibling => self.prev_sibling(data),
            TreeAction::PageUp => self.page_up(viewport_height),
            TreeAction::PageDown => self.page_down(viewport_height),
            TreeAction::Select => {
                selected = self
                    .dispatch(TreeMessage::Activate)
                    .intents
                    .into_iter()
                    .find_map(|intent| match intent {
                        TreeIntent::SelectionProposed(id) => node_id(&id),
                        TreeIntent::Cancelled => None,
                    });
            }
        }
        selected
    }

    // ── Helpers ─────────────────────────────────────────────────────────

    /// Node id at the current cursor position, if any.
    pub fn cursor_node_id(&self) -> Option<NodeId> {
        self.visible_rows.get(self.cursor).map(|r| r.node_id)
    }

    fn clamp_cursor(&mut self) {
        if !self.visible_rows.is_empty() {
            self.cursor = self.cursor.min(self.visible_rows.len() - 1);
        } else {
            self.cursor = 0;
        }
    }

    fn dispatch(&mut self, message: TreeMessage) -> ratcore::headless_components::TreeTransition {
        self.sync_shared_from_public();
        let transition = reduce_tree(&mut self.shared, message);
        self.sync_public();
        self.ensure_cursor_visible(self.viewport_height);
        transition
    }

    fn sync_shared_from_public(&mut self) {
        let expanded: BTreeSet<_> = self
            .expanded
            .iter()
            .map(|id| shared_id(*id))
            .filter(|id| self.shared.catalog().has_children(id))
            .collect();
        let generation = self.shared.catalog().generation();
        let _ = reduce_tree(
            &mut self.shared,
            TreeMessage::ReplaceExpanded {
                expanded,
                catalog_generation: generation,
            },
        );
        if let Some(row) = self.visible_rows.get(self.cursor) {
            let _ = reduce_tree(
                &mut self.shared,
                TreeMessage::FocusNode {
                    id: shared_id(row.node_id),
                    catalog_generation: generation,
                },
            );
        }
    }

    fn sync_public(&mut self) {
        let projection = project_tree(&self.shared);
        self.expanded = self.shared.expanded().iter().filter_map(node_id).collect();
        self.visible_rows = projection
            .rows
            .into_iter()
            .filter_map(|row| {
                Some(VisibleRow {
                    node_id: node_id(&row.id)?,
                    depth: row.depth,
                    position: usize::try_from(row.position).ok()?,
                    set_size: usize::try_from(row.set_size).ok()?,
                    has_children: row.has_children,
                    is_expanded: row.is_expanded,
                    is_last_sibling: row.is_last_sibling,
                    ancestors_last: row.ancestors_last,
                })
            })
            .collect();
        self.cursor = self
            .shared
            .active()
            .and_then(|active| {
                self.visible_rows
                    .iter()
                    .position(|row| shared_id(row.node_id) == *active)
            })
            .unwrap_or(0);
        self.clamp_cursor();
    }
}

fn shared_id(id: NodeId) -> TreeNodeId {
    TreeNodeId::new(id.get().to_string())
}

fn node_id(id: &TreeNodeId) -> Option<NodeId> {
    id.as_str().parse::<u32>().ok().map(NodeId::new)
}

/// What the shared catalog (which rejects empty labels) holds for an empty label.
const EMPTY_LABEL: &str = " ";

/// A label the shared catalog accepts: non-empty and at most `TREE_MAX_TEXT_BYTES` bytes, cut at
/// a character boundary. Rows are painted from `TreeData`, so this copy is never displayed.
fn catalog_label(label: &str) -> String {
    if label.is_empty() {
        return EMPTY_LABEL.to_string();
    }
    let mut end = label.len().min(TREE_MAX_TEXT_BYTES);
    while !label.is_char_boundary(end) {
        end -= 1;
    }
    label[..end].to_string()
}

/// Walks `data` depth-first into the shared catalog.
///
/// The catalog bounds its size and nesting, so larger or deeper `TreeData` is cut off here:
/// every kept node's parent precedes it, so what remains is still a valid catalog. Data that is
/// not a tree (a node reachable twice) is a caller bug and panics.
fn tree_catalog(data: &dyn TreeData, generation: u64) -> TreeCatalog {
    let mut nodes = Vec::new();
    let mut stack: Vec<_> = (0..data.root_count())
        .rev()
        .map(|index| (data.root(index), None, 0))
        .collect();
    while let Some((id, parent, ancestors)) = stack.pop() {
        nodes.push(TreeNode {
            id: shared_id(id),
            parent,
            label: catalog_label(data.node_label(id)),
            is_disabled: false,
        });
        if nodes.len() >= TREE_MAX_NODES {
            break;
        }
        if ancestors >= TREE_MAX_DEPTH {
            continue;
        }
        stack.extend(
            (0..data.child_count(id))
                .rev()
                .map(|index| (data.child(id, index), Some(shared_id(id)), ancestors + 1)),
        );
    }
    TreeCatalog::new(generation, nodes).expect("TreeData must describe a valid bounded tree")
}

// ── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SimpleTree;

    const fn node(value: u32) -> NodeId {
        NodeId::new(value)
    }

    fn expand_root_and_a(state: &mut TreeState) {
        state.expanded.insert(node(0));
        state.expanded.insert(node(1));
    }

    fn sample_tree() -> SimpleTree {
        // root(0)
        //   ├─ a(1)
        //   │  ├─ a1(3)
        //   │  └─ a2(4)
        //   └─ b(2)
        //      └─ b1(5)
        SimpleTree::new(vec![
            (node(0), None, "root".into()),
            (node(1), Some(node(0)), "a".into()),
            (node(2), Some(node(0)), "b".into()),
            (node(3), Some(node(1)), "a1".into()),
            (node(4), Some(node(1)), "a2".into()),
            (node(5), Some(node(2)), "b1".into()),
        ])
    }

    #[test]
    fn new_state_starts_at_zero() {
        let tree = sample_tree();
        let state = TreeState::new(&tree);
        assert_eq!(state.cursor, 0);
        assert_eq!(state.scroll_offset, 0);
        assert!(state.expanded.is_empty());
        assert_eq!(state.visible_rows.len(), 1); // just root
    }

    #[test]
    fn a_tree_larger_than_the_catalog_bound_is_truncated_instead_of_panicking() {
        let mut nodes = vec![(node(0), None, "root".into())];
        nodes.extend((1..2_000).map(|id| (node(id), Some(node(0)), format!("n{id}"))));
        let tree = SimpleTree::new(nodes);

        let mut state = TreeState::new(&tree);
        state.expand(&tree);

        // The shared catalog holds 1_024 nodes: the root and the first 1_023 children.
        assert_eq!(state.visible_rows.len(), 1_024);
    }

    #[test]
    fn labels_the_shared_catalog_rejects_do_not_panic_the_state() {
        let tree = SimpleTree::new(vec![
            (node(0), None, String::new()),
            (node(1), Some(node(0)), "x".repeat(400)),
            (node(2), Some(node(0)), "é".repeat(200)),
        ]);

        let mut state = TreeState::new(&tree);
        state.expand(&tree);

        assert_eq!(state.visible_rows.len(), 3);
    }

    #[test]
    fn nesting_deeper_than_the_catalog_bound_is_truncated_instead_of_panicking() {
        let chain = (0..100).map(|id| (node(id), id.checked_sub(1).map(node), format!("n{id}")));
        let tree = SimpleTree::new(chain.collect());

        let mut state = TreeState::new(&tree);
        state.expanded = (0..100).map(node).collect();
        state.recompute(&tree);

        // The root has no ancestors and the catalog accepts nodes with up to 64 of them.
        assert_eq!(state.visible_rows.len(), 65);
    }

    #[test]
    fn expand_and_collapse() {
        let tree = sample_tree();
        let mut state = TreeState::new(&tree);

        // Expand root
        state.expand(&tree);
        assert_eq!(state.visible_rows.len(), 3); // root, a, b
        assert!(state.expanded.contains(&0));

        // Collapse root
        state.collapse(&tree);
        assert_eq!(state.visible_rows.len(), 1);
        assert!(!state.expanded.contains(&0));
    }

    #[test]
    fn expand_leaf_is_noop() {
        let tree = sample_tree();
        let mut state = TreeState::new(&tree);
        state.expand(&tree); // expand root
        state.cursor = 1; // move to "a"
        state.expand(&tree); // expand "a"
        state.cursor = 2; // move to "a1" (leaf)
        let prev_len = state.visible_rows.len();
        state.expand(&tree); // no-op
        assert_eq!(state.visible_rows.len(), prev_len);
    }

    #[test]
    fn toggle_flips() {
        let tree = sample_tree();
        let mut state = TreeState::new(&tree);

        state.toggle(&tree);
        assert!(state.expanded.contains(&0));
        assert_eq!(state.visible_rows.len(), 3);

        state.toggle(&tree);
        assert!(!state.expanded.contains(&0));
        assert_eq!(state.visible_rows.len(), 1);
    }

    #[test]
    fn move_up_down_clamp() {
        let tree = sample_tree();
        let mut state = TreeState::new(&tree);
        state.expand(&tree); // root,a,b

        state.move_down();
        assert_eq!(state.cursor, 1);
        state.move_down();
        assert_eq!(state.cursor, 2);
        state.move_down(); // clamp
        assert_eq!(state.cursor, 2);

        state.move_up();
        assert_eq!(state.cursor, 1);
        state.move_up();
        assert_eq!(state.cursor, 0);
        state.move_up(); // clamp
        assert_eq!(state.cursor, 0);
    }

    #[test]
    fn jump_first_last() {
        let tree = sample_tree();
        let mut state = TreeState::new(&tree);
        state.expand(&tree);

        state.jump_last();
        assert_eq!(state.cursor, 2);

        state.jump_first();
        assert_eq!(state.cursor, 0);
    }

    #[test]
    fn navigate_parent() {
        let tree = sample_tree();
        let mut state = TreeState::new(&tree);
        expand_root_and_a(&mut state);
        state.recompute(&tree); // root,a,a1,a2,b

        state.cursor = 2; // a1
        state.navigate_parent(&tree);
        assert_eq!(state.cursor, 1); // a

        state.navigate_parent(&tree);
        assert_eq!(state.cursor, 0); // root

        // Root has no parent — no-op
        state.navigate_parent(&tree);
        assert_eq!(state.cursor, 0);
    }

    #[test]
    fn navigate_first_child() {
        let tree = sample_tree();
        let mut state = TreeState::new(&tree);

        // Root is collapsed — should auto-expand
        state.navigate_first_child(&tree);
        assert!(state.expanded.contains(&0));
        assert_eq!(state.cursor_node_id(), Some(node(1))); // moved to "a"
    }

    #[test]
    fn navigate_first_child_leaf_noop() {
        let tree = sample_tree();
        let mut state = TreeState::new(&tree);
        expand_root_and_a(&mut state);
        state.recompute(&tree);

        state.cursor = 2; // a1 (leaf)
        state.navigate_first_child(&tree);
        assert_eq!(state.cursor, 2); // unchanged
    }

    #[test]
    fn next_prev_sibling() {
        let tree = sample_tree();
        let mut state = TreeState::new(&tree);
        expand_root_and_a(&mut state);
        state.recompute(&tree); // root,a,a1,a2,b

        // a1 → a2
        state.cursor = 2; // a1
        state.next_sibling(&tree);
        assert_eq!(state.cursor_node_id(), Some(node(4))); // a2

        // a2 → no next sibling
        state.next_sibling(&tree);
        assert_eq!(state.cursor_node_id(), Some(node(4))); // unchanged

        // a2 → a1
        state.prev_sibling(&tree);
        assert_eq!(state.cursor_node_id(), Some(node(3))); // a1

        // a1 → no prev sibling
        state.prev_sibling(&tree);
        assert_eq!(state.cursor_node_id(), Some(node(3))); // unchanged
    }

    #[test]
    fn sibling_skips_descendants() {
        let tree = sample_tree();
        let mut state = TreeState::new(&tree);
        expand_root_and_a(&mut state);
        state.recompute(&tree); // root,a,a1,a2,b

        // a → b (skips a's children)
        state.cursor = 1; // a
        state.next_sibling(&tree);
        assert_eq!(state.cursor_node_id(), Some(node(2))); // b

        // b → a
        state.prev_sibling(&tree);
        assert_eq!(state.cursor_node_id(), Some(node(1))); // a
    }

    #[test]
    fn page_up_down() {
        let tree = SimpleTree::new(
            (0..20)
                .map(|value| (node(value), None, format!("n{value}")))
                .collect(),
        );
        let mut state = TreeState::new(&tree);
        assert_eq!(state.visible_rows.len(), 20);

        state.page_down(5);
        assert_eq!(state.cursor, 5);

        state.page_down(5);
        assert_eq!(state.cursor, 10);

        state.page_up(3);
        assert_eq!(state.cursor, 7);

        state.page_up(100); // clamp to 0
        assert_eq!(state.cursor, 0);

        state.page_down(100); // clamp to last
        assert_eq!(state.cursor, 19);
    }

    #[test]
    fn scroll_follows_cursor() {
        let tree = SimpleTree::new(
            (0..20)
                .map(|value| (node(value), None, format!("n{value}")))
                .collect(),
        );
        let mut state = TreeState::new(&tree);

        state.cursor = 15;
        state.ensure_cursor_visible(10);
        // cursor 15 should be last visible → scroll = 15 - 10 + 1 = 6
        assert_eq!(state.scroll_offset, 6);

        state.cursor = 3;
        state.ensure_cursor_visible(10);
        // cursor 3 < scroll 6 → scroll = 3
        assert_eq!(state.scroll_offset, 3);
    }

    #[test]
    fn apply_dispatches_select() {
        let tree = sample_tree();
        let mut state = TreeState::new(&tree);

        let result = state.apply(TreeAction::Select, &tree, 20);
        assert_eq!(result, Some(node(0))); // root

        state.apply(TreeAction::Expand, &tree, 20);
        state.apply(TreeAction::Down, &tree, 20);
        let result = state.apply(TreeAction::Select, &tree, 20);
        assert_eq!(result, Some(node(1))); // a
    }

    #[test]
    fn apply_non_select_returns_none() {
        let tree = sample_tree();
        let mut state = TreeState::new(&tree);

        assert_eq!(state.apply(TreeAction::Down, &tree, 20), None);
        assert_eq!(state.apply(TreeAction::Up, &tree, 20), None);
        assert_eq!(state.apply(TreeAction::Toggle, &tree, 20), None);
    }

    #[test]
    fn cursor_adjust_on_collapse() {
        let tree = sample_tree();
        let mut state = TreeState::new(&tree);
        expand_root_and_a(&mut state);
        state.recompute(&tree); // root,a,a1,a2,b

        // Put cursor on a1 (index 2), then collapse via toggle on root
        state.cursor = 2;
        // Manually collapse root — cursor was on descendant
        state.cursor = 0; // move to root first
        state.toggle(&tree);
        // root is now collapsed, only root visible
        assert_eq!(state.visible_rows.len(), 1);
        assert_eq!(state.cursor, 0);
    }

    // r[verify tree_interaction.adapters.scenario]
    #[test]
    fn terminal_adapter_converges_with_shared_messages_and_projection() {
        let tree = sample_tree();
        let mut terminal = TreeState::new(&tree);
        let mut direct = TreeInteractionState::new(
            tree_catalog(&tree, 1),
            BTreeSet::new(),
            TreePolicy::default(),
        )
        .unwrap();
        for (action, message) in [
            (TreeAction::Expand, TreeMessage::Expand),
            (TreeAction::Down, TreeMessage::Next),
            (TreeAction::Expand, TreeMessage::Expand),
            (TreeAction::Down, TreeMessage::Next),
        ] {
            let _ = terminal.apply(action, &tree, 20);
            let _ = reduce_tree(&mut direct, message);
            assert_eq!(
                terminal.cursor_node_id().map(shared_id),
                direct.active().cloned()
            );
            assert_eq!(
                terminal
                    .visible_rows
                    .iter()
                    .map(|row| shared_id(row.node_id))
                    .collect::<Vec<_>>(),
                project_tree(&direct)
                    .rows
                    .into_iter()
                    .map(|row| row.id)
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn empty_tree_operations() {
        let tree = SimpleTree::new(vec![]);
        let mut state = TreeState::new(&tree);

        assert_eq!(state.cursor, 0);
        assert!(state.visible_rows.is_empty());

        // All operations should be no-ops, no panics
        state.move_up();
        state.move_down();
        state.jump_first();
        state.jump_last();
        state.expand(&tree);
        state.collapse(&tree);
        state.toggle(&tree);
        state.navigate_parent(&tree);
        state.navigate_first_child(&tree);
        state.next_sibling(&tree);
        state.prev_sibling(&tree);
        state.page_up(10);
        state.page_down(10);
        state.ensure_cursor_visible(10);

        assert_eq!(state.cursor_node_id(), None);
        assert_eq!(state.apply(TreeAction::Select, &tree, 20), None);
    }
}
