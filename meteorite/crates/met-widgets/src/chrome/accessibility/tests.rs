#[test]
fn menu_dialog_projection_maps_names_relations_states_actions_and_live_region() {
    let projection = super::project_dom_semantics(&ratcore::focus::menu_dialog_semantic_fixture());
    assert!(projection.issues.is_empty());

    let dialog = projection.nodes.iter().find(|node| node.id == "semantic.command-dialog").unwrap();
    assert_eq!(dialog.role, "dialog");
    assert_eq!(dialog.attributes.get("aria-labelledby").map(String::as_str), Some("semantic.dialog-title"));
    assert_eq!(dialog.attributes.get("aria-describedby").map(String::as_str), Some("semantic.dialog-description"));

    let disabled = projection.nodes.iter().find(|node| node.id == "semantic.command-delete").unwrap();
    assert_eq!(disabled.attributes.get("aria-disabled").map(String::as_str), Some("true"));
    assert_eq!(disabled.attributes.get("aria-posinset").map(String::as_str), Some("2"));
    assert!(!disabled.actions.is_empty());

    let status = projection.nodes.iter().find(|node| node.id == "semantic.command-status").unwrap();
    assert_eq!(status.attributes.get("aria-live").map(String::as_str), Some("polite"));
    assert_eq!(status.live_region.as_deref(), Some("One command is unavailable"));
}

#[test]
fn tree_projection_maps_collection_and_expansion_metadata() {
    let projection = super::project_dom_semantics(&ratcore::focus::tree_semantic_fixture());
    let source = projection
        .nodes
        .iter()
        .find(|node| node.id == ratcore::focus::SemanticNodeId::new("semantic.tree-source"))
        .unwrap();
    assert_eq!(source.role, "treeitem");
    assert_eq!(source.attributes.get("aria-expanded").map(String::as_str), Some("true"));
    assert_eq!(source.attributes.get("aria-level").map(String::as_str), Some("1"));
    assert_eq!(source.attributes.get("aria-setsize").map(String::as_str), Some("2"));
}

#[test]
fn invalid_snapshot_emits_no_partial_dom_nodes() {
    let mut snapshot = ratcore::focus::tree_semantic_fixture();
    let duplicate = snapshot.nodes[0].clone();
    snapshot.nodes.push(duplicate);
    let projection = super::project_dom_semantics(&snapshot);
    assert!(projection.nodes.is_empty());
    assert!(projection.issues.iter().any(|issue| issue.code == ratcore::focus::SemanticIssueCode::DuplicateNode));
}

#[test]
fn current_item_projects_to_a_valid_aria_current_token() {
    for (current, expected) in [
        (ratcore::focus::SemanticCurrent::Item, "true"),
        (ratcore::focus::SemanticCurrent::Page, "page"),
        (ratcore::focus::SemanticCurrent::Step, "step"),
    ] {
        let mut snapshot = ratcore::focus::tree_semantic_fixture();
        snapshot.nodes[0].state.current = Some(current);
        let projection = super::project_dom_semantics(&snapshot);
        assert!(projection.issues.is_empty(), "{:?}", projection.issues);
        assert_eq!(
            projection.nodes[0].attributes.get("aria-current").map(String::as_str),
            Some(expected),
            "{current:?}"
        );
    }
}
