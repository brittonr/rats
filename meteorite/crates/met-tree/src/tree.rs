//! Tree Dioxus component.

use std::collections::BTreeSet;

use dioxus::prelude::*;
use ratcore::headless_components::TreeCatalog;
use ratcore::headless_components::TreeEvent;
use ratcore::headless_components::TreeIntent;
use ratcore::headless_components::TreeInteractionState;
use ratcore::headless_components::TreeMessage;
use ratcore::headless_components::TreeNode;
use ratcore::headless_components::TreeNodeId;
use ratcore::headless_components::TreePolicy;
use ratcore::headless_components::TreeTransition;
use ratcore::headless_components::project_tree;
use ratcore::headless_components::reduce_tree;

use crate::model::TreeItem;

// r[impl tree_interaction.adapters]
// r[verify tree_interaction.adapters.scenario]

#[derive(Props, Clone, PartialEq)]
pub struct TreeProps {
    /// Flat list of tree items with parent pointers.
    pub items: Vec<TreeItem>,
    /// Called when a node is selected (clicked or Enter pressed).
    #[props(default)]
    pub on_select: Option<EventHandler<String>>,
    /// Called when expand/collapse state changes. Receives the full set.
    #[props(default)]
    pub on_toggle: Option<EventHandler<BTreeSet<String>>>,
    /// Externally controlled expanded set. If omitted, the tree manages its own.
    #[props(default)]
    pub expanded: Option<BTreeSet<String>>,
    /// Show guide lines (│ ├ └) connecting nodes. Default true.
    #[props(default = true)]
    pub show_guides: bool,
    /// Extra CSS class on the root element.
    #[props(default)]
    pub class: String,
}

#[component]
pub fn Tree(props: TreeProps) -> Element {
    let initial_items = props.items.clone();
    let initial_expanded = props.expanded.clone().unwrap_or_default();
    let mut state = use_signal(move || tree_state(&initial_items, &initial_expanded));

    // `items` and `expanded` are plain props: without `use_reactive` this effect reran only when
    // `state` changed, so a parent replacing the items or the expanded set was not applied until
    // the next user action. Reading `state` inside still re-enforces a controlled `expanded` after
    // the user toggles a node.
    use_effect(use_reactive((&props.items, &props.expanded), move |(items, external_expanded)| {
        let item_facts: Vec<_> = items.iter().map(item_fact).collect();
        let needs_catalog = {
            let current = state.read();
            current.catalog().nodes().iter().map(node_fact).ne(item_facts.iter().cloned())
        };
        if needs_catalog {
            let generation = state.read().catalog().generation().saturating_add(1);
            if let Ok(catalog) = tree_catalog(generation, &items) {
                let expanded = external_expanded
                    .clone()
                    .unwrap_or_else(|| state.read().expanded().iter().map(|id| id.as_str().to_string()).collect());
                let expanded =
                    expanded.into_iter().map(TreeNodeId::new).filter(|id| catalog.has_children(id)).collect();
                let _ = reduce_tree(&mut state.write(), TreeMessage::ReplaceCatalog { catalog, expanded });
            }
        } else if let Some(expanded) = &external_expanded {
            let catalog_generation = state.read().catalog().generation();
            let expanded: BTreeSet<TreeNodeId> =
                expanded.iter().map(TreeNodeId::from).filter(|id| state.read().catalog().has_children(id)).collect();
            // Dropping a write guard always notifies subscribers, and this effect subscribes to
            // `state`: writing an expanded set the state already holds re-ran the effect forever.
            if *state.peek().expanded() != expanded {
                let _ = reduce_tree(&mut state.write(), TreeMessage::ReplaceExpanded {
                    expanded,
                    catalog_generation,
                });
            }
        }
    }));

    let projection = project_tree(&state.read());
    let class = format!("met-tree {}", props.class);
    let diagnostic = tree_catalog(state.read().catalog().generation(), &props.items)
        .err()
        .and_then(|issues| issues.first().map(|issue| format!("{:?}", issue.code)))
        .unwrap_or_default();

    rsx! {
        ul {
            class: "{class}",
            role: "tree",
            "aria-activedescendant": projection.root.active_descendant,
            "data-tree-diagnostic": "{diagnostic}",
            for row in projection.rows {
                {
                    let row_id = row.id.clone();
                    let row_id_text = row.id.as_str().to_string();
                    let row_icon = props.items.iter().find(|item| item.id == row_id_text).and_then(|item| item.icon.clone());
                    let row_label = row.label.clone();
                    let has_children = row.has_children;
                    let is_expanded = row.is_expanded;
                    let on_select_key = props.on_select;
                    let on_select_pointer = props.on_select;
                    let on_toggle_key = props.on_toggle;
                    let on_toggle_pointer = props.on_toggle;
                    let show_guides = props.show_guides;
                    let ancestors_last = row.ancestors_last.clone();
                    let is_last = row.is_last_sibling;
                    let depth = row.depth;
                    rsx! {
                        li {
                            id: "{row.semantic_id}",
                            class: if row.is_active { "met-tree-row met-tree-row-active" } else { "met-tree-row" },
                            role: "treeitem",
                            "aria-level": row.level,
                            "aria-posinset": row.position,
                            "aria-setsize": row.set_size,
                            "aria-selected": row.is_active,
                            "aria-disabled": row.is_disabled,
                            "aria-expanded": if has_children { Some(is_expanded) } else { None },
                            "data-tree-node-id": "{row_id_text}",
                            style: "padding-left: {depth as f32 * 1.25}rem;",
                            tabindex: if row.is_active { "0" } else { "-1" },
                            onfocus: {
                                let id = row_id.clone();
                                move |_| {
                                    let generation = state.read().catalog().generation();
                                    let _ = reduce_tree(&mut state.write(), TreeMessage::FocusNode { id: id.clone(), catalog_generation: generation });
                                }
                            },
                            onkeydown: {
                                let id = row_id.clone();
                                move |evt: KeyboardEvent| {
                                    let generation = state.read().catalog().generation();
                                    let _ = reduce_tree(&mut state.write(), TreeMessage::FocusNode { id: id.clone(), catalog_generation: generation });
                                    let message = match evt.key() {
                                        Key::ArrowDown => Some(TreeMessage::Next),
                                        Key::ArrowUp => Some(TreeMessage::Previous),
                                        Key::Home => Some(TreeMessage::First),
                                        Key::End => Some(TreeMessage::Last),
                                        Key::ArrowRight if has_children && is_expanded => Some(TreeMessage::FirstChild),
                                        Key::ArrowRight if has_children => Some(TreeMessage::Expand),
                                        Key::ArrowLeft if has_children && is_expanded => Some(TreeMessage::Collapse),
                                        Key::ArrowLeft => Some(TreeMessage::Parent),
                                        Key::Enter => Some(TreeMessage::Activate),
                                        Key::Escape => Some(TreeMessage::Cancel),
                                        Key::Character(ref value) if value == " " => Some(TreeMessage::Toggle),
                                        _ => None,
                                    };
                                    if let Some(message) = message {
                                        let transition = reduce_tree(&mut state.write(), message);
                                        emit_tree_outputs(&state.read(), transition, on_select_key, on_toggle_key);
                                        evt.prevent_default();
                                    }
                                }
                            },
                            if show_guides {
                                span { class: "met-tree-guides",
                                    for anc_is_last in ancestors_last {
                                        if anc_is_last { span { class: "met-tree-guide met-tree-guide-blank", "  " } }
                                        else { span { class: "met-tree-guide met-tree-guide-pipe", "│ " } }
                                    }
                                    if depth > 0 {
                                        if is_last { span { class: "met-tree-guide met-tree-guide-corner", "└ " } }
                                        else { span { class: "met-tree-guide met-tree-guide-tee", "├ " } }
                                    }
                                }
                            }
                            if has_children {
                                span {
                                    class: "met-tree-toggle",
                                    onclick: {
                                        let id = row_id.clone();
                                        move |evt: MouseEvent| {
                                            evt.stop_propagation();
                                            let generation = state.read().catalog().generation();
                                            let _ = reduce_tree(&mut state.write(), TreeMessage::FocusNode { id: id.clone(), catalog_generation: generation });
                                            let transition = reduce_tree(&mut state.write(), TreeMessage::Toggle);
                                            emit_tree_outputs(&state.read(), transition, None, on_toggle_pointer);
                                        }
                                    },
                                    if is_expanded { "▾" } else { "▸" }
                                }
                            } else { span { class: "met-tree-toggle met-tree-toggle-leaf", " " } }
                            if let Some(icon) = row_icon { span { class: "met-tree-icon", "{icon}" } }
                            span {
                                class: "met-tree-label",
                                onclick: {
                                    let id = row_id.clone();
                                    move |_| {
                                        let generation = state.read().catalog().generation();
                                        let _ = reduce_tree(&mut state.write(), TreeMessage::FocusNode { id: id.clone(), catalog_generation: generation });
                                        let transition = reduce_tree(&mut state.write(), TreeMessage::Activate);
                                        emit_tree_outputs(&state.read(), transition, on_select_pointer, None);
                                    }
                                },
                                "{row_label}"
                            }
                        }
                    }
                }
            }
        }
    }
}

fn tree_state(items: &[TreeItem], expanded: &BTreeSet<String>) -> TreeInteractionState {
    let catalog = tree_catalog(1, items).unwrap_or_else(|_| TreeCatalog::new(1, vec![]).unwrap());
    let expanded = expanded.iter().map(TreeNodeId::from).filter(|id| catalog.has_children(id)).collect();
    TreeInteractionState::new(catalog, expanded, TreePolicy::default()).expect("filtered tree state is valid")
}

fn tree_catalog(
    generation: u64,
    items: &[TreeItem],
) -> Result<TreeCatalog, Vec<ratcore::headless_components::TreeDiagnostic>> {
    TreeCatalog::new(
        generation,
        items
            .iter()
            .map(|item| TreeNode {
                id: item.id.as_str().into(),
                parent: item.parent_id.as_ref().map(TreeNodeId::from),
                label: item.label.clone(),
                is_disabled: false,
            })
            .collect(),
    )
}

fn item_fact(item: &TreeItem) -> (&str, Option<&str>, &str) {
    (item.id.as_str(), item.parent_id.as_deref(), item.label.as_str())
}
fn node_fact(node: &TreeNode) -> (&str, Option<&str>, &str) {
    (node.id.as_str(), node.parent.as_ref().map(TreeNodeId::as_str), node.label.as_str())
}

fn emit_tree_outputs(
    state: &TreeInteractionState,
    transition: TreeTransition,
    on_select: Option<EventHandler<String>>,
    on_toggle: Option<EventHandler<BTreeSet<String>>>,
) {
    for intent in transition.intents {
        if let TreeIntent::SelectionProposed(id) = intent
            && let Some(handler) = on_select
        {
            handler.call(id.into_inner());
        }
    }
    if transition.events.contains(&TreeEvent::ExpansionChanged)
        && let Some(handler) = on_toggle
    {
        handler.call(state.expanded().iter().map(|id| id.as_str().to_string()).collect());
    }
}

#[cfg(test)]
mod adapter_tests {
    use super::*;

    fn items() -> Vec<TreeItem> {
        vec![
            TreeItem::new("root", "Root"),
            TreeItem::new("child", "Child").parent("root"),
        ]
    }

    #[test]
    fn browser_messages_use_shared_navigation_and_selection() {
        let mut state = tree_state(&items(), &BTreeSet::new());
        let _ = reduce_tree(&mut state, TreeMessage::FirstChild);
        assert_eq!(state.active(), Some(&TreeNodeId::new("child")));
        let transition = reduce_tree(&mut state, TreeMessage::Activate);
        assert_eq!(transition.intents, vec![TreeIntent::SelectionProposed("child".into())]);
    }

    #[test]
    fn malformed_items_return_shared_catalog_diagnostics() {
        let invalid = vec![TreeItem::new("child", "Child").parent("missing")];
        let issues = tree_catalog(1, &invalid).unwrap_err();
        assert_eq!(issues[0].code, ratcore::headless_components::TreeDiagnosticCode::MissingParent);
    }

    thread_local! {
        static ITEMS: std::cell::RefCell<Option<Signal<Vec<TreeItem>>>> = const { std::cell::RefCell::new(None) };
    }

    fn items_harness() -> Element {
        let items = use_signal(|| vec![TreeItem::new("a", "Alpha")]);
        ITEMS.with(|slot| *slot.borrow_mut() = Some(items));
        rsx! { Tree { items: items() } }
    }

    #[test]
    fn changed_items_are_rendered_without_further_user_input() {
        let mut dom = VirtualDom::new(items_harness);
        dom.rebuild_in_place();
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        for _ in 0..3 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
            let _ = dom.render_immediate_to_vec();
        }
        let mut signal = ITEMS.with(|slot| slot.borrow().expect("harness rendered"));

        dom.in_scope(ScopeId::APP, || {
            signal.set(vec![TreeItem::new("a", "Alpha"), TreeItem::new("b", "Beta")]);
        });
        let mut edits = String::new();
        for _ in 0..3 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
            edits.push_str(&format!("{:?}", dom.render_immediate_to_vec().edits));
        }

        assert!(edits.contains("Beta"), "the new item never reached the tree: {edits}");
    }

    fn controlled_harness() -> Element {
        rsx! { Tree { items: items(), expanded: Some(BTreeSet::from(["root".to_string()])) } }
    }

    #[test]
    fn a_controlled_expanded_set_settles_instead_of_rewriting_state_forever() {
        let mut dom = VirtualDom::new(controlled_harness);
        dom.rebuild_in_place();
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        for _ in 0..10 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
            let _ = dom.render_immediate_to_vec();
        }

        // Re-asserting an expanded set that already holds used to write the state signal anyway,
        // which re-ran the effect that subscribes to it, forever.
        let idle = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
        assert!(idle.is_pending(), "the tree still has work queued after settling");
    }
}
