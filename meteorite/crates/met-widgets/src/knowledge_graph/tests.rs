use ratcore::knowledge_kit::KnowledgeGraphEdge;
use ratcore::knowledge_kit::KnowledgeGraphNode;

use super::layout::MAX_RENDERED_EDGES;
use super::layout::MAX_RENDERED_NODES;
use super::*;

fn model() -> KnowledgeGraphModel {
    KnowledgeGraphModel::new(
        vec![
            KnowledgeGraphNode::new("doc", "Document"),
            KnowledgeGraphNode::new("other", "Other"),
        ],
        vec![KnowledgeGraphEdge::new("doc", "other")],
    )
}

#[test]
fn directed_layout_places_target_after_source() {
    let layout = layout_graph(&model());
    let document = layout.nodes.iter().find(|node| node.document_id == "doc").expect("document node");
    let other = layout.nodes.iter().find(|node| node.document_id == "other").expect("other node");

    assert!(document.x < other.x);
    assert_eq!(layout.edges.len(), 1);
    assert_eq!(layout.omitted_nodes, 0);
    assert_eq!(layout.omitted_edges, 0);
}

#[test]
fn cycle_and_self_link_layout_remains_finite() {
    let model =
        KnowledgeGraphModel::new(vec![KnowledgeGraphNode::new("a", "A"), KnowledgeGraphNode::new("b", "B")], vec![
            KnowledgeGraphEdge::new("a", "b"),
            KnowledgeGraphEdge::new("b", "a"),
            KnowledgeGraphEdge::new("a", "a"),
        ]);

    let layout = layout_graph(&model);

    assert_eq!(layout.nodes.len(), 2);
    assert_eq!(layout.edges.len(), 3);
    assert_ne!(layout.nodes[0].y, layout.nodes[1].y);
    assert!(layout.width > NODE_WIDTH);
    assert!(layout.height > NODE_HEIGHT);
}

#[test]
fn layout_reports_finite_projection_limits() {
    let nodes = (0..=MAX_RENDERED_NODES)
        .map(|index| KnowledgeGraphNode::new(format!("node-{index:03}"), format!("Node {index}")))
        .collect::<Vec<_>>();
    let mut edges = Vec::new();
    'sources: for source in 0..MAX_RENDERED_NODES {
        for target in 0..MAX_RENDERED_NODES {
            if source == target {
                continue;
            }
            edges.push(KnowledgeGraphEdge::new(format!("node-{source:03}"), format!("node-{target:03}")));
            if edges.len() > MAX_RENDERED_EDGES {
                break 'sources;
            }
        }
    }
    let layout = layout_graph(&KnowledgeGraphModel::new(nodes, edges));

    assert_eq!(layout.nodes.len(), MAX_RENDERED_NODES);
    assert_eq!(layout.edges.len(), MAX_RENDERED_EDGES);
    assert_eq!(layout.omitted_nodes, 1);
    assert_eq!(layout.omitted_edges, 1);
    assert!(omission_status(&layout).is_some());
}

#[test]
fn dom_keys_normalize_to_logical_graph_input() {
    let document_id = DocumentId::new("doc");

    assert_eq!(
        input_for_key(&Key::ArrowRight, &document_id),
        Some(KnowledgeGraphInput::Navigate(KnowledgeGraphNavigation::Outgoing,))
    );
    assert_eq!(input_for_key(&Key::Enter, &document_id), Some(KnowledgeGraphInput::Activate));
    assert_eq!(input_for_key(&Key::Escape, &document_id), None);
}

#[test]
fn enter_and_space_act_on_the_focused_node_while_arrows_move_from_the_selection() {
    let selected = DocumentId::new("doc");
    let focused = DocumentId::new("other");
    let space = Key::Character(" ".to_string());

    // Tabbing to "other" while "doc" is selected, then Space or Enter, is about "other" - as a
    // click or double-click on it is.
    for (key, expected) in [
        (&space, KnowledgeGraphInput::Select(focused.clone())),
        (&Key::Enter, KnowledgeGraphInput::Activate),
    ] {
        assert_eq!(keyboard_input(key, &focused, &selected), Some((expected, focused.clone())), "{key:?}");
    }
    // Arrow navigation keeps starting from the selected document.
    assert_eq!(
        keyboard_input(&Key::ArrowDown, &focused, &selected),
        Some((KnowledgeGraphInput::Navigate(KnowledgeGraphNavigation::Next), selected.clone()))
    );
    assert_eq!(keyboard_input(&Key::Escape, &focused, &selected), None);
}

#[test]
fn selected_and_extra_classes_are_explicit() {
    assert_eq!(node_class(false), "met-knowledge-graph-node");
    assert_eq!(node_class(true), SELECTED_NODE_CLASSES);
    assert_eq!(join_classes(&[BASE_CLASS, "consumer", ""]), "met-knowledge-graph consumer");
}
