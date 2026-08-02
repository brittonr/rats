use met_widgets::project_dom_semantics;
use ratcore::focus::menu_dialog_semantic_fixture;
use ratcore::focus::semantic_snapshot_hash;
use ratcore::focus::tree_semantic_fixture;
use serde_json::json;

fn main() -> Result<(), serde_json::Error> {
    let mut hidden = menu_dialog_semantic_fixture();
    if let Some(node) = hidden.nodes.iter_mut().find(|node| node.id.as_str() == "semantic.command-delete") {
        node.state.flags.insert(ratcore::focus::SemanticStateKind::Hidden);
    }
    let fixtures = [
        ("accessibility.menu-dialog", menu_dialog_semantic_fixture()),
        ("accessibility.tree", tree_semantic_fixture()),
        ("accessibility.menu-dialog.hidden", hidden),
    ];
    let rows = fixtures
        .iter()
        .map(|(fixture_id, snapshot)| {
            let projection = project_dom_semantics(snapshot);
            assert!(projection.issues.is_empty(), "maintained semantic fixture must project");
            let focus_ids = snapshot
                .focus_links
                .iter()
                .map(|link| link.semantic.as_str())
                .collect::<std::collections::BTreeSet<_>>();
            let nodes = projection
                .nodes
                .iter()
                .map(|node| {
                    let source = snapshot
                        .nodes
                        .iter()
                        .find(|candidate| candidate.id == node.id)
                        .expect("projection preserves source identity");
                    json!({
                        "id": node.id.as_str(),
                        "role": node.role,
                        "name": node.attributes.get("aria-label"),
                        "description": node.attributes.get("aria-description"),
                        "attributes": node.attributes,
                        "live_region": node.live_region,
                        "parent": source.parent.as_ref().map(ratcore::focus::SemanticNodeId::as_str),
                        "order": source.order,
                        "focus_linked": focus_ids.contains(node.id.as_str()),
                    })
                })
                .collect::<Vec<_>>();
            json!({
                "fixture_id": fixture_id,
                "generation": snapshot.generation.value(),
                "semantic_hash": semantic_snapshot_hash(snapshot),
                "nodes": nodes,
            })
        })
        .collect::<Vec<_>>();
    let manifest = json!({
        "schema": "meteorite-browser-accessibility-manifest-v1",
        "renderer_target": "meteorite.web.dom",
        "adapter": "met-widgets.project_dom_semantics",
        "fixtures": rows,
    });
    println!("{}", serde_json::to_string_pretty(&manifest)?);
    Ok(())
}
