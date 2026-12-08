//! Controlled read-only dependency projection for Meteorite.
//!
//! The application supplies opaque node identities, ordered nodes and directed
//! edges. This module validates topology, computes a deterministic bounded
//! presentation layout, and renders either a positioned graph or a list with
//! predecessor/successor markers. Layout is presentation only; it never claims
//! execution status or dependency validity beyond the supplied topology.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use dioxus::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_DEPENDENCY_INSTANCE: AtomicUsize = AtomicUsize::new(0);

const GRAPH_CLASS: &str = "met-dependency-graph";
const CANVAS_CLASS: &str = "met-dependency-graph-canvas";
const NODE_CLASS: &str = "met-dependency-node";
const LIST_CLASS: &str = "met-dependency-list";
const DIAGNOSTICS_CLASS: &str = "met-dependency-diagnostics";
const NODE_WIDTH: u32 = 168;
const NODE_HEIGHT: u32 = 56;
const HORIZONTAL_GAP: u32 = 72;
const VERTICAL_GAP: u32 = 28;
const CANVAS_PADDING: u32 = 24;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TopologyAvailability {
    Available,
    Unavailable(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyNode {
    pub id: String,
    pub label: String,
    /// Optional caller-supplied detail. Rats never derives status from it.
    pub detail: Option<String>,
}

impl DependencyNode {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), detail: None }
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyEdge {
    pub source: String,
    pub target: String,
}

impl DependencyEdge {
    pub fn new(source: impl Into<String>, target: impl Into<String>) -> Self {
        Self { source: source.into(), target: target.into() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyInput {
    pub nodes: Vec<DependencyNode>,
    pub edges: Vec<DependencyEdge>,
}

impl DependencyInput {
    pub fn new(nodes: Vec<DependencyNode>, edges: Vec<DependencyEdge>) -> Self {
        Self { nodes, edges }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DependencyLimits {
    pub max_nodes: usize,
    pub max_edges: usize,
    pub max_label_bytes: usize,
    pub max_parallel_width: usize,
}

impl Default for DependencyLimits {
    fn default() -> Self {
        Self { max_nodes: 128, max_edges: 512, max_label_bytes: 512, max_parallel_width: 3 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DependencyLayoutMode {
    #[default]
    Auto,
    Graph,
    List,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DependencyDiagnostic {
    Unavailable(String),
    DuplicateNode(String),
    DuplicateEdge { source: String, target: String },
    DanglingEdge { source: String, target: String },
    SelfEdge(String),
    Cycle,
    NodeLimit { omitted: usize },
    EdgeLimit { omitted: usize },
    LabelTruncated { id: String, bytes: usize },
    ListWidthFallback { parallel_width: usize },
}

impl DependencyDiagnostic {
    pub fn message(&self) -> String {
        match self {
            Self::Unavailable(reason) => format!("Topology unavailable: {reason}"),
            Self::DuplicateNode(id) => format!("Duplicate node id: {id}"),
            Self::DuplicateEdge { source, target } => format!("Duplicate edge: {source} -> {target}"),
            Self::DanglingEdge { source, target } => format!("Edge endpoint is missing: {source} -> {target}"),
            Self::SelfEdge(id) => format!("Self edge is not a dependency: {id}"),
            Self::Cycle => "Supplied edges contain a cycle; no dependency ranking is shown".to_string(),
            Self::NodeLimit { omitted } => format!("{omitted} node(s) omitted by the rendering bound"),
            Self::EdgeLimit { omitted } => format!("{omitted} edge(s) omitted by the rendering bound"),
            Self::LabelTruncated { id, bytes } => format!("Label for {id} exceeds {bytes} bytes and was truncated"),
            Self::ListWidthFallback { parallel_width } => {
                format!("Parallel width {parallel_width} exceeds the list bound; showing the graph layout")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyNodeView {
    pub id: String,
    pub label: String,
    pub detail: Option<String>,
    pub rank: usize,
    pub row: usize,
    pub incoming: Vec<String>,
    pub outgoing: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyEdgeView {
    pub source: String,
    pub target: String,
    pub path: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DependencyLayout {
    Graph,
    List,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyProjection {
    pub nodes: Vec<DependencyNodeView>,
    pub edges: Vec<DependencyEdgeView>,
    pub layout: DependencyLayout,
    pub rank_count: usize,
    pub parallel_width: usize,
    pub omitted_nodes: usize,
    pub omitted_edges: usize,
    pub complete: bool,
    pub diagnostics: Vec<DependencyDiagnostic>,
    pub width: u32,
    pub height: u32,
}

/// Validate and project supplied topology. Structural errors, cycles and
/// unavailable topology produce an explicit fallback list without fabricated
/// edges; exceeding a bound reports exactly what was omitted.
pub fn project_dependency_graph(
    input: &DependencyInput,
    availability: &TopologyAvailability,
    mode: DependencyLayoutMode,
    limits: DependencyLimits,
) -> DependencyProjection {
    let mut diagnostics = Vec::new();
    if let TopologyAvailability::Unavailable(reason) = availability {
        diagnostics.push(DependencyDiagnostic::Unavailable(reason.clone()));
        return fallback_projection(input, limits, diagnostics);
    }
    if input.nodes.is_empty() && input.edges.is_empty() {
        return DependencyProjection {
            nodes: Vec::new(),
            edges: Vec::new(),
            layout: DependencyLayout::List,
            rank_count: 0,
            parallel_width: 0,
            omitted_nodes: 0,
            omitted_edges: 0,
            complete: true,
            diagnostics,
            width: 0,
            height: 0,
        };
    }

    let mut seen = BTreeSet::new();
    let mut unique_nodes = Vec::new();
    for node in &input.nodes {
        if !seen.insert(node.id.as_str()) {
            diagnostics.push(DependencyDiagnostic::DuplicateNode(node.id.clone()));
            continue;
        }
        unique_nodes.push(node.clone());
    }
    let all_node_ids = unique_nodes.iter().map(|node| node.id.clone()).collect::<BTreeSet<_>>();

    let omitted_nodes = unique_nodes.len().saturating_sub(limits.max_nodes);
    if omitted_nodes > 0 {
        diagnostics.push(DependencyDiagnostic::NodeLimit { omitted: omitted_nodes });
        unique_nodes.truncate(limits.max_nodes);
    }

    let mut nodes = Vec::with_capacity(unique_nodes.len());
    for node in unique_nodes {
        let (label, truncated) = truncate_label(&node.label, limits.max_label_bytes);
        if truncated {
            diagnostics.push(DependencyDiagnostic::LabelTruncated {
                id: node.id.clone(),
                bytes: limits.max_label_bytes,
            });
        }
        nodes.push(DependencyNodeView {
            id: node.id,
            label,
            detail: node.detail,
            rank: 0,
            row: 0,
            incoming: Vec::new(),
            outgoing: Vec::new(),
        });
    }

    let indices = nodes
        .iter()
        .enumerate()
        .map(|(index, node)| (node.id.clone(), index))
        .collect::<BTreeMap<_, _>>();
    let mut edge_keys = BTreeSet::new();
    let mut valid_edges = Vec::new();
    let mut structural_error = false;
    let mut edges_omitted_by_node_bound = 0_usize;
    for edge in &input.edges {
        if edge.source == edge.target {
            diagnostics.push(DependencyDiagnostic::SelfEdge(edge.source.clone()));
            structural_error = true;
            continue;
        }
        if !all_node_ids.contains(&edge.source) || !all_node_ids.contains(&edge.target) {
            diagnostics.push(DependencyDiagnostic::DanglingEdge {
                source: edge.source.clone(),
                target: edge.target.clone(),
            });
            structural_error = true;
            continue;
        }
        let (Some(source), Some(target)) = (indices.get(&edge.source), indices.get(&edge.target)) else {
            // Both endpoints exist in the supplied topology but one was removed
            // by the declared node bound; report it as omitted, not dangling.
            edges_omitted_by_node_bound = edges_omitted_by_node_bound.saturating_add(1);
            continue;
        };
        if !edge_keys.insert((edge.source.clone(), edge.target.clone())) {
            diagnostics.push(DependencyDiagnostic::DuplicateEdge {
                source: edge.source.clone(),
                target: edge.target.clone(),
            });
            structural_error = true;
            continue;
        }
        valid_edges.push((*source, *target));
    }

    if structural_error {
        return fallback_projection_from_nodes(nodes, limits, diagnostics);
    }

    let omitted_edges = valid_edges
        .len()
        .saturating_sub(limits.max_edges)
        .saturating_add(edges_omitted_by_node_bound);
    if omitted_edges > 0 {
        diagnostics.push(DependencyDiagnostic::EdgeLimit { omitted: omitted_edges });
        valid_edges.truncate(limits.max_edges);
    }

    let Some((rank_by_id, rows_by_rank, rank_count)) = rank_nodes(&nodes, &valid_edges) else {
        diagnostics.push(DependencyDiagnostic::Cycle);
        return fallback_projection_from_nodes(nodes, limits, diagnostics);
    };
    let parallel_width = rows_by_rank.values().map(|rows| rows.len()).max().unwrap_or(0);

    for (index, node) in nodes.iter_mut().enumerate() {
        node.rank = rank_by_id.get(&node.id).copied().unwrap_or_default();
        node.row = rows_by_rank.get(&node.rank).and_then(|rows| rows.iter().position(|row| *row == index)).unwrap_or(0);
    }
    for (source, target) in &valid_edges {
        let source_id = nodes[*source].id.clone();
        let target_id = nodes[*target].id.clone();
        nodes[*source].outgoing.push(target_id);
        nodes[*target].incoming.push(source_id);
    }

    let mut wanted_layout = match mode {
        DependencyLayoutMode::Graph => DependencyLayout::Graph,
        DependencyLayoutMode::List => DependencyLayout::List,
        DependencyLayoutMode::Auto if parallel_width <= limits.max_parallel_width => DependencyLayout::List,
        DependencyLayoutMode::Auto => {
            diagnostics.push(DependencyDiagnostic::ListWidthFallback { parallel_width });
            DependencyLayout::Graph
        }
    };
    if wanted_layout == DependencyLayout::List && parallel_width > limits.max_parallel_width {
        diagnostics.push(DependencyDiagnostic::ListWidthFallback { parallel_width });
        wanted_layout = DependencyLayout::Graph;
    }

    let mut edge_views = Vec::new();
    let mut width = 0;
    let mut height = 0;
    if wanted_layout == DependencyLayout::Graph {
        let positions = nodes
            .iter()
            .map(|node| (node.id.clone(), (node.rank, node.row)))
            .collect::<BTreeMap<_, _>>();
        let max_row = nodes.iter().map(|node| node.row).max().unwrap_or(0);
        width = CANVAS_PADDING
            .saturating_mul(2)
            .saturating_add(u32::try_from(rank_count.max(1)).unwrap_or(u32::MAX).saturating_mul(NODE_WIDTH))
            .saturating_add(u32::try_from(rank_count.saturating_sub(1)).unwrap_or(u32::MAX).saturating_mul(HORIZONTAL_GAP));
        height = CANVAS_PADDING
            .saturating_mul(2)
            .saturating_add(u32::try_from(max_row.saturating_add(1)).unwrap_or(u32::MAX).saturating_mul(NODE_HEIGHT))
            .saturating_add(u32::try_from(max_row).unwrap_or(u32::MAX).saturating_mul(VERTICAL_GAP));
        for (source, target) in &valid_edges {
            if let (Some(source_pos), Some(target_pos)) = (
                positions.get(&nodes[*source].id),
                positions.get(&nodes[*target].id),
            ) {
                let x1 = CANVAS_PADDING
                    .saturating_add(u32::try_from(source_pos.0).unwrap_or(0).saturating_mul(NODE_WIDTH + HORIZONTAL_GAP))
                    .saturating_add(NODE_WIDTH);
                let y1 = CANVAS_PADDING
                    .saturating_add(u32::try_from(source_pos.1).unwrap_or(0).saturating_mul(NODE_HEIGHT + VERTICAL_GAP))
                    .saturating_add(NODE_HEIGHT / 2);
                let x2 = CANVAS_PADDING
                    .saturating_add(u32::try_from(target_pos.0).unwrap_or(0).saturating_mul(NODE_WIDTH + HORIZONTAL_GAP));
                let y2 = CANVAS_PADDING
                    .saturating_add(u32::try_from(target_pos.1).unwrap_or(0).saturating_mul(NODE_HEIGHT + VERTICAL_GAP))
                    .saturating_add(NODE_HEIGHT / 2);
                let midpoint = x1.saturating_add(x2) / 2;
                edge_views.push(DependencyEdgeView {
                    source: nodes[*source].id.clone(),
                    target: nodes[*target].id.clone(),
                    path: format!("M {x1} {y1} C {midpoint} {y1}, {midpoint} {y2}, {x2} {y2}"),
                });
            }
        }
    }

    DependencyProjection {
        nodes,
        edges: edge_views,
        layout: wanted_layout,
        rank_count,
        parallel_width,
        omitted_nodes,
        omitted_edges,
        complete: omitted_nodes == 0 && omitted_edges == 0,
        diagnostics,
        width,
        height,
    }
}

fn fallback_projection(
    input: &DependencyInput,
    limits: DependencyLimits,
    diagnostics: Vec<DependencyDiagnostic>,
) -> DependencyProjection {
    let nodes = input
        .nodes
        .iter()
        .take(limits.max_nodes)
        .map(|node| {
            let (label, _) = truncate_label(&node.label, limits.max_label_bytes);
            DependencyNodeView {
                id: node.id.clone(),
                label,
                detail: node.detail.clone(),
                rank: 0,
                row: 0,
                incoming: Vec::new(),
                outgoing: Vec::new(),
            }
        })
        .collect::<Vec<_>>();
    DependencyProjection {
        nodes,
        edges: Vec::new(),
        layout: DependencyLayout::Unavailable,
        rank_count: 0,
        parallel_width: 0,
        omitted_nodes: input.nodes.len().saturating_sub(limits.max_nodes),
        omitted_edges: input.edges.len(),
        complete: false,
        diagnostics,
        width: 0,
        height: 0,
    }
}

fn fallback_projection_from_nodes(
    nodes: Vec<DependencyNodeView>,
    _limits: DependencyLimits,
    diagnostics: Vec<DependencyDiagnostic>,
) -> DependencyProjection {
    DependencyProjection {
        nodes,
        edges: Vec::new(),
        layout: DependencyLayout::Unavailable,
        rank_count: 0,
        parallel_width: 0,
        omitted_nodes: 0,
        omitted_edges: 0,
        complete: false,
        diagnostics,
        width: 0,
        height: 0,
    }
}

fn rank_nodes(
    nodes: &[DependencyNodeView],
    edges: &[(usize, usize)],
) -> Option<(BTreeMap<String, usize>, BTreeMap<usize, Vec<usize>>, usize)> {
    let mut indegree = vec![0_usize; nodes.len()];
    let mut outgoing = vec![Vec::<usize>::new(); nodes.len()];
    for (source, target) in edges {
        indegree[*target] = indegree[*target].saturating_add(1);
        outgoing[*source].push(*target);
    }
    let mut ready = (0..nodes.len()).filter(|index| indegree[*index] == 0).collect::<Vec<_>>();
    let mut rank_by_id = BTreeMap::new();
    let mut rows_by_rank = BTreeMap::<usize, Vec<usize>>::new();
    let mut visited = 0;
    while let Some(index) = ready.first().copied() {
        ready.remove(0);
        visited += 1;
        let rank = edges
            .iter()
            .filter(|(_, target)| *target == index)
            .map(|(source, _)| rank_by_id.get(&nodes[*source].id).copied().unwrap_or(0) + 1)
            .max()
            .unwrap_or(0);
        rank_by_id.insert(nodes[index].id.clone(), rank);
        rows_by_rank.entry(rank).or_default().push(index);
        for target in &outgoing[index] {
            indegree[*target] = indegree[*target].saturating_sub(1);
            if indegree[*target] == 0 {
                ready.push(*target);
            }
        }
    }
    if visited != nodes.len() {
        return None;
    }
    let rank_count = rank_by_id.values().copied().max().unwrap_or(0).saturating_add(1);
    Some((rank_by_id, rows_by_rank, rank_count))
}

fn truncate_label(label: &str, max_bytes: usize) -> (String, bool) {
    if label.len() <= max_bytes {
        return (label.to_string(), false);
    }
    let mut end = max_bytes;
    while end > 0 && !label.is_char_boundary(end) {
        end -= 1;
    }
    (format!("{}…", &label[..end]), true)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DependencyIntent {
    Select { generation: String, node_id: String },
    Activate { generation: String, node_id: String },
}

impl DependencyIntent {
    /// The supplied topology generation this gesture was observed against.
    pub fn generation(&self) -> &str {
        match self {
            Self::Select { generation, .. } | Self::Activate { generation, .. } => generation,
        }
    }

    /// The opaque caller identity this gesture names.
    pub fn node_id(&self) -> &str {
        match self {
            Self::Select { node_id, .. } | Self::Activate { node_id, .. } => node_id,
        }
    }

    /// A gesture observed against an older generation cannot select whatever
    /// now occupies the same position in a replacement snapshot.
    pub fn applies_to_generation(&self, generation: &str) -> bool {
        self.generation() == generation
    }
}

/// Bounded navigation over the retained node order shared by graph and list
/// presentations. Home/End and arrows clamp instead of wrapping so focus never
/// jumps across the graph unexpectedly.
pub fn dependency_navigation_target(index: usize, len: usize, key: &Key) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let last = len - 1;
    match key {
        Key::ArrowDown => Some(index.saturating_add(1).min(last)),
        Key::ArrowUp => Some(index.saturating_sub(1)),
        Key::Home => Some(0),
        Key::End => Some(last),
        _ => None,
    }
}

fn dependency_instance_id(raw: usize) -> String {
    format!("met-dependency-instance-{raw}")
}

#[cfg(any(target_arch = "wasm32", test))]
fn dependency_focus_eval(instance: &str, node_id: &str) -> String {
    format!(
        "(()=>{{const root=document.querySelector('[data-dependency-instance=\"{instance}\"]');if(!root)return;const node=root.querySelector(`[data-node-id=\"${{CSS.escape({node_id})}}\"]`);node?.focus();}})()",
        node_id = js_string_literal(node_id),
    )
}

/// Escape a value for a JavaScript double-quoted string literal. Untrusted node
/// identities must not break out of the literal or smuggle new source.
#[cfg(any(target_arch = "wasm32", test))]
fn js_string_literal(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len() + 2);
    escaped.push('"');
    for ch in value.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            ch if u32::from(ch) < 0x20 => {
                use std::fmt::Write;
                let _ = write!(escaped, "\\u{:04x}", u32::from(ch));
            }
            ch => escaped.push(ch),
        }
    }
    escaped.push('"');
    escaped
}

#[derive(Props, Clone, PartialEq)]
pub struct DependencyGraphProps {
    pub input: DependencyInput,
    #[props(default = TopologyAvailability::Available)]
    pub availability: TopologyAvailability,
    #[props(default)]
    pub mode: DependencyLayoutMode,
    #[props(default)]
    pub limits: DependencyLimits,
    #[props(default)]
    pub selected: Option<String>,
    #[props(default)]
    pub generation: String,
    #[props(default)]
    pub on_intent: Option<EventHandler<DependencyIntent>>,
    #[props(default = "Dependency graph".to_string())]
    pub label: String,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn DependencyGraph(props: DependencyGraphProps) -> Element {
    let instance = use_hook(|| dependency_instance_id(NEXT_DEPENDENCY_INSTANCE.fetch_add(1, Ordering::Relaxed)));
    let mut keyboard_navigation = use_signal(|| false);
    let class = join_classes(&[GRAPH_CLASS, &props.class]);
    let projection = project_dependency_graph(&props.input, &props.availability, props.mode, props.limits);
    let generation = if props.generation.is_empty() {
        "dependency-input".to_string()
    } else {
        props.generation.clone()
    };
    let on_intent = props.on_intent;
    let selected = props.selected.clone();
    let node_count = projection.nodes.len();
    let node_ids = projection.nodes.iter().map(|node| node.id.clone()).collect::<Vec<_>>();

    rsx! {
        section {
            class: "{class}",
            "data-dependency-instance": "{instance}",
            "data-keyboard-navigation": if keyboard_navigation() { "true" } else { "false" },
            role: "region",
            "aria-label": "{props.label}",
            "data-layout": match projection.layout {
                DependencyLayout::Graph => "graph",
                DependencyLayout::List => "list",
                DependencyLayout::Unavailable => "unavailable",
            },
            "data-complete": if projection.complete { "true" } else { "false" },
            if !projection.diagnostics.is_empty() {
                div { class: "{DIAGNOSTICS_CLASS}", role: "alert",
                    for diagnostic in projection.diagnostics.iter() {
                        p { key: "{diagnostic.message()}", {diagnostic.message()} }
                    }
                }
            }
            if projection.layout == DependencyLayout::Graph {
                div {
                    class: "{CANVAS_CLASS}",
                    style: "width: {projection.width}px; height: {projection.height}px;",
                    svg {
                        class: "met-dependency-edges",
                        xmlns: "http://www.w3.org/2000/svg",
                        view_box: "0 0 {projection.width} {projection.height}",
                        width: "{projection.width}",
                        height: "{projection.height}",
                        "aria-hidden": "true",
                        for edge in projection.edges.iter() {
                            path {
                                key: "{edge.source}-{edge.target}",
                                class: "met-dependency-edge",
                                d: "{edge.path}",
                                fill: "none",
                            }
                        }
                    }
                    for (index, node) in projection.nodes.iter().enumerate() {
                        {
                            let node_id = node.id.clone();
                            let click_id = node_id.clone();
                            let activate_id = node_id.clone();
                            let keyboard_id = node_id.clone();
                            let click_generation = generation.clone();
                            let activate_generation = generation.clone();
                            let keyboard_generation = generation.clone();
                            let keyboard_targets = node_ids.clone();
                            #[cfg(target_arch = "wasm32")]
                            let keyboard_instance = instance.clone();
                            let selected = selected.clone();
                            let is_selected = selected.as_deref() == Some(node.id.as_str());
                            let x = CANVAS_PADDING
                                .saturating_add(u32::try_from(node.rank).unwrap_or(0).saturating_mul(NODE_WIDTH + HORIZONTAL_GAP));
                            let y = CANVAS_PADDING
                                .saturating_add(u32::try_from(node.row).unwrap_or(0).saturating_mul(NODE_HEIGHT + VERTICAL_GAP));
                            let style = format!("left: {x}px; top: {y}px; width: {NODE_WIDTH}px; min-height: {NODE_HEIGHT}px;");
                            rsx! {
                                button {
                                    key: "{node.id}",
                                    r#type: "button",
                                    class: if is_selected { "{NODE_CLASS} met-selected" } else { "{NODE_CLASS}" },
                                    style: "{style}",
                                    "data-node-id": "{node.id}",
                                    "aria-pressed": if is_selected { "true" } else { "false" },
                                    onclick: move |_| emit(
                                        on_intent,
                                        DependencyIntent::Select { generation: click_generation.clone(), node_id: click_id.clone() },
                                    ),
                                    ondoubleclick: move |_| emit(
                                        on_intent,
                                        DependencyIntent::Activate { generation: activate_generation.clone(), node_id: activate_id.clone() },
                                    ),
                                    onkeydown: move |event: KeyboardEvent| {
                                        if event.is_composing() {
                                            return;
                                        }
                                        let key = event.key();
                                        let target = dependency_navigation_target(index, node_count, &key);
                                        if let Some(target) = target
                                            && let Some(target_id) = keyboard_targets.get(target)
                                        {
                                            event.prevent_default();
                                            keyboard_navigation.set(true);
                                            emit(
                                                on_intent,
                                                DependencyIntent::Select {
                                                    generation: keyboard_generation.clone(),
                                                    node_id: target_id.clone(),
                                                },
                                            );
                                            #[cfg(target_arch = "wasm32")]
                                            {
                                                let _ = dioxus::document::eval(&dependency_focus_eval(&keyboard_instance, target_id));
                                            }
                                        } else if matches!(&key, Key::Enter) {
                                            event.prevent_default();
                                            emit(
                                                on_intent,
                                                DependencyIntent::Activate { generation: keyboard_generation.clone(), node_id: keyboard_id.clone() },
                                            );
                                        }
                                    },
                                    span { class: "met-dependency-node-label", "{node.label}" }
                                    if let Some(detail) = &node.detail {
                                        span { class: "met-dependency-node-detail", "{detail}" }
                                    }
                                }
                            }
                        }
                    }
                }
            } else {
                table { class: "{LIST_CLASS}",
                    thead { tr {
                        th { scope: "col", "Node" }
                        th { scope: "col", "Predecessors" }
                        th { scope: "col", "Successors" }
                    } }
                    tbody {
                        for (list_index, node) in projection.nodes.iter().enumerate() {
                            {
                                let node_id = node.id.clone();
                                let button_id = node.id.clone();
                                let is_selected = selected.as_deref() == Some(node.id.as_str());
                                let predecessors = if node.incoming.is_empty() { "—".to_string() } else { node.incoming.join(", ") };
                                let successors = if node.outgoing.is_empty() { "—".to_string() } else { node.outgoing.join(", ") };
                                let list_node_ids = node_ids.clone();
                                #[cfg(target_arch = "wasm32")]
                                let list_instance = instance.clone();
                                let list_generation = generation.clone();
                                rsx! {
                                    tr {
                                        key: "{node.id}",
                                        class: if is_selected { "met-selected" } else { "" },
                                        td {
                                            button {
                                                r#type: "button",
                                                "data-node-id": "{button_id}",
                                                "aria-pressed": if is_selected { "true" } else { "false" },
                                                onclick: {
                                                    let generation = generation.clone();
                                                    let node_id = node_id.clone();
                                                    move |_| emit(
                                                        on_intent,
                                                        DependencyIntent::Select { generation: generation.clone(), node_id: node_id.clone() },
                                                    )
                                                },
                                                onkeydown: move |event: KeyboardEvent| {
                                                    if event.is_composing() {
                                                        return;
                                                    }
                                                    let key = event.key();
                                                    if let Some(target) = dependency_navigation_target(list_index, list_node_ids.len(), &key)
                                                        && let Some(target_id) = list_node_ids.get(target)
                                                    {
                                                        event.prevent_default();
                                                        keyboard_navigation.set(true);
                                                        emit(
                                                            on_intent,
                                                            DependencyIntent::Select {
                                                                generation: list_generation.clone(),
                                                                node_id: target_id.clone(),
                                                            },
                                                        );
                                                        #[cfg(target_arch = "wasm32")]
                                                        {
                                                            let _ = dioxus::document::eval(&dependency_focus_eval(&list_instance, target_id));
                                                        }
                                                    } else if matches!(&key, Key::Enter) {
                                                        event.prevent_default();
                                                        emit(
                                                            on_intent,
                                                            DependencyIntent::Activate {
                                                                generation: list_generation.clone(),
                                                                node_id: button_id.clone(),
                                                            },
                                                        );
                                                    }
                                                },
                                                "{node.label}"
                                                if let Some(detail) = &node.detail {
                                                    span { class: "met-dependency-node-detail", " {detail}" }
                                                }
                                            }
                                        }
                                        td { "{predecessors}" }
                                        td { "{successors}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if projection.omitted_nodes > 0 || projection.omitted_edges > 0 {
                p { class: "{DIAGNOSTICS_CLASS}", role: "status",
                    "{projection.omitted_nodes} node(s) and {projection.omitted_edges} edge(s) omitted"
                }
            }
        }
    }
}

fn emit(handler: Option<EventHandler<DependencyIntent>>, intent: DependencyIntent) {
    if let Some(handler) = handler {
        handler.call(intent);
    }
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str) -> DependencyNode {
        DependencyNode::new(id, id.to_uppercase())
    }

    fn edge(source: &str, target: &str) -> DependencyEdge {
        DependencyEdge::new(source, target)
    }

    fn project(input: DependencyInput) -> DependencyProjection {
        project_dependency_graph(
            &input,
            &TopologyAvailability::Available,
            DependencyLayoutMode::Auto,
            DependencyLimits::default(),
        )
    }

    #[test]
    fn linear_chain_projects_to_list_with_ranks() {
        let projection = project(DependencyInput::new(
            vec![node("a"), node("b"), node("c")],
            vec![edge("a", "b"), edge("b", "c")],
        ));

        assert_eq!(projection.layout, DependencyLayout::List);
        assert_eq!(projection.parallel_width, 1);
        assert_eq!(projection.nodes[2].rank, 2);
        assert_eq!(projection.nodes[1].incoming, vec!["a"]);
        assert_eq!(projection.nodes[1].outgoing, vec!["c"]);
    }

    #[test]
    fn branch_and_merge_keep_stable_input_order_and_width() {
        let projection = project(DependencyInput::new(
            vec![node("a"), node("b"), node("c"), node("d")],
            vec![edge("a", "b"), edge("a", "c"), edge("b", "d"), edge("c", "d")],
        ));

        assert_eq!(projection.parallel_width, 2);
        assert_eq!(projection.nodes[3].incoming, vec!["b", "c"]);
        assert_eq!(projection.layout, DependencyLayout::List);
    }

    #[test]
    fn disconnected_nodes_are_independent_rows_not_stages() {
        let projection = project(DependencyInput::new(vec![node("a"), node("b")], vec![]));

        assert_eq!(projection.layout, DependencyLayout::List);
        assert!(projection.nodes[0].incoming.is_empty());
        assert!(projection.nodes[1].outgoing.is_empty());
    }

    #[test]
    fn empty_input_is_an_explicit_empty_projection() {
        let projection = project(DependencyInput::new(vec![], vec![]));

        assert!(projection.nodes.is_empty());
        assert_eq!(projection.layout, DependencyLayout::List);
        assert!(projection.complete);
        assert!(projection.diagnostics.is_empty());
    }

    #[test]
    fn cycles_fall_back_without_edges() {
        let projection = project(DependencyInput::new(
            vec![node("a"), node("b")],
            vec![edge("a", "b"), edge("b", "a")],
        ));

        assert_eq!(projection.layout, DependencyLayout::Unavailable);
        assert!(projection.edges.is_empty());
        assert!(projection.diagnostics.contains(&DependencyDiagnostic::Cycle));
        assert_eq!(projection.nodes.len(), 2);
    }

    #[test]
    fn duplicate_nodes_and_dangling_edges_are_explicit() {
        let projection = project(DependencyInput::new(
            vec![node("a"), node("a")],
            vec![edge("a", "missing")],
        ));
        let messages = projection.diagnostics.iter().map(DependencyDiagnostic::message).collect::<Vec<_>>();

        assert!(messages.iter().any(|message| message.contains("Duplicate node")));
        assert!(messages.iter().any(|message| message.contains("endpoint is missing")));
        assert!(projection.edges.is_empty());
    }

    #[test]
    fn unavailable_topology_never_fabricates_edges() {
        let projection = project_dependency_graph(
            &DependencyInput::new(vec![node("a"), node("b")], vec![edge("a", "b")]),
            &TopologyAvailability::Unavailable("provider timeout".into()),
            DependencyLayoutMode::Auto,
            DependencyLimits::default(),
        );

        assert_eq!(projection.layout, DependencyLayout::Unavailable);
        assert!(projection.edges.is_empty());
        assert!(projection.nodes[0].outgoing.is_empty());
        assert!(projection.diagnostics.iter().any(|diagnostic| matches!(diagnostic, DependencyDiagnostic::Unavailable(_))));
    }

    #[test]
    fn bounds_report_omitted_material() {
        let limits = DependencyLimits { max_nodes: 2, max_edges: 1, ..DependencyLimits::default() };
        let projection = project_dependency_graph(
            &DependencyInput::new(
                vec![node("a"), node("b"), node("c")],
                vec![edge("a", "b"), edge("b", "c")],
            ),
            &TopologyAvailability::Available,
            DependencyLayoutMode::Auto,
            limits,
        );

        assert_eq!(projection.omitted_nodes, 1);
        assert_eq!(projection.omitted_edges, 1);
        assert!(!projection.complete);
    }

    #[test]
    fn parallel_width_over_bound_falls_back_to_graph_with_diagnostic() {
        let projection = project(DependencyInput::new(
            vec![node("root"), node("a"), node("b"), node("c"), node("d")],
            vec![
                edge("root", "a"),
                edge("root", "b"),
                edge("root", "c"),
                edge("root", "d"),
            ],
        ));

        assert_eq!(projection.layout, DependencyLayout::Graph);
        assert!(projection
            .diagnostics
            .iter()
            .any(|diagnostic| matches!(diagnostic, DependencyDiagnostic::ListWidthFallback { .. })));
    }

    #[test]
    fn long_labels_truncate_on_a_character_boundary() {
        let input = DependencyInput::new(
            vec![DependencyNode::new("a", "é".repeat(400))],
            vec![],
        );
        let projection = project_dependency_graph(
            &input,
            &TopologyAvailability::Available,
            DependencyLayoutMode::Auto,
            DependencyLimits { max_label_bytes: 8, ..DependencyLimits::default() },
        );

        assert!(projection.nodes[0].label.ends_with('…'));
        assert!(projection.nodes[0].label.len() <= 11);
        assert!(projection.diagnostics.iter().any(|diagnostic| matches!(diagnostic, DependencyDiagnostic::LabelTruncated { .. })));
    }

    #[test]
    fn explicit_graph_mode_positions_edges() {
        let projection = project_dependency_graph(
            &DependencyInput::new(vec![node("a"), node("b")], vec![edge("a", "b")]),
            &TopologyAvailability::Available,
            DependencyLayoutMode::Graph,
            DependencyLimits::default(),
        );

        assert_eq!(projection.layout, DependencyLayout::Graph);
        assert_eq!(projection.edges.len(), 1);
        assert!(projection.edges[0].path.starts_with('M'));
        assert!(projection.width > 0);
    }

    #[test]
    fn arrow_home_and_end_navigation_clamps_without_wrapping() {
        assert_eq!(dependency_navigation_target(1, 4, &Key::ArrowDown), Some(2));
        assert_eq!(dependency_navigation_target(1, 4, &Key::ArrowUp), Some(0));
        assert_eq!(dependency_navigation_target(3, 4, &Key::ArrowDown), Some(3));
        assert_eq!(dependency_navigation_target(0, 4, &Key::ArrowUp), Some(0));
        assert_eq!(dependency_navigation_target(2, 4, &Key::Home), Some(0));
        assert_eq!(dependency_navigation_target(0, 4, &Key::End), Some(3));
        assert_eq!(dependency_navigation_target(0, 0, &Key::ArrowDown), None);
        assert_eq!(dependency_navigation_target(0, 4, &Key::Enter), None);
    }

    #[test]
    fn focus_script_targets_the_instance_and_node_without_effects() {
        let script = dependency_focus_eval("met-dependency-instance-2", "build\"a");
        assert!(script.contains("[data-dependency-instance=\"met-dependency-instance-2\"]"));
        assert!(script.contains("CSS.escape"));
        assert!(script.contains("node?.focus()"));
        assert!(!script.contains("fetch"));
    }

    #[test]
    fn focus_script_literal_cannot_break_out_of_the_javascript_string() {
        assert_eq!(js_string_literal("a\"b\nc\\d"), "\"a\\\"b\\nc\\\\d\"");
        assert_eq!(js_string_literal("\u{1}"), "\"\\u0001\"");

        let script = dependency_focus_eval("met-dependency-instance-4", "x\";alert(1);//\n");
        assert!(!script.contains('\n'), "a raw newline must not terminate the script: {script}");
        assert!(script.contains("\\\""));
        assert!(script.contains("//\\n"));
    }

    #[test]
    fn selected_node_refresh_reports_removal_without_selecting_a_replacement() {
        let first = project(DependencyInput::new(
            vec![node("a"), node("b"), node("c")],
            vec![edge("a", "b"), edge("b", "c")],
        ));
        let selected = "b";
        assert!(first.nodes.iter().any(|node| node.id == selected));

        let replacement = project(DependencyInput::new(
            vec![node("a"), node("z"), node("c")],
            vec![edge("a", "z"), edge("z", "c")],
        ));
        assert!(replacement.nodes.iter().all(|node| node.id != selected), "the refresh removes the selected identity");
        assert_eq!(replacement.nodes[1].id, "z", "a replacement occupies the same retained position");
        assert!(
            !replacement.nodes.iter().any(|node| node.id == selected),
            "the replacement identity must not inherit the removed selection"
        );
    }

    #[test]
    fn stale_intents_are_bound_to_their_observed_generation() {
        let gesture = DependencyIntent::Select {
            generation: String::from("gen-1"),
            node_id: String::from("b"),
        };

        assert_eq!(gesture.generation(), "gen-1");
        assert_eq!(gesture.node_id(), "b");
        assert!(gesture.applies_to_generation("gen-1"));
        assert!(!gesture.applies_to_generation("gen-2"));

        let activation = DependencyIntent::Activate {
            generation: String::from("gen-1"),
            node_id: String::from("b"),
        };
        assert!(!activation.applies_to_generation("gen-2"));
    }
}
