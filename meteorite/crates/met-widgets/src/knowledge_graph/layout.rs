use std::collections::BTreeMap;
use std::collections::BTreeSet;

use ratcore::knowledge_kit::DocumentId;
use ratcore::knowledge_kit::KnowledgeGraphModel;

pub(super) const NODE_WIDTH: u32 = 152;
pub(super) const NODE_HEIGHT: u32 = 52;
const HORIZONTAL_GAP: u32 = 72;
const VERTICAL_GAP: u32 = 36;
const CANVAS_PADDING: u32 = 24;
pub(super) const MAX_RENDERED_NODES: usize = 256;
pub(super) const MAX_RENDERED_EDGES: usize = 1_024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct LayoutNode {
    pub(super) document_id: DocumentId,
    pub(super) label: String,
    pub(super) x: u32,
    pub(super) y: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct LayoutEdge {
    pub(super) source_label: String,
    pub(super) target_label: String,
    pub(super) path: String,
    pub(super) target_x: u32,
    pub(super) target_y: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(super) struct GraphLayout {
    pub(super) nodes: Vec<LayoutNode>,
    pub(super) edges: Vec<LayoutEdge>,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) omitted_nodes: usize,
    pub(super) omitted_edges: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NodePosition {
    x: u32,
    y: u32,
}

pub(super) fn layout_graph(model: &KnowledgeGraphModel) -> GraphLayout {
    let visible_nodes = model.nodes().iter().take(MAX_RENDERED_NODES).collect::<Vec<_>>();
    if visible_nodes.is_empty() {
        return GraphLayout::default();
    }

    let visible_ids = visible_nodes.iter().map(|node| node.id.clone()).collect::<BTreeSet<_>>();
    let ranks = graph_ranks(model, &visible_ids);
    let mut rank_rows = BTreeMap::<usize, usize>::new();
    let mut positions = BTreeMap::<DocumentId, NodePosition>::new();
    let mut nodes = Vec::with_capacity(visible_nodes.len());
    let mut max_rank = 0_usize;
    let mut max_row_count = 0_usize;

    for node in visible_nodes {
        let rank = ranks.get(&node.id).copied().unwrap_or_default();
        let row = rank_rows.entry(rank).or_default();
        let x =
            CANVAS_PADDING.saturating_add(usize_to_u32(rank).saturating_mul(NODE_WIDTH.saturating_add(HORIZONTAL_GAP)));
        let y =
            CANVAS_PADDING.saturating_add(usize_to_u32(*row).saturating_mul(NODE_HEIGHT.saturating_add(VERTICAL_GAP)));
        positions.insert(node.id.clone(), NodePosition { x, y });
        nodes.push(LayoutNode {
            document_id: node.id.clone(),
            label: node.label.clone(),
            x,
            y,
        });
        *row += 1;
        max_rank = max_rank.max(rank);
        max_row_count = max_row_count.max(*row);
    }

    let candidate_edges = model
        .edges()
        .iter()
        .filter(|edge| visible_ids.contains(&edge.source_id) && visible_ids.contains(&edge.target_id))
        .collect::<Vec<_>>();
    let edges = candidate_edges
        .iter()
        .take(MAX_RENDERED_EDGES)
        .filter_map(|edge| {
            let source = positions.get(&edge.source_id)?;
            let target = positions.get(&edge.target_id)?;
            let source_label = model.node(&edge.source_id)?.label.clone();
            let target_label = model.node(&edge.target_id)?.label.clone();
            Some(layout_edge(source, target, source_label, target_label))
        })
        .collect::<Vec<_>>();

    let width = CANVAS_PADDING
        .saturating_mul(2)
        .saturating_add(usize_to_u32(max_rank + 1).saturating_mul(NODE_WIDTH))
        .saturating_add(usize_to_u32(max_rank).saturating_mul(HORIZONTAL_GAP));
    let height = CANVAS_PADDING
        .saturating_mul(2)
        .saturating_add(usize_to_u32(max_row_count).saturating_mul(NODE_HEIGHT))
        .saturating_add(usize_to_u32(max_row_count.saturating_sub(1)).saturating_mul(VERTICAL_GAP));

    GraphLayout {
        nodes,
        edges,
        width,
        height,
        omitted_nodes: model.nodes().len().saturating_sub(MAX_RENDERED_NODES),
        omitted_edges: candidate_edges.len().saturating_sub(MAX_RENDERED_EDGES),
    }
}

fn graph_ranks(model: &KnowledgeGraphModel, visible_ids: &BTreeSet<DocumentId>) -> BTreeMap<DocumentId, usize> {
    let mut ranks = visible_ids.iter().cloned().map(|id| (id, 0_usize)).collect::<BTreeMap<_, _>>();
    let mut indegrees = visible_ids.iter().cloned().map(|id| (id, 0_usize)).collect::<BTreeMap<_, _>>();
    for edge in model.edges() {
        if edge.source_id != edge.target_id
            && visible_ids.contains(&edge.source_id)
            && visible_ids.contains(&edge.target_id)
            && let Some(indegree) = indegrees.get_mut(&edge.target_id)
        {
            *indegree += 1;
        }
    }

    let mut ready = indegrees
        .iter()
        .filter(|(_, indegree)| **indegree == 0)
        .map(|(id, _)| id.clone())
        .collect::<BTreeSet<_>>();
    while let Some(source_id) = ready.pop_first() {
        let source_rank = ranks.get(&source_id).copied().unwrap_or_default();
        for target_id in model.outgoing(&source_id) {
            if source_id == *target_id || !visible_ids.contains(target_id) {
                continue;
            }
            if let Some(target_rank) = ranks.get_mut(target_id) {
                *target_rank = (*target_rank).max(source_rank.saturating_add(1));
            }
            if let Some(indegree) = indegrees.get_mut(target_id) {
                *indegree = indegree.saturating_sub(1);
                if *indegree == 0 {
                    ready.insert(target_id.clone());
                }
            }
        }
    }
    ranks
}

fn layout_edge(source: &NodePosition, target: &NodePosition, source_label: String, target_label: String) -> LayoutEdge {
    if source == target {
        return layout_self_edge(source, source_label, target_label);
    }

    let source_x = source.x.saturating_add(NODE_WIDTH);
    let source_y = source.y.saturating_add(NODE_HEIGHT / 2);
    let target_x = target.x;
    let target_y = target.y.saturating_add(NODE_HEIGHT / 2);
    let midpoint_x = source_x.saturating_add(target_x).saturating_div(2);
    LayoutEdge {
        source_label,
        target_label,
        path: format!(
            "M {source_x} {source_y} C {midpoint_x} {source_y}, {midpoint_x} {target_y}, {target_x} {target_y}"
        ),
        target_x,
        target_y,
    }
}

fn layout_self_edge(source: &NodePosition, source_label: String, target_label: String) -> LayoutEdge {
    let start_x = source.x.saturating_add(NODE_WIDTH);
    let start_y = source.y.saturating_add(NODE_HEIGHT / 2);
    let loop_x = start_x.saturating_add(HORIZONTAL_GAP / 2);
    let loop_y = source.y.saturating_sub(VERTICAL_GAP / 2);
    LayoutEdge {
        source_label,
        target_label,
        path: format!(
            "M {start_x} {start_y} C {loop_x} {start_y}, {loop_x} {loop_y}, {start_x} {loop_y} C {} {loop_y}, {} {start_y}, {start_x} {start_y}",
            source.x, source.x,
        ),
        target_x: start_x,
        target_y: start_y,
    }
}

pub(super) fn omission_status(layout: &GraphLayout) -> Option<String> {
    match (layout.omitted_nodes, layout.omitted_edges) {
        (0, 0) => None,
        (nodes, 0) => Some(format!("{nodes} additional graph nodes were not rendered")),
        (0, edges) => Some(format!("{edges} additional graph edges were not rendered")),
        (nodes, edges) => {
            Some(format!("{nodes} additional graph nodes and {edges} additional graph edges were not rendered"))
        }
    }
}

fn usize_to_u32(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}
