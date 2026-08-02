//! Tree data model: items, flattening, and visible-row computation.
//!
//! Uses ratcore's tree walk algorithm under the hood. The `TreeItem` struct
//! provides the Dioxus-friendly String-based API; a private adapter bridges
//! it to ratcore's `TreeData` trait.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;

use ratcore::tree::TreeData;
use ratcore::tree::{self as rc};

/// A single node in the tree.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeItem {
    pub id: String,
    pub label: String,
    pub parent_id: Option<String>,
    pub icon: Option<String>,
}

impl TreeItem {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            parent_id: None,
            icon: None,
        }
    }

    pub fn parent(mut self, parent_id: impl Into<String>) -> Self {
        self.parent_id = Some(parent_id.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

/// A flattened visible row produced by walking expanded nodes.
#[derive(Debug, Clone, PartialEq)]
pub struct VisibleRow {
    pub id: String,
    pub label: String,
    pub icon: Option<String>,
    pub depth: usize,
    pub position: usize,
    pub set_size: usize,
    pub has_children: bool,
    pub is_expanded: bool,
    pub is_last_sibling: bool,
    /// Per-ancestor flag: true if that ancestor is the last sibling at its
    /// level (so the guide connector should be blank, not │).
    pub ancestors_last: Vec<bool>,
}

// ── Adapter: Vec<TreeItem> → ratcore::tree::TreeData ────────────────────────

struct TreeItemsAdapter {
    items: Vec<TreeItem>,
    roots: Vec<rc::NodeId>,
    children: BTreeMap<rc::NodeId, Vec<rc::NodeId>>,
    id_to_node: HashMap<String, rc::NodeId>,
    parent_node: Vec<Option<rc::NodeId>>,
}

impl TreeItemsAdapter {
    fn new(items: &[TreeItem]) -> Self {
        let id_to_node: HashMap<String, rc::NodeId> =
            items.iter().enumerate().map(|(index, item)| (item.id.clone(), node_id_from_index(index))).collect();

        let mut roots = Vec::new();
        let mut children: BTreeMap<rc::NodeId, Vec<rc::NodeId>> = BTreeMap::new();
        let mut parent_node = vec![None; items.len()];

        for (index, item) in items.iter().enumerate() {
            let node = node_id_from_index(index);
            match item.parent_id.as_ref().and_then(|pid| id_to_node.get(pid.as_str())) {
                Some(&parent) => {
                    children.entry(parent).or_default().push(node);
                    parent_node[index] = Some(parent);
                }
                None if item.parent_id.is_none() => {
                    roots.push(node);
                }
                None => {
                    // Parent ID given but not found — treat as root.
                    roots.push(node);
                }
            }
        }

        Self {
            items: items.to_vec(),
            roots,
            children,
            id_to_node,
            parent_node,
        }
    }
}

impl TreeData for TreeItemsAdapter {
    fn root_count(&self) -> usize {
        self.roots.len()
    }

    fn root(&self, index: usize) -> rc::NodeId {
        self.roots[index]
    }

    fn child_count(&self, node: rc::NodeId) -> usize {
        self.children.get(&node).map_or(0, Vec::len)
    }

    fn child(&self, node: rc::NodeId, index: usize) -> rc::NodeId {
        self.children[&node][index]
    }

    fn node_label(&self, node: rc::NodeId) -> &str {
        &self.items[index_from_node_id(node)].label
    }

    fn node_icon(&self, node: rc::NodeId) -> Option<&str> {
        self.items[index_from_node_id(node)].icon.as_deref()
    }

    fn parent(&self, node: rc::NodeId) -> Option<rc::NodeId> {
        self.parent_node[index_from_node_id(node)]
    }
}

fn node_id_from_index(index: usize) -> rc::NodeId {
    rc::NodeId::try_from(index).expect("tree item index exceeds ratcore NodeId range")
}

fn index_from_node_id(node: rc::NodeId) -> usize {
    usize::try_from(node.get()).expect("ratcore NodeId must fit usize")
}

/// Build the flat visible-row list from items + expanded set.
///
/// Delegates to ratcore's tree walk, then maps back to String-based rows.
pub fn compute_visible_rows(items: &[TreeItem], expanded: &BTreeSet<String>) -> Vec<VisibleRow> {
    let adapter = TreeItemsAdapter::new(items);

    // Convert String expanded set → ratcore node id expanded set.
    let expanded_nodes: BTreeSet<rc::NodeId> =
        expanded.iter().filter_map(|id| adapter.id_to_node.get(id.as_str()).copied()).collect();

    let rc_rows = rc::compute_visible_rows(&adapter, &expanded_nodes);

    rc_rows
        .into_iter()
        .map(|r| {
            let item = &adapter.items[index_from_node_id(r.node_id)];
            VisibleRow {
                id: item.id.clone(),
                label: item.label.clone(),
                icon: item.icon.clone(),
                depth: r.depth,
                position: r.position,
                set_size: r.set_size,
                has_children: r.has_children,
                is_expanded: r.is_expanded,
                is_last_sibling: r.is_last_sibling,
                ancestors_last: r.ancestors_last,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_items() -> Vec<TreeItem> {
        vec![
            TreeItem::new("0", "root"),
            TreeItem::new("1", "a").parent("0"),
            TreeItem::new("2", "b").parent("0"),
            TreeItem::new("3", "a1").parent("1"),
            TreeItem::new("4", "a2").parent("1"),
            TreeItem::new("5", "b1").parent("2"),
        ]
    }

    #[test]
    fn all_collapsed_shows_only_roots() {
        let rows = compute_visible_rows(&sample_items(), &BTreeSet::new());
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, "0");
        assert!(!rows[0].is_expanded);
    }

    #[test]
    fn expand_root() {
        let expanded = BTreeSet::from(["0".into()]);
        let rows = compute_visible_rows(&sample_items(), &expanded);
        let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, vec!["0", "1", "2"]);
        assert!(rows[0].is_expanded);
        assert_eq!(rows[1].depth, 1);
    }

    #[test]
    fn nested_expand() {
        let expanded = BTreeSet::from(["0".into(), "1".into()]);
        let rows = compute_visible_rows(&sample_items(), &expanded);
        let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, vec!["0", "1", "3", "4", "2"]);
        assert_eq!(rows[2].depth, 2);
    }

    #[test]
    fn last_sibling_flags() {
        let expanded = BTreeSet::from(["0".into(), "1".into()]);
        let rows = compute_visible_rows(&sample_items(), &expanded);
        assert!(!rows[1].is_last_sibling);
        assert!(rows[4].is_last_sibling);
        assert_eq!(rows[2].ancestors_last, vec![true, false]);
    }

    #[test]
    fn empty_items() {
        let rows = compute_visible_rows(&[], &BTreeSet::new());
        assert!(rows.is_empty());
    }

    #[test]
    fn multiple_roots() {
        let items = vec![TreeItem::new("a", "Alpha"), TreeItem::new("b", "Beta")];
        let rows = compute_visible_rows(&items, &BTreeSet::new());
        assert_eq!(rows.len(), 2);
        assert!(!rows[0].is_last_sibling);
        assert!(rows[1].is_last_sibling);
    }
}
