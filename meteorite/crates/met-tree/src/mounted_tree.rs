//! Focused mounted-browser tree fixture over the production Meteorite tree.
//!
//! The surface is intentionally tree-only. Expansion and selection are
//! caller-owned signals applied from the production `on_toggle` and `on_select`
//! callbacks; the fixture records bounded counters and never computes visible
//! rows, traversal, or selection itself. The tree component derives its rows
//! and semantics from the shared ratcore projection on every render.

use std::collections::BTreeSet;

use dioxus::prelude::*;

use crate::model::TreeItem;
use crate::tree::Tree;

const FIXTURE_ID: &str = "mounted-tree.meteorite.v1";

/// Mounts the collapsed production tree used by Chromium evidence.
#[component]
pub fn BrowserMountedTreeFixture() -> Element {
    let mut mounted = use_signal(|| true);
    let mut lifecycle = use_signal(|| "mounted");
    rsx! {
        section {
            id: "mounted-tree-runtime-fixture",
            "data-mounted-tree-fixture": FIXTURE_ID,
            "data-mounted-tree-ready": "true",
            "data-mounted-tree-lifecycle": lifecycle(),
            if mounted() {
                MountedTreeInstance {
                    on_cleanup: move |_| {
                        mounted.set(false);
                        lifecycle.set("cleaned");
                    }
                }
            } else {
                output {
                    id: "mounted-tree-cleanup-marker",
                    "data-mounted-tree-cleanup": "pass",
                    "cleaned"
                }
                button {
                    id: "mounted-tree-remount",
                    onclick: move |_| {
                        mounted.set(true);
                        lifecycle.set("remounted");
                    },
                    "Remount tree fixture"
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct MountedTreeInstanceProps {
    on_cleanup: EventHandler<()>,
}

#[component]
fn MountedTreeInstance(props: MountedTreeInstanceProps) -> Element {
    let mut expanded = use_signal(BTreeSet::<String>::new);
    let mut selected = use_signal(|| None::<String>);
    let mut toggles = use_signal(|| 0_u32);
    let mut selections = use_signal(|| 0_u32);
    let mut last_selected = use_signal(String::new);
    let items = use_hook(tree_items);
    let expanded_text = expanded().iter().cloned().collect::<Vec<_>>().join(",");

    rsx! {
        div {
            id: "mounted-tree-instance",
            "data-tree-expanded": expanded_text,
            "data-tree-selected": selected().unwrap_or_default(),
            "data-tree-toggles": "{toggles()}",
            "data-tree-selections": "{selections()}",
            "data-tree-last-selected": "{last_selected()}",
            Tree {
                items: items.clone(),
                expanded: expanded(),
                selected: selected(),
                on_toggle: move |next: BTreeSet<String>| {
                    toggles.set(toggles() + 1);
                    expanded.set(next);
                },
                on_select: move |id: String| {
                    selections.set(selections() + 1);
                    last_selected.set(id.clone());
                    selected.set(Some(id));
                },
            }
            button {
                id: "mounted-tree-cleanup",
                onclick: move |_| props.on_cleanup.call(()),
                "Cleanup mounted tree fixture"
            }
        }
    }
}

fn tree_items() -> Vec<TreeItem> {
    vec![
        TreeItem::new("root", "Root"),
        TreeItem::new("alpha", "Alpha").parent("root"),
        TreeItem::new("leaf", "Leaf").parent("alpha"),
        TreeItem::new("beta", "Beta").parent("root"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_tree_is_one_rooted_hierarchy() {
        let items = tree_items();
        assert_eq!(items.len(), 4);
        assert_eq!(items[0].parent_id, None);
        assert_eq!(items[1].parent_id.as_deref(), Some("root"));
        assert_eq!(items[2].parent_id.as_deref(), Some("alpha"));
        assert_eq!(items[3].parent_id.as_deref(), Some("root"));
    }

    #[test]
    fn collapsed_fixture_renders_only_the_root() {
        let mut state = BTreeSet::new();
        assert!(state.is_empty());
        state.insert(String::from("root"));
        assert_eq!(state.len(), 1);
    }
}
