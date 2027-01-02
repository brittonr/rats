//! Tree Dioxus component.
//!
//! The component is controlled: `items` and `expanded` are props and every
//! expansion change leaves through `on_toggle`. The tree owns one thing, which
//! row has DOM focus, and derives catalog, expansion, and projection from the
//! props on each render. No effect reconciles props with internal state.

use std::collections::BTreeSet;
use std::rc::Rc;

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
    /// Externally controlled expanded set. The tree renders exactly this and
    /// owns no expansion of its own.
    pub expanded: BTreeSet<String>,
    /// Called when a node is selected (clicked or Enter pressed).
    #[props(default)]
    pub on_select: Option<EventHandler<String>>,
    /// Called with the complete expanded set a toggle produced. The parent owns
    /// applying it.
    #[props(default)]
    pub on_toggle: Option<EventHandler<BTreeSet<String>>>,
    /// The caller's selected node. Selection is independent of the focused row.
    #[props(default)]
    pub selected: Option<String>,
    /// Show guide lines (│ ├ └) connecting nodes. Default true.
    #[props(default = true)]
    pub show_guides: bool,
    /// Extra CSS class on the root element.
    #[props(default)]
    pub class: String,
}

#[component]
pub fn Tree(props: TreeProps) -> Element {
    // The only local state: which row the browser focuses. Everything else is
    // derived from props during this render.
    let active = use_signal(|| None::<String>);
    let items = Rc::new(props.items.clone());
    let expanded = Rc::new(props.expanded.clone());

    let rows = tree_state(&items, &expanded, active.read().as_deref())
        .map(|state| project_tree(&state).rows)
        .unwrap_or_default();
    let class = format!("met-tree {}", props.class);
    let diagnostic = tree_catalog(1, &props.items)
        .err()
        .and_then(|issues| issues.first().map(|issue| format!("{:?}", issue.code)))
        .unwrap_or_default();

    rsx! {
        ul {
            class: "{class}",
            role: "tree",
            "data-tree-diagnostic": "{diagnostic}",
            for row in rows {
                {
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
                            "aria-selected": props.selected.as_deref() == Some(row_id_text.as_str()),
                            "aria-disabled": row.is_disabled,
                            "aria-expanded": if has_children { Some(is_expanded) } else { None },
                            "data-tree-node-id": "{row_id_text}",
                            style: "padding-left: {depth as f32 * 1.25}rem;",
                            tabindex: if row.is_active { "0" } else { "-1" },
                            onfocus: {
                                let id = row_id_text.clone();
                                move |_| {
                                    let mut active = active;
                                    active.set(Some(id.clone()));
                                }
                            },
                            onkeydown: {
                                let id = row_id_text.clone();
                                let items = items.clone();
                                let expanded = expanded.clone();
                                move |evt: KeyboardEvent| {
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
                                    let Some(message) = message else {
                                        let mut active = active;
                                        active.set(Some(id.clone()));
                                        return;
                                    };
                                    let Some((state, transition)) = reduced_state(
                                        &items,
                                        &expanded,
                                        active.peek().as_deref(),
                                        Some(&id),
                                        message,
                                    ) else {
                                        return;
                                    };
                                    emit_tree_outputs(&state, transition, on_select_key, on_toggle_key);
                                    let mut active = active;
                                    active.set(state.active().map(|id| id.as_str().to_string()));
                                    evt.prevent_default();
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
                                        let id = row_id_text.clone();
                                        let items = items.clone();
                                        let expanded = expanded.clone();
                                        move |evt: MouseEvent| {
                                            evt.stop_propagation();
                                            let Some((state, transition)) = reduced_state(
                                                &items,
                                                &expanded,
                                                active.peek().as_deref(),
                                                Some(&id),
                                                TreeMessage::Toggle,
                                            ) else {
                                                return;
                                            };
                                            emit_tree_outputs(&state, transition, None, on_toggle_pointer);
                                            let mut active = active;
                                            active.set(state.active().map(|id| id.as_str().to_string()));
                                        }
                                    },
                                    if is_expanded { "▾" } else { "▸" }
                                }
                            } else { span { class: "met-tree-toggle met-tree-toggle-leaf", " " } }
                            if let Some(icon) = row_icon { span { class: "met-tree-icon", "{icon}" } }
                            span {
                                class: "met-tree-label",
                                onclick: {
                                    let id = row_id_text.clone();
                                    let items = items.clone();
                                    let expanded = expanded.clone();
                                    move |_| {
                                        let Some((state, transition)) = reduced_state(
                                            &items,
                                            &expanded,
                                            active.peek().as_deref(),
                                            Some(&id),
                                            TreeMessage::Activate,
                                        ) else {
                                            return;
                                        };
                                        emit_tree_outputs(&state, transition, on_select_pointer, None);
                                        let mut active = active;
                                        active.set(state.active().map(|id| id.as_str().to_string()));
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

/// State derived from the controlled props plus the local focus row.
fn tree_state(items: &[TreeItem], expanded: &BTreeSet<String>, active: Option<&str>) -> Option<TreeInteractionState> {
    let catalog = tree_catalog(1, items)
        .or_else(|_| TreeCatalog::new(1, vec![]))
        .ok()?;
    let expanded = expanded.iter().map(TreeNodeId::from).filter(|id| catalog.has_children(id)).collect();
    let mut state = TreeInteractionState::new(catalog, expanded, TreePolicy::default()).ok()?;
    if let Some(active) = active {
        let generation = state.generation();
        let _ = reduce_tree(
            &mut state,
            TreeMessage::FocusNode {
                id: TreeNodeId::from(active),
                catalog_generation: generation,
            },
        );
    }
    Some(state)
}

/// Applies one message against props-derived state, focusing `focus` first.
fn reduced_state(
    items: &[TreeItem],
    expanded: &BTreeSet<String>,
    active: Option<&str>,
    focus: Option<&str>,
    message: TreeMessage,
) -> Option<(TreeInteractionState, TreeTransition)> {
    let mut state = tree_state(items, expanded, active)?;
    if let Some(focus) = focus {
        let generation = state.generation();
        let _ = reduce_tree(
            &mut state,
            TreeMessage::FocusNode {
                id: TreeNodeId::from(focus),
                catalog_generation: generation,
            },
        );
    }
    let transition = reduce_tree(&mut state, message);
    Some((state, transition))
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

    fn expanded_ids(state: &TreeInteractionState) -> BTreeSet<String> {
        state.expanded().iter().map(|id| id.as_str().to_string()).collect()
    }

    #[test]
    fn browser_messages_use_shared_navigation_and_selection() {
        let mut state = tree_state(&items(), &BTreeSet::new(), None).expect("valid tree state");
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
        let fallback = tree_state(&invalid, &BTreeSet::new(), None).expect("empty fallback state");
        assert!(fallback.catalog().nodes().is_empty());
    }

    #[test]
    fn a_toggle_reports_the_expanded_set_the_parent_must_apply() {
        let items = items();

        let (state, transition) =
            reduced_state(&items, &BTreeSet::new(), None, Some("root"), TreeMessage::Toggle).expect("toggle");
        assert!(transition.events.contains(&TreeEvent::ExpansionChanged));
        assert_eq!(expanded_ids(&state), BTreeSet::from(["root".to_string()]));

        // The parent applies that set: the next derivation collapses it again.
        let applied = expanded_ids(&state);
        let (collapsed, transition) =
            reduced_state(&items, &applied, None, Some("root"), TreeMessage::Toggle).expect("collapse");
        assert!(transition.events.contains(&TreeEvent::ExpansionChanged));
        assert!(expanded_ids(&collapsed).is_empty());
    }

    #[test]
    fn a_toggle_calls_the_parent_handler_with_the_new_set() {
        let received = Rc::new(std::cell::RefCell::new(None));
        let mut dom = VirtualDom::new(|| rsx! { div {} });
        dom.rebuild_in_place();
        let slot = Rc::clone(&received);
        let on_toggle = dom.in_scope(ScopeId::APP, || {
            EventHandler::new(move |next: BTreeSet<String>| {
                *slot.borrow_mut() = Some(next);
            })
        });

        let (state, transition) =
            reduced_state(&items(), &BTreeSet::new(), None, Some("root"), TreeMessage::Toggle).expect("toggle");
        emit_tree_outputs(&state, transition, None, Some(on_toggle));

        assert_eq!(
            received.borrow().clone(),
            Some(BTreeSet::from(["root".to_string()])),
            "the parent never received the toggled set"
        );
    }

    #[test]
    fn props_alone_decide_which_rows_are_visible() {
        let items = items();
        let collapsed = tree_state(&items, &BTreeSet::new(), None).expect("collapsed");
        let expanded = tree_state(&items, &BTreeSet::from(["root".to_string()]), None).expect("expanded");

        assert_eq!(collapsed.catalog().nodes().len(), 2);
        assert_eq!(expanded.catalog().nodes().len(), 2);
        assert_ne!(collapsed.expanded(), expanded.expanded());
    }

    fn selection_harness() -> Element {
        rsx! {
            Tree {
                items: items(),
                expanded: BTreeSet::from(["root".to_string()]),
                selected: Some("child".to_string()),
            }
        }
    }

    #[test]
    fn the_tree_uses_one_focus_model_and_caller_selection() {
        let mut dom = VirtualDom::new(selection_harness);
        let edits = format!("{:?}", dom.rebuild_to_vec().edits);

        assert!(
            !edits.contains("aria-activedescendant"),
            "roving tabindex and aria-activedescendant were combined: {edits}"
        );
        assert!(edits.contains("aria-selected"), "caller selection never reached the tree: {edits}");
        assert!(edits.contains("true"), "selected row was not marked: {edits}");
    }

    thread_local! {
        static ITEMS: std::cell::RefCell<Option<Signal<Vec<TreeItem>>>> = const { std::cell::RefCell::new(None) };
        static EXPANDED: std::cell::RefCell<Option<Signal<BTreeSet<String>>>> = const { std::cell::RefCell::new(None) };
    }

    fn items_harness() -> Element {
        let items = use_signal(|| vec![TreeItem::new("a", "Alpha")]);
        ITEMS.with(|slot| *slot.borrow_mut() = Some(items));
        rsx! { Tree { items: items(), expanded: BTreeSet::new() } }
    }

    fn settle(dom: &mut VirtualDom) -> String {
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        let mut edits = String::new();
        for _ in 0..3 {
            let _ = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
            edits.push_str(&format!("{:?}", dom.render_immediate_to_vec().edits));
        }
        edits
    }

    #[test]
    fn changed_items_are_rendered_without_further_user_input() {
        let mut dom = VirtualDom::new(items_harness);
        dom.rebuild_in_place();
        settle(&mut dom);
        let mut signal = ITEMS.with(|slot| slot.borrow().expect("harness rendered"));

        dom.in_scope(ScopeId::APP, || {
            signal.set(vec![TreeItem::new("a", "Alpha"), TreeItem::new("b", "Beta")]);
        });
        let edits = settle(&mut dom);

        assert!(edits.contains("Beta"), "the new item never reached the tree: {edits}");
    }

    fn controlled_harness() -> Element {
        let expanded = use_signal(BTreeSet::<String>::new);
        EXPANDED.with(|slot| *slot.borrow_mut() = Some(expanded));
        rsx! { Tree { items: items(), expanded: expanded() } }
    }

    #[test]
    fn a_parent_expanded_change_reaches_the_tree_without_running_effects() {
        let mut dom = VirtualDom::new(controlled_harness);
        dom.rebuild_in_place();
        let initial = settle(&mut dom);
        assert!(!initial.contains("node.child"), "the tree started expanded: {initial}");
        let mut signal = EXPANDED.with(|slot| slot.borrow().expect("harness rendered"));

        dom.in_scope(ScopeId::APP, || {
            signal.set(BTreeSet::from(["root".to_string()]));
        });
        // No effect polling: a controlled tree must render the new props now.
        let edits = format!("{:?}", dom.render_immediate_to_vec().edits);

        assert!(edits.contains("node.child"), "the parent's expanded set did not reach the tree: {edits}");
    }

    #[test]
    fn a_controlled_tree_settles_instead_of_rewriting_state_forever() {
        let mut dom = VirtualDom::new(controlled_harness);
        dom.rebuild_in_place();
        settle(&mut dom);

        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        let idle = std::pin::pin!(dom.wait_for_work()).as_mut().poll(&mut cx);
        assert!(idle.is_pending(), "the tree still has work queued after settling");
    }
}
