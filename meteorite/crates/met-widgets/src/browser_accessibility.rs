//! Mounted browser fixture sourced from accepted Ratcore semantics.

use dioxus::prelude::*;

use crate::DomSemanticNode;
use crate::project_dom_semantics;

/// Mounts maintained semantic fixtures through the production DOM projection.
#[component]
pub fn BrowserAccessibilityFixture() -> Element {
    let menu = ratcore::focus::menu_dialog_semantic_fixture();
    let tree = ratcore::focus::tree_semantic_fixture();
    let mut hidden = menu.clone();
    if let Some(node) = hidden.nodes.iter_mut().find(|node| node.id.as_str() == "semantic.command-delete") {
        node.state.flags.insert(ratcore::focus::SemanticStateKind::Hidden);
    }
    let menu_hash = ratcore::focus::semantic_snapshot_hash(&menu);
    let tree_hash = ratcore::focus::semantic_snapshot_hash(&tree);
    let mut rejected = menu.clone();
    if let Some(first) = rejected.nodes.first().cloned() {
        rejected.nodes.push(first);
    }
    let rejected_projection = project_dom_semantics(&rejected);
    let rejected_count = rejected_projection.nodes.len();
    let rejected_issues = rejected_projection.issues.len();
    let rejected_codes = rejected_projection
        .issues
        .iter()
        .map(|issue| format!("{:?}", issue.code))
        .collect::<Vec<_>>()
        .join(",");

    rsx! {
        main {
            id: "browser-accessibility-runtime-fixture",
            "data-accessibility-ready": "true",
            "data-menu-generation": "{menu.generation.value()}",
            "data-menu-hash": "{menu_hash}",
            "data-tree-generation": "{tree.generation.value()}",
            "data-tree-hash": "{tree_hash}",
            "data-rejected-node-count": "{rejected_count}",
            "data-rejected-issue-count": "{rejected_issues}",
            "data-rejected-issue-codes": rejected_codes,
            "data-authorized-effects": "0",
            {mount_snapshot("accessibility.menu-dialog", &menu)}
            {mount_snapshot("accessibility.tree", &tree)}
            {mount_snapshot("accessibility.menu-dialog.hidden", &hidden)}
        }
    }
}

fn mount_snapshot(fixture_id: &str, snapshot: &ratcore::focus::SemanticSnapshot) -> Element {
    let projection = project_dom_semantics(snapshot);
    if !projection.issues.is_empty() {
        return rsx! {};
    }
    let roots = snapshot
        .nodes
        .iter()
        .filter(|node| node.parent.is_none())
        .map(|node| mount_node(fixture_id, snapshot, &projection.nodes, &node.id))
        .collect::<Vec<_>>();
    rsx! {
        section {
            "data-fixture-id": fixture_id,
            "data-semantic-generation": "{snapshot.generation.value()}",
            "data-semantic-hash": "{ratcore::focus::semantic_snapshot_hash(snapshot)}",
            {roots.into_iter()}
        }
    }
}

fn mount_node(
    fixture_id: &str,
    snapshot: &ratcore::focus::SemanticSnapshot,
    projected: &[DomSemanticNode],
    node_id: &ratcore::focus::SemanticNodeId,
) -> Element {
    let Some(node) = projected.iter().find(|node| &node.id == node_id) else {
        return rsx! {};
    };
    let children = snapshot
        .nodes
        .iter()
        .filter(|candidate| candidate.parent.as_ref() == Some(node_id))
        .map(|child| mount_node(fixture_id, snapshot, projected, &child.id))
        .collect::<Vec<_>>();
    let semantic_id = node.id.to_string();
    let semantic_key = format!("{fixture_id}:{semantic_id}");
    let element_id = fixture_dom_id(fixture_id, &semantic_id);
    let role = node.role.clone();
    let tab_index = snapshot.focus_links.iter().any(|link| link.semantic == node.id).then_some("0");
    let label = attribute(node, "aria-label");
    let description = attribute(node, "aria-description");
    let disabled = attribute(node, "aria-disabled");
    let hidden = attribute(node, "aria-hidden");
    let selected = attribute(node, "aria-selected");
    let expanded = attribute(node, "aria-expanded");
    let checked = attribute(node, "aria-checked");
    let required = attribute(node, "aria-required");
    let invalid = attribute(node, "aria-invalid");
    let current = attribute(node, "aria-current");
    let level = attribute(node, "aria-level");
    let position = attribute(node, "aria-posinset");
    let set_size = attribute(node, "aria-setsize");
    let value_minimum = attribute(node, "aria-valuemin");
    let value_maximum = attribute(node, "aria-valuemax");
    let value_current = attribute(node, "aria-valuenow");
    let value_text = attribute(node, "aria-valuetext");
    let owns = relation_attribute(fixture_id, node, "aria-owns");
    let controls = relation_attribute(fixture_id, node, "aria-controls");
    let labelled_by = relation_attribute(fixture_id, node, "aria-labelledby");
    let described_by = relation_attribute(fixture_id, node, "aria-describedby");
    let live = attribute(node, "aria-live");
    let live_text = node.live_region.clone();

    rsx! {
        div {
            id: element_id,
            role,
            tabindex: tab_index,
            "data-semantic-key": semantic_key,
            aria_label: label,
            "aria-description": description,
            aria_disabled: disabled,
            aria_hidden: hidden,
            aria_selected: selected,
            aria_expanded: expanded,
            aria_checked: checked,
            aria_required: required,
            aria_invalid: invalid,
            aria_current: current,
            aria_level: level,
            aria_posinset: position,
            aria_setsize: set_size,
            aria_valuemin: value_minimum,
            aria_valuemax: value_maximum,
            aria_valuenow: value_current,
            aria_valuetext: value_text,
            aria_owns: owns,
            aria_controls: controls,
            aria_labelledby: labelled_by,
            aria_describedby: described_by,
            aria_live: live,
            if let Some(message) = live_text {
                span { "{message}" }
            }
            {children.into_iter()}
        }
    }
}

fn attribute(node: &DomSemanticNode, name: &str) -> Option<String> {
    node.attributes.get(name).cloned()
}

fn relation_attribute(fixture_id: &str, node: &DomSemanticNode, name: &str) -> Option<String> {
    node.attributes.get(name).map(|targets| {
        targets
            .split_whitespace()
            .map(|target| fixture_dom_id(fixture_id, target))
            .collect::<Vec<_>>()
            .join(" ")
    })
}

fn fixture_dom_id(fixture_id: &str, semantic_id: &str) -> String {
    format!("{fixture_id}--{semantic_id}")
}
