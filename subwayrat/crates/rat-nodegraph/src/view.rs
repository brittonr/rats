//! Ratatui rendering and interaction for the node graph.
//!
//! Provides [`NodeGraphWidget`] (a `StatefulWidget`) and [`NodeGraphState`] that
//! hold the graph, viewport, selection, and interaction state. Input is handled
//! via [`NodeGraphState::handle_mouse`] and [`NodeGraphState::handle_key`], which
//! return [`GraphAction`] events for the caller to act on.

use crate::interaction::{
    GraphEdgeId, NodeGraphDiagnostic, NodeGraphIntent, NodeGraphInteractionPolicy,
    NodeGraphInteractionState, NodeGraphMessage, NodeGraphSession, NodeGraphSnapshot,
    NodeGraphTransition, project_nodegraph, reduce_nodegraph,
};
use crate::model::{Graph, NodeId, PortDirection, PortId};
use rat_canvas::{Position, Viewport};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::StatefulWidget;
// r[impl nodegraph_interaction.renderer_state]
// r[impl nodegraph_interaction.adapter]
// r[impl nodegraph_interaction.compatibility]

macro_rules! canvas_axis {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
        pub struct $name(i32);

        impl $name {
            /// Creates a canvas coordinate from a scaled backing value.
            #[must_use]
            pub const fn from_scaled(value: i32) -> Self {
                Self(value)
            }

            /// Returns the backing value for renderer/projection arithmetic.
            #[must_use]
            pub const fn get(self) -> i32 {
                self.0
            }

            /// Adds a raw delta returning a value in this same coordinate role.
            #[must_use]
            pub fn plus(self, delta: i32) -> Self {
                Self(self.0 + delta)
            }

            /// Subtracts a raw delta returning a value in this same coordinate role.
            #[must_use]
            pub fn minus(self, delta: i32) -> Self {
                Self(self.0 - delta)
            }

            /// The minimum of two same-role coordinates.
            #[must_use]
            pub fn min(self, other: Self) -> Self {
                Self(self.0.min(other.0))
            }

            /// The maximum of two same-role coordinates.
            #[must_use]
            pub fn max(self, other: Self) -> Self {
                Self(self.0.max(other.0))
            }
        }
    };
}

canvas_axis!(
    /// Canvas-space horizontal coordinate.
    ///
    /// Distinct from a screen coordinate and from [`CanvasY`]; mixing roles
    /// fails at compile time.
    ///
    /// Supplying a vertical canvas coordinate where a horizontal one is
    /// required must not compile.
    ///
    /// ```compile_fail
    /// use rat_nodegraph::view::{CanvasX, CanvasY};
    /// let y = CanvasY::from_scaled(4);
    /// let x: CanvasX = y;
    /// ```
    CanvasX
);
canvas_axis!(
    /// Canvas-space vertical coordinate.
    ///
    /// Distinct from a screen coordinate and from [`CanvasX`]; mixing roles
    /// fails at compile time.
    ///
    /// Supplying a horizontal canvas coordinate where a vertical one is
    /// required must not compile.
    ///
    /// ```compile_fail
    /// use rat_nodegraph::view::{CanvasX, CanvasY};
    /// let x = CanvasX::from_scaled(4);
    /// let y: CanvasY = x;
    /// ```
    CanvasY
);

/// A point in canvas space with distinct horizontal and vertical roles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanvasPoint {
    /// Canvas-space horizontal coordinate.
    pub x: CanvasX,
    /// Canvas-space vertical coordinate.
    pub y: CanvasY,
}

impl CanvasPoint {
    /// Creates a canvas-space point.
    #[must_use]
    pub const fn new(x: CanvasX, y: CanvasY) -> Self {
        Self { x, y }
    }
}

// ---------------------------------------------------------------------------
// Actions
// ---------------------------------------------------------------------------

/// Caller-owned compatibility action produced from typed reducer intents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphAction {
    SelectionChanged {
        selected: Vec<NodeId>,
    },
    NodeMoved {
        node: NodeId,
        x: CanvasX,
        y: CanvasY,
    },
    EdgeCreated {
        source: PortId,
        target: PortId,
    },
    EdgeDeleted {
        source: PortId,
        target: PortId,
    },
    NodeActivated {
        node: NodeId,
    },
    WiringStarted {
        source: PortId,
    },
    WiringCancelled,
}

/// Renderer-only finite pointer session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InteractionMode {
    /// No pointer session is active.
    Normal,
    /// A renderer-owned drag capture is active.
    Dragging {
        origin_x: CanvasX,
        origin_y: CanvasY,
    },
    /// A renderer-owned box-selection rectangle is active.
    BoxSelect {
        start_x: CanvasX,
        start_y: CanvasY,
        end_x: CanvasX,
        end_y: CanvasY,
    },
}

// ---------------------------------------------------------------------------
// Color mapping
// ---------------------------------------------------------------------------

/// Default port-type → color palette.
pub fn default_type_color(type_tag: &str) -> Color {
    match type_tag {
        "string" => Color::Cyan,
        "number" => Color::Green,
        "bool" | "boolean" => Color::Yellow,
        "any" => Color::White,
        "error" => Color::Red,
        "object" | "json" => Color::Magenta,
        _ => Color::Gray,
    }
}

/// Type alias for custom color mapping function.
pub type TypeColorFn = Box<dyn Fn(&str) -> Color + Send + Sync>;

// ---------------------------------------------------------------------------
// State
// ---------------------------------------------------------------------------

/// Disposable Ratatui geometry, capture, and cache state.
#[derive(Debug)]
pub struct NodeGraphRendererState {
    pub viewport: Viewport,
    pub area: Rect,
    pub mode: InteractionMode,
    pub wiring_cursor: Option<CanvasPoint>,
    pub pointer_capture: bool,
    pub drag_samples: Vec<CanvasPoint>,
    pub bounds_cache: Vec<NodeBounds>,
    pub diagnostics: Vec<NodeGraphDiagnostic>,
}

impl NodeGraphRendererState {
    fn new(width: u16, height: u16) -> Self {
        Self {
            viewport: Viewport::new(width, height),
            area: Rect::new(0, 0, 0, 0),
            mode: InteractionMode::Normal,
            wiring_cursor: None,
            pointer_capture: false,
            drag_samples: Vec::new(),
            bounds_cache: Vec::new(),
            diagnostics: Vec::new(),
        }
    }
}

/// Compatibility shell with four explicit owners: graph, interaction, renderer, and caller intents.
pub struct NodeGraphState {
    graph: Graph,
    graph_generation: u64,
    pub interaction: NodeGraphInteractionState,
    pub renderer: NodeGraphRendererState,
}

impl NodeGraphState {
    pub fn new(graph: Graph, width: u16, height: u16) -> Self {
        let graph_generation = 1;
        let mut diagnostics = Vec::new();
        let snapshot = match NodeGraphSnapshot::from_graph(graph_generation, &graph) {
            Ok(snapshot) => snapshot,
            Err(diagnostic) => {
                diagnostics.push(diagnostic);
                NodeGraphSnapshot::empty(graph_generation)
            }
        };
        let bounds_cache = all_node_bounds(&graph);
        debug_assert_eq!(snapshot.generation(), graph_generation);
        debug_assert!(bounds_cache.len() <= graph.node_count());
        Self {
            graph,
            graph_generation,
            interaction: NodeGraphInteractionState::new(
                snapshot,
                NodeGraphInteractionPolicy::default(),
            ),
            renderer: NodeGraphRendererState {
                area: Rect::new(0, 0, width, height),
                bounds_cache,
                diagnostics,
                ..NodeGraphRendererState::new(width, height)
            },
        }
    }

    /// Reports the area the host will draw into. The host calls this when the
    /// terminal changes size; rendering only reads the reported geometry.
    pub fn set_viewport(&mut self, area: Rect) {
        self.renderer.area = area;
        self.renderer.viewport.resize(area.width, area.height);
        self.renderer.bounds_cache = all_node_bounds(&self.graph);
    }

    /// Returns the authoritative graph for read-only rendering and inspection.
    #[must_use]
    pub const fn graph(&self) -> &Graph {
        &self.graph
    }

    #[must_use]
    pub const fn graph_generation(&self) -> u64 {
        self.graph_generation
    }

    /// Applies one caller-approved compatibility action through graph authority.
    pub fn apply_action(&mut self, action: &GraphAction) {
        let prior_generation = self.graph_generation;
        debug_assert!(prior_generation >= 1);
        let accepted = match action {
            GraphAction::EdgeCreated { source, target } => {
                self.graph.edge_count() < crate::interaction::MAX_INTERACTION_EDGES
                    && self.graph.add_edge(*source, *target).is_ok()
            }
            GraphAction::EdgeDeleted { source, target } => {
                self.graph.remove_edge(*source, *target).is_ok()
            }
            GraphAction::NodeMoved { node, x, y } => {
                self.graph.node_mut(*node).is_some_and(|value| {
                    value.x = x.get();
                    value.y = y.get();
                    true
                })
            }
            GraphAction::SelectionChanged { .. }
            | GraphAction::NodeActivated { .. }
            | GraphAction::WiringStarted { .. }
            | GraphAction::WiringCancelled => return,
        };
        let _ = reduce_nodegraph(
            &mut self.interaction,
            NodeGraphMessage::ProposalResult { accepted },
        );
        if accepted {
            self.refresh_graph_snapshot();
        }
        debug_assert!(self.graph_generation >= prior_generation);
    }

    pub fn apply_actions(&mut self, actions: &[GraphAction]) {
        for action in actions {
            self.apply_action(action);
        }
    }

    /// Replaces the graph authority and atomically repairs interaction identities.
    pub fn replace_graph(&mut self, graph: Graph) -> NodeGraphTransition {
        debug_assert!(self.graph_generation >= 1);
        let generation = self.graph_generation.saturating_add(1);
        let snapshot = match NodeGraphSnapshot::from_graph(generation, &graph) {
            Ok(snapshot) => snapshot,
            Err(diagnostic) => {
                let transition = NodeGraphTransition::from_diagnostic(diagnostic);
                self.renderer.diagnostics = transition.diagnostics.clone();
                return transition;
            }
        };
        let transition = reduce_nodegraph(
            &mut self.interaction,
            NodeGraphMessage::ReplaceGraph { snapshot },
        );
        if transition.kind != crate::interaction::NodeGraphTransitionKind::Rejected {
            self.graph_generation = generation;
            self.graph = graph;
        }
        debug_assert!(self.graph_generation <= generation);
        transition
    }

    fn refresh_graph_snapshot(&mut self) {
        let next_generation = self.graph_generation.saturating_add(1);
        match NodeGraphSnapshot::from_graph(next_generation, &self.graph) {
            Ok(snapshot) => {
                self.graph_generation = next_generation;
                let _ = reduce_nodegraph(
                    &mut self.interaction,
                    NodeGraphMessage::ReplaceGraph { snapshot },
                );
            }
            Err(diagnostic) => {
                self.renderer.diagnostics = vec![diagnostic];
            }
        }
    }

    /// Dispatches one semantic message and retains diagnostics for renderer output.
    pub fn dispatch_semantic(&mut self, message: NodeGraphMessage) -> NodeGraphTransition {
        let transition = reduce_nodegraph(&mut self.interaction, message);
        self.renderer.diagnostics = transition.diagnostics.clone();
        transition
    }

    fn dispatch(&mut self, message: NodeGraphMessage) -> Vec<GraphAction> {
        transition_actions(self.dispatch_semantic(message))
    }
}

fn transition_actions(transition: NodeGraphTransition) -> Vec<GraphAction> {
    transition
        .intents
        .into_iter()
        .map(|intent| match intent {
            NodeGraphIntent::SelectionChanged(selected) => {
                GraphAction::SelectionChanged { selected }
            }
            NodeGraphIntent::CreateEdge(id) => GraphAction::EdgeCreated {
                source: id.source,
                target: id.target,
            },
            NodeGraphIntent::DeleteEdge(id) => GraphAction::EdgeDeleted {
                source: id.source,
                target: id.target,
            },
            NodeGraphIntent::MoveNode { node, x, y } => GraphAction::NodeMoved {
                node,
                x: CanvasX::from_scaled(x),
                y: CanvasY::from_scaled(y),
            },
            NodeGraphIntent::ActivateNode(node) => GraphAction::NodeActivated { node },
            NodeGraphIntent::Cancelled => GraphAction::WiringCancelled,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Node bounding box
// ---------------------------------------------------------------------------

/// Computed bounding box for a rendered node (in canvas coordinates).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NodeBounds {
    pub node_id: NodeId,
    pub x: CanvasX,
    pub y: CanvasY,
    pub width: u16,
    pub height: u16,
}

impl NodeBounds {
    pub fn contains(&self, point: CanvasPoint) -> bool {
        let cx = point.x.get();
        let cy = point.y.get();
        cx >= self.x.get()
            && cx < self.x.get() + self.width as i32
            && cy >= self.y.get()
            && cy < self.y.get() + self.height as i32
    }
}

/// Display cell width for one Unicode scalar value (0, 1, or 2 columns).
fn char_cell_width(ch: char) -> u16 {
    match unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0) {
        0 => 0,
        1 => 1,
        _ => 2,
    }
}

/// Cells `text` occupies on screen: a wide character takes two, so counting characters would
/// under-size a label and let it overlap the border.
fn text_width(text: &str) -> u16 {
    text.chars()
        .fold(0u16, |acc, ch| acc.saturating_add(char_cell_width(ch)))
}

/// The character drawn in each cell of `text`, with `None` for the cell a wide character covers.
///
/// A covered cell must not be written: rewriting it would make the terminal advance past the
/// wide character and shift the rest of the row.
fn cell_chars(text: &str) -> Vec<Option<char>> {
    let mut cells = Vec::with_capacity(usize::from(text_width(text)));
    for ch in text.chars() {
        match char_cell_width(ch) {
            0 => {}
            1 => cells.push(Some(ch)),
            width => {
                cells.push(Some(ch));
                cells.extend(std::iter::repeat_n(
                    None,
                    usize::from(width.saturating_sub(1)),
                ));
            }
        }
    }
    cells
}

/// Compute the bounding box for a node based on its label and port count.
pub fn node_bounds(graph: &Graph, node_id: NodeId) -> Option<NodeBounds> {
    let node = graph.node(node_id)?;

    // Width: max of label length, longest input label + longest output label + padding.
    let label_width = text_width(&node.label).saturating_add(4); // "│ Label │"
    let max_input_label = node
        .input_ports
        .iter()
        .map(|p| text_width(&p.label))
        .max()
        .unwrap_or(0);
    let max_output_label = node
        .output_ports
        .iter()
        .map(|p| text_width(&p.label))
        .max()
        .unwrap_or(0);
    // "│● label    label ●│" — marker(2) + label + gap(3) + label + marker(2) + borders(2)
    let port_row_width = max_input_label
        .saturating_add(max_output_label)
        .saturating_add(9);

    let width = label_width.max(port_row_width).max(10);

    // Height: border top + label row + max(input_ports, output_ports) port rows + border bottom.
    let port_rows = u16::try_from(node.input_ports.len().max(node.output_ports.len())).ok()?;
    let height = 3u16.saturating_add(port_rows).max(4); // minimum 4 rows
    debug_assert!(width >= 10);
    debug_assert!(height >= 4);

    Some(NodeBounds {
        node_id,
        x: CanvasX::from_scaled(node.x),
        y: CanvasY::from_scaled(node.y),
        width,
        height,
    })
}

/// Canvas-space position of a port marker.
pub fn port_canvas_position(graph: &Graph, port_id: PortId) -> Option<CanvasPoint> {
    let node_id = graph.port_owner(port_id)?;
    let bounds = node_bounds(graph, node_id)?;
    let node = graph.node(node_id)?;

    let port = graph.port(port_id)?;

    let (port_list, side_x) = match port.direction {
        PortDirection::Input => (&node.input_ports, bounds.x),
        PortDirection::Output => (
            &node.output_ports,
            bounds.x.plus(i32::from(bounds.width)).minus(1),
        ),
    };

    let port_index = port_list.iter().position(|p| p.id == port_id)?;
    let port_row = i32::try_from(port_index).ok()?;
    let port_y = bounds.y.plus(2_i32.saturating_add(port_row)); // skip top border + label row

    Some(CanvasPoint::new(side_x, port_y))
}
/// Compute bounding boxes for all nodes.
pub fn all_node_bounds(graph: &Graph) -> Vec<NodeBounds> {
    graph
        .node_ids()
        .iter()
        .filter_map(|&id| node_bounds(graph, id))
        .collect()
}

// ---------------------------------------------------------------------------
// Port position helpers
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Hit testing
// ---------------------------------------------------------------------------

/// What a canvas position hits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HitTarget {
    Node(NodeId),
    Port(PortId),
    Edge(PortId, PortId),
    Empty,
}

/// Hit-test a canvas position against nodes, ports, and edges.
pub fn hit_test(state: &NodeGraphState, point: CanvasPoint) -> HitTarget {
    let canvas_x = point.x.get();
    let canvas_y = point.y.get();
    let bounds_list = all_node_bounds(&state.graph);
    debug_assert!(bounds_list.len() <= state.graph.node_count());

    // Check ports first (they're on node edges, more specific).
    for bounds in &bounds_list {
        let Some(node) = state.graph.node(bounds.node_id) else {
            continue;
        };
        debug_assert!(bounds.width >= 10);

        // Input ports — left edge.
        for (i, port) in node.input_ports.iter().enumerate() {
            let Ok(row_offset) = i32::try_from(i) else {
                break;
            };
            let px = bounds.x.get();
            let py = bounds.y.get().saturating_add(2).saturating_add(row_offset);
            // The border cell and the drawn marker one cell inside it are both the port.
            if (canvas_x == px || canvas_x == px.saturating_add(1)) && canvas_y == py {
                return HitTarget::Port(port.id);
            }
        }

        // Output ports — right edge.
        for (i, port) in node.output_ports.iter().enumerate() {
            let Ok(row_offset) = i32::try_from(i) else {
                break;
            };
            let px = bounds
                .x
                .get()
                .saturating_add(i32::from(bounds.width))
                .saturating_sub(1);
            let py = bounds.y.get().saturating_add(2).saturating_add(row_offset);
            if (canvas_x == px || canvas_x == px.saturating_sub(1)) && canvas_y == py {
                return HitTarget::Port(port.id);
            }
        }
    }

    // Check node body.
    for bounds in &bounds_list {
        if bounds.contains(point) {
            return HitTarget::Node(bounds.node_id);
        }
    }

    // Check edges (coarse — test if point is near any edge segment).
    for edge in state.graph.edges() {
        if let (Some(src_pos), Some(tgt_pos)) = (
            port_canvas_position(&state.graph, edge.source),
            port_canvas_position(&state.graph, edge.target),
        ) && point_near_manhattan_path(
            canvas_x,
            canvas_y,
            src_pos.x.get(),
            src_pos.y.get(),
            tgt_pos.x.get(),
            tgt_pos.y.get(),
        ) {
            return HitTarget::Edge(edge.source, edge.target);
        }
    }

    HitTarget::Empty
}

/// Check if a point is within 1 cell of a Manhattan path between two points.
fn point_near_manhattan_path(px: i32, py: i32, sx: i32, sy: i32, tx: i32, ty: i32) -> bool {
    let mid_x = (sx + tx) / 2;

    // Horizontal segment from source.
    if py == sy && px >= sx.min(mid_x) && px <= sx.max(mid_x) {
        return true;
    }
    // Vertical segment.
    if px == mid_x && py >= sy.min(ty) && py <= sy.max(ty) {
        return true;
    }
    // Horizontal segment to target.
    if py == ty && px >= mid_x.min(tx) && px <= mid_x.max(tx) {
        return true;
    }

    false
}

// ---------------------------------------------------------------------------
// Input handling
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Widget
// ---------------------------------------------------------------------------

impl NodeGraphState {
    /// Converts one screen click into a generation-bound semantic message.
    pub fn handle_mouse_click(
        &mut self,
        screen_x: u16,
        screen_y: u16,
        shift: bool,
    ) -> Vec<GraphAction> {
        let area = self.renderer.area;
        if screen_x < area.x
            || screen_y < area.y
            || screen_x >= area.x.saturating_add(area.width)
            || screen_y >= area.y.saturating_add(area.height)
        {
            return Vec::new();
        }
        debug_assert!(screen_x >= area.x);
        debug_assert!(screen_y >= area.y);
        let canvas = self.renderer.viewport.screen_to_canvas(
            screen_x.saturating_sub(area.x),
            screen_y.saturating_sub(area.y),
        );
        let point = CanvasPoint::new(
            CanvasX::from_scaled(canvas.x),
            CanvasY::from_scaled(canvas.y),
        );
        let hit = hit_test(self, point);
        self.handle_hit(hit, shift, point)
    }

    /// Dispatches one adapter-validated semantic hit identity.
    pub fn handle_hit(
        &mut self,
        hit: HitTarget,
        shift: bool,
        point: CanvasPoint,
    ) -> Vec<GraphAction> {
        let generation = self.graph_generation;
        debug_assert!(generation >= 1);
        debug_assert_eq!(generation, self.graph_generation);
        match (self.interaction.session(), hit) {
            (NodeGraphSession::Wiring { .. }, HitTarget::Port(target)) => {
                let source = match self.interaction.session() {
                    NodeGraphSession::Wiring { source, .. } => source,
                    NodeGraphSession::Normal => return Vec::new(),
                };
                let graph_accepts = self.graph.validate_edge(source, target).is_ok();
                self.dispatch(NodeGraphMessage::CommitWiring {
                    target,
                    graph_accepts,
                    graph_generation: generation,
                })
            }
            (NodeGraphSession::Wiring { .. }, _) => self.dispatch(NodeGraphMessage::Cancel),
            (NodeGraphSession::Normal, HitTarget::Port(source)) => {
                self.renderer.wiring_cursor = Some(point);
                let transition = self.dispatch_semantic(NodeGraphMessage::StartWiring {
                    source,
                    graph_generation: generation,
                });
                if transition.kind == crate::interaction::NodeGraphTransitionKind::Accepted {
                    vec![GraphAction::WiringStarted { source }]
                } else {
                    Vec::new()
                }
            }
            (NodeGraphSession::Normal, HitTarget::Node(id)) => {
                self.dispatch(NodeGraphMessage::SelectNode {
                    id,
                    additive: shift,
                    graph_generation: generation,
                })
            }
            (NodeGraphSession::Normal, HitTarget::Edge(source, target)) => {
                self.dispatch(NodeGraphMessage::SelectEdge {
                    id: GraphEdgeId { source, target },
                    graph_generation: generation,
                })
            }
            (NodeGraphSession::Normal, HitTarget::Empty) => {
                self.dispatch(NodeGraphMessage::ClearSelection {
                    graph_generation: generation,
                })
            }
        }
    }

    /// Converts renderer drag facts into a bounded semantic selection or movement proposal.
    pub fn handle_mouse_drag(
        &mut self,
        screen_x: u16,
        screen_y: u16,
        dx: i32,
        dy: i32,
    ) -> Vec<GraphAction> {
        let area = self.renderer.area;
        if screen_x < area.x || screen_y < area.y {
            return Vec::new();
        }
        debug_assert!(screen_x >= area.x);
        debug_assert!(screen_y >= area.y);
        let canvas = self.renderer.viewport.screen_to_canvas(
            screen_x.saturating_sub(area.x),
            screen_y.saturating_sub(area.y),
        );
        let point = CanvasPoint::new(
            CanvasX::from_scaled(canvas.x),
            CanvasY::from_scaled(canvas.y),
        );
        if self.renderer.drag_samples.len() < 256 {
            self.renderer.drag_samples.push(point);
        }
        if self.interaction.selected().is_empty() {
            self.renderer.pointer_capture = true;
            self.renderer.mode = match self.renderer.mode {
                InteractionMode::BoxSelect {
                    start_x, start_y, ..
                } => InteractionMode::BoxSelect {
                    start_x,
                    start_y,
                    end_x: point.x,
                    end_y: point.y,
                },
                _ => InteractionMode::BoxSelect {
                    start_x: CanvasX::from_scaled(canvas.x.saturating_sub(dx)),
                    start_y: CanvasY::from_scaled(canvas.y.saturating_sub(dy)),
                    end_x: point.x,
                    end_y: point.y,
                },
            };
            Vec::new()
        } else {
            self.dispatch(NodeGraphMessage::MoveSelected {
                delta_x: dx,
                delta_y: dy,
                graph_generation: self.graph_generation,
            })
        }
    }

    /// Finalizes renderer-owned box geometry as bounded stable identity candidates.
    pub fn finish_box_select(&mut self) -> Vec<GraphAction> {
        if !self.renderer.pointer_capture {
            return Vec::new();
        }
        let InteractionMode::BoxSelect {
            start_x,
            start_y,
            end_x,
            end_y,
        } = self.renderer.mode
        else {
            return Vec::new();
        };
        let min_x = start_x.min(end_x);
        let max_x = start_x.max(end_x);
        let min_y = start_y.min(end_y);
        let max_y = start_y.max(end_y);
        debug_assert!(min_x <= max_x);
        debug_assert!(min_y <= max_y);
        let ids = all_node_bounds(&self.graph)
            .into_iter()
            .filter(|bounds| {
                bounds.x < max_x
                    && bounds.x.plus(i32::from(bounds.width)) > min_x
                    && bounds.y < max_y
                    && bounds.y.plus(i32::from(bounds.height)) > min_y
            })
            .map(|bounds| bounds.node_id)
            .take(crate::interaction::MAX_SELECTION_CANDIDATES.saturating_add(1))
            .collect();
        self.renderer.mode = InteractionMode::Normal;
        self.renderer.pointer_capture = false;
        self.renderer.drag_samples.clear();
        self.dispatch(NodeGraphMessage::SelectMany {
            ids,
            graph_generation: self.graph_generation,
        })
    }

    /// Normalizes one logical key into a generation-bound semantic message.
    pub fn handle_key(&mut self, key: &str, shift: bool) -> Vec<GraphAction> {
        let generation = self.graph_generation;
        debug_assert!(generation >= 1);
        debug_assert_eq!(generation, self.graph_generation);
        let message = match key {
            "Escape" | "Esc" => Some(NodeGraphMessage::Cancel),
            "Delete" | "Backspace" => Some(NodeGraphMessage::DeleteSelectedEdge {
                graph_generation: generation,
            }),
            "Tab" => Some(NodeGraphMessage::TraverseNext {
                extend_selection: shift,
                graph_generation: generation,
            }),
            " " | "Space" => Some(NodeGraphMessage::Activate {
                graph_generation: generation,
            }),
            "Enter" | "Return" => match self.interaction.session() {
                NodeGraphSession::Wiring { source, .. } => {
                    self.interaction
                        .focused_port()
                        .map(|target| NodeGraphMessage::CommitWiring {
                            target,
                            graph_accepts: self.graph.validate_edge(source, target).is_ok(),
                            graph_generation: generation,
                        })
                }
                NodeGraphSession::Normal => self.interaction.focused().and_then(|node| {
                    self.graph
                        .node(node)
                        .and_then(|node| node.output_ports.first())
                        .map(|port| NodeGraphMessage::StartWiring {
                            source: port.id,
                            graph_generation: generation,
                        })
                }),
            },
            "Up" => Some(NodeGraphMessage::MoveSelected {
                delta_x: 0,
                delta_y: -1,
                graph_generation: generation,
            }),
            "Down" => Some(NodeGraphMessage::MoveSelected {
                delta_x: 0,
                delta_y: 1,
                graph_generation: generation,
            }),
            "Left" => Some(NodeGraphMessage::MoveSelected {
                delta_x: -1,
                delta_y: 0,
                graph_generation: generation,
            }),
            "Right" => Some(NodeGraphMessage::MoveSelected {
                delta_x: 1,
                delta_y: 0,
                graph_generation: generation,
            }),
            _ => None,
        };
        let Some(message) = message else {
            return Vec::new();
        };
        let wiring_source = wiring_source_of(&message);
        let mut actions = self.dispatch(message);
        if let Some(source) = wiring_source
            && matches!(self.interaction.session(), NodeGraphSession::Wiring { .. })
        {
            actions.push(GraphAction::WiringStarted { source });
        }
        actions
    }
}

fn wiring_source_of(message: &NodeGraphMessage) -> Option<PortId> {
    match message {
        NodeGraphMessage::StartWiring { source, .. } => Some(*source),
        NodeGraphMessage::SelectNode { .. }
        | NodeGraphMessage::SelectMany { .. }
        | NodeGraphMessage::ClearSelection { .. }
        | NodeGraphMessage::FocusNode { .. }
        | NodeGraphMessage::SelectEdge { .. }
        | NodeGraphMessage::FocusPort { .. }
        | NodeGraphMessage::CommitWiring { .. }
        | NodeGraphMessage::Cancel
        | NodeGraphMessage::TraverseNext { .. }
        | NodeGraphMessage::Activate { .. }
        | NodeGraphMessage::DeleteSelectedEdge { .. }
        | NodeGraphMessage::MoveSelected { .. }
        | NodeGraphMessage::ReplaceGraph { .. }
        | NodeGraphMessage::ProposalResult { .. } => None,
    }
}

/// Configuration for the node graph widget.
pub struct NodeGraphWidget {
    /// Custom type-tag → color mapping. Falls back to default palette.
    pub type_color_fn: Option<TypeColorFn>,
    /// Base style for node borders.
    pub node_style: Style,
    /// Style for selected node borders.
    pub selected_style: Style,
    /// Style for edge lines.
    pub edge_style: Style,
}

impl Default for NodeGraphWidget {
    fn default() -> Self {
        Self {
            type_color_fn: None,
            node_style: Style::new().fg(Color::White),
            selected_style: Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            edge_style: Style::new().fg(Color::DarkGray),
        }
    }
}

impl NodeGraphWidget {
    fn type_color(&self, type_tag: &str) -> Color {
        match &self.type_color_fn {
            Some(f) => f(type_tag),
            None => default_type_color(type_tag),
        }
    }
}

impl StatefulWidget for NodeGraphWidget {
    type State = NodeGraphState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        // Nothing to draw, and the canvas viewport must keep a positive size.
        if area.width == 0 || area.height == 0 {
            return;
        }
        debug_assert!(area.width > 0);
        debug_assert!(area.height > 0);
        // The host reports geometry through `set_viewport`; this pass only reads.
        let projection = project_nodegraph(&state.interaction);

        for edge in state.graph.edges() {
            let src_pos = port_canvas_position(&state.graph, edge.source);
            let tgt_pos = port_canvas_position(&state.graph, edge.target);
            if let (Some(src), Some(tgt)) = (src_pos, tgt_pos) {
                let color = state
                    .graph
                    .port(edge.source)
                    .map(|port| self.type_color(&port.type_tag))
                    .unwrap_or(Color::DarkGray);
                let identity = GraphEdgeId {
                    source: edge.source,
                    target: edge.target,
                };
                let style = if projection.selected_edge == Some(identity) {
                    Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                } else {
                    Style::new().fg(color)
                };
                render_manhattan_edge(
                    buf,
                    &state.renderer.viewport,
                    area,
                    EdgeCoords {
                        sx: src.x.get(),
                        sy: src.y.get(),
                        tx: tgt.x.get(),
                        ty: tgt.y.get(),
                    },
                    style,
                );
            }
        }

        if let Some(wiring) = projection.wiring
            && let Some(src) = port_canvas_position(&state.graph, wiring.source)
            && let Some(cursor) = state.renderer.wiring_cursor
        {
            render_manhattan_edge(
                buf,
                &state.renderer.viewport,
                area,
                EdgeCoords {
                    sx: src.x.get(),
                    sy: src.y.get(),
                    tx: cursor.x.get(),
                    ty: cursor.y.get(),
                },
                Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            );
        }

        if let InteractionMode::BoxSelect {
            start_x,
            start_y,
            end_x,
            end_y,
        } = state.renderer.mode
        {
            render_box_select(
                buf,
                &state.renderer.viewport,
                area,
                start_x.get(),
                start_y.get(),
                end_x.get(),
                end_y.get(),
            );
        }

        for bounds in &state.renderer.bounds_cache {
            let screen_tl = state
                .renderer
                .viewport
                .canvas_to_screen(Position::new(bounds.x.get(), bounds.y.get()));
            let screen_br = state.renderer.viewport.canvas_to_screen(Position::new(
                bounds.x.get() + bounds.width as i32 - 1,
                bounds.y.get() + bounds.height as i32 - 1,
            ));
            if screen_tl.is_none() && screen_br.is_none() {
                let visible = state.renderer.viewport.visible_canvas_size();
                let viewport_x = state.renderer.viewport.offset_x;
                let viewport_y = state.renderer.viewport.offset_y;
                let bounds_x2 = bounds.x.get() + bounds.width as i32;
                let bounds_y2 = bounds.y.get() + bounds.height as i32;
                if bounds_x2 <= viewport_x
                    || bounds.x.get() >= viewport_x + visible.0 as i32
                    || bounds_y2 <= viewport_y
                    || bounds.y.get() >= viewport_y + visible.1 as i32
                {
                    continue;
                }
            }
            let border_style = if state.interaction.selected().contains(&bounds.node_id) {
                self.selected_style
            } else {
                self.node_style
            };
            let context = NodeRenderContext {
                border_style,
                widget: &self,
            };
            render_node(
                buf,
                &state.renderer.viewport,
                area,
                &state.graph,
                bounds,
                &context,
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Rendering helpers
// ---------------------------------------------------------------------------

/// Write a char to a screen position if it's within the area.
fn put_char(buf: &mut Buffer, area: Rect, sx: u16, sy: u16, ch: char, style: Style) {
    if sx < area.width
        && sy < area.height
        && let (Some(ax), Some(ay)) = (area.x.checked_add(sx), area.y.checked_add(sy))
    {
        buf[(ax, ay)].set_char(ch).set_style(style);
    }
}

/// Rendering context for node display.
struct NodeRenderContext<'a> {
    border_style: Style,
    widget: &'a NodeGraphWidget,
}

/// Render a single node.
fn render_node(
    buf: &mut Buffer,
    viewport: &Viewport,
    area: Rect,
    graph: &Graph,
    bounds: &NodeBounds,
    context: &NodeRenderContext,
) {
    let node = match graph.node(bounds.node_id) {
        Some(n) => n,
        None => return,
    };

    let w = bounds.width;
    let h = bounds.height;
    if w < 2 || h < 2 {
        return;
    }
    debug_assert!(w >= 2);
    debug_assert!(h >= 2);
    let max_x = w.saturating_sub(1);
    let max_y = h.saturating_sub(1);
    let label_cells = cell_chars(&node.label);

    // Render each cell of the node box.
    for dy in 0..h {
        for dx in 0..w {
            let canvas_pos = Position::new(
                bounds.x.get() + i32::from(dx),
                bounds.y.get() + i32::from(dy),
            );
            let screen = viewport.canvas_to_screen(canvas_pos);
            let Some((sx, sy)) = screen else {
                continue;
            };

            let mut style = context.border_style;

            let painted = if dy == 0 {
                // Top border.
                Some(if dx == 0 {
                    '┌'
                } else if dx == max_x {
                    '┐'
                } else {
                    '─'
                })
            } else if dy == max_y {
                // Bottom border.
                Some(if dx == 0 {
                    '└'
                } else if dx == max_x {
                    '┘'
                } else {
                    '─'
                })
            } else if dx == 0 || dx == max_x {
                // Side borders.
                Some('│')
            } else if dy == 1 {
                // Label row, laid out in cells: a wide character owns the cell it covers too.
                let label_start = 2u16;
                if dx < label_start {
                    Some(' ')
                } else {
                    match label_cells.get(usize::from(dx.saturating_sub(label_start))) {
                        Some(Some(ch)) => {
                            style = context.border_style.add_modifier(Modifier::BOLD);
                            Some(*ch)
                        }
                        // The cell a wide character covers: leave it alone.
                        Some(None) => None,
                        None => Some(' '),
                    }
                }
            } else {
                // Port rows start right below the label row, matching `node_bounds`,
                // `port_canvas_position` and `hit_test` (port `i` is on row `2 + i`).
                let port_row = usize::from(dy).saturating_sub(2);
                render_port_cell(node, port_row, dx, w, context.widget, &mut style)
            };

            if let Some(ch) = painted {
                put_char(buf, area, sx, sy, ch, style);
            }
        }
    }
}

/// Render a single cell in the port area of a node.
fn render_port_cell(
    node: &crate::model::Node,
    port_row: usize,
    dx: u16,
    w: u16,
    widget: &NodeGraphWidget,
    style: &mut Style,
) -> Option<char> {
    debug_assert!(w >= 3);
    debug_assert!(dx < w);
    let in_port = node.input_ports.get(port_row);
    let out_port = node.output_ports.get(port_row);

    // Left port marker.
    if dx == 1 {
        if let Some(p) = in_port {
            *style = Style::new().fg(widget.type_color(&p.type_tag));
            return Some('●');
        }
        return Some(' ');
    }

    // Input label.
    if let Some(p) = in_port {
        let label_start = 2u16;
        let cells = cell_chars(&p.label);
        let label_end = label_start.saturating_add(text_width(&p.label));
        if dx >= label_start && dx < label_end {
            return cells
                .get(usize::from(dx.saturating_sub(label_start)))
                .copied()
                .flatten();
        }
    }

    // Right port marker.
    let right_marker_x = w.saturating_sub(2);
    if dx == right_marker_x {
        if let Some(p) = out_port {
            *style = Style::new().fg(widget.type_color(&p.type_tag));
            return Some('●');
        }
        return Some(' ');
    }

    // Output label (right-aligned before marker).
    if let Some(p) = out_port {
        let cells = cell_chars(&p.label);
        let label_len = text_width(&p.label);
        let label_end = w.saturating_sub(3);
        let label_start = label_end.saturating_sub(label_len);
        if dx >= label_start && dx < label_end {
            return cells
                .get(usize::from(dx.saturating_sub(label_start)))
                .copied()
                .flatten();
        }
    }

    Some(' ')
}

/// Edge coordinates for Manhattan routing.
struct EdgeCoords {
    sx: i32,
    sy: i32,
    tx: i32,
    ty: i32,
}

/// Render a Manhattan-routed edge between two canvas points.
fn render_manhattan_edge(
    buf: &mut Buffer,
    viewport: &Viewport,
    area: Rect,
    coords: EdgeCoords,
    style: Style,
) {
    debug_assert!(area.width > 0);
    let mid_x = (coords.sx + coords.tx) / 2;

    // Horizontal from source to mid.
    let (hx_start, hx_end) = if coords.sx <= mid_x {
        (coords.sx + 1, mid_x)
    } else {
        (mid_x, coords.sx - 1)
    };
    for x in hx_start..=hx_end {
        if let Some((scr_x, scr_y)) = viewport.canvas_to_screen(Position::new(x, coords.sy)) {
            put_char(buf, area, scr_x, scr_y, '─', style);
        }
    }

    // Vertical from sy to ty at mid_x.
    let (vy_start, vy_end) = if coords.sy <= coords.ty {
        (coords.sy, coords.ty)
    } else {
        (coords.ty, coords.sy)
    };
    debug_assert!(vy_start <= vy_end);
    for y in vy_start..=vy_end {
        if let Some((scr_x, scr_y)) = viewport.canvas_to_screen(Position::new(mid_x, y)) {
            put_char(buf, area, scr_x, scr_y, '│', style);
        }
    }

    // Horizontal from mid to target.
    let (hx_start, hx_end) = if mid_x <= coords.tx {
        (mid_x, coords.tx - 1)
    } else {
        (coords.tx + 1, mid_x)
    };
    for x in hx_start..=hx_end {
        if let Some((scr_x, scr_y)) = viewport.canvas_to_screen(Position::new(x, coords.ty)) {
            put_char(buf, area, scr_x, scr_y, '─', style);
        }
    }

    // Corner characters.
    if coords.sy != coords.ty {
        let corner1 = if coords.sy < coords.ty { '┐' } else { '┘' };
        let corner2 = if coords.sy < coords.ty { '└' } else { '┌' };

        if let Some((scr_x, scr_y)) = viewport.canvas_to_screen(Position::new(mid_x, coords.sy)) {
            put_char(buf, area, scr_x, scr_y, corner1, style);
        }
        if let Some((scr_x, scr_y)) = viewport.canvas_to_screen(Position::new(mid_x, coords.ty)) {
            put_char(buf, area, scr_x, scr_y, corner2, style);
        }
    }
}

/// Render a box-selection rectangle.
fn render_box_select(
    buf: &mut Buffer,
    viewport: &Viewport,
    area: Rect,
    x1: i32,
    y1: i32,
    x2: i32,
    y2: i32,
) {
    let min_x = x1.min(x2);
    let max_x = x1.max(x2);
    let min_y = y1.min(y2);
    let max_y = y1.max(y2);
    debug_assert!(min_x <= max_x);
    debug_assert!(min_y <= max_y);

    let style = Style::new().fg(Color::Blue).add_modifier(Modifier::DIM);

    // Top and bottom edges.
    for x in min_x..=max_x {
        if let Some((sx, sy)) = viewport.canvas_to_screen(Position::new(x, min_y)) {
            put_char(buf, area, sx, sy, '─', style);
        }
        if let Some((sx, sy)) = viewport.canvas_to_screen(Position::new(x, max_y)) {
            put_char(buf, area, sx, sy, '─', style);
        }
    }
    // Left and right edges.
    for y in min_y..=max_y {
        if let Some((sx, sy)) = viewport.canvas_to_screen(Position::new(min_x, y)) {
            put_char(buf, area, sx, sy, '│', style);
        }
        if let Some((sx, sy)) = viewport.canvas_to_screen(Position::new(max_x, y)) {
            put_char(buf, area, sx, sy, '│', style);
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::PortSpec;

    fn sp(label: &str) -> PortSpec {
        PortSpec::new(label, "string")
    }

    fn make_state() -> NodeGraphState {
        let mut g = Graph::new();
        let a = g.add_node("Transform", &[sp("data")], &[sp("result"), sp("error")]);
        let b = g.add_node("Output", &[sp("input")], &[]);

        // Position them for testing.
        g.node_mut(a).unwrap().x = 0;
        g.node_mut(a).unwrap().y = 0;
        g.node_mut(b).unwrap().x = 30;
        g.node_mut(b).unwrap().y = 0;

        NodeGraphState::new(g, 80, 24)
    }

    #[test]
    fn node_bounds_calculation() {
        let state = make_state();
        let ids = state.graph.node_ids();
        for &id in &ids {
            let b = node_bounds(&state.graph, id);
            assert!(b.is_some());
            let b = b.unwrap();
            assert!(b.width >= 10);
            assert!(b.height >= 4);
        }
    }

    #[test]
    fn node_bounds_width_scales_with_label() {
        let mut g = Graph::new();
        let short = g.add_node("A", &[], &[]);
        let long = g.add_node("Very Long Node Name Here", &[], &[]);

        let bs = node_bounds(&g, short).unwrap();
        let bl = node_bounds(&g, long).unwrap();
        assert!(bl.width > bs.width);
    }

    #[test]
    fn viewport_culling_offscreen() {
        let mut state = make_state();
        // Move viewport far away.
        state.renderer.viewport.offset_x = 1000;
        state.renderer.viewport.offset_y = 1000;

        // Nodes at (0,0) and (30,0) should be off-screen.
        let ids = state.graph.node_ids();
        for &id in &ids {
            let b = node_bounds(&state.graph, id).unwrap();
            let tl = state
                .renderer
                .viewport
                .canvas_to_screen(Position::new(b.x.get(), b.y.get()));
            assert!(tl.is_none());
        }
    }

    #[test]
    fn hit_test_node() {
        let state = make_state();
        let ids = state.graph.node_ids();
        let first_id = ids[0];
        let b = node_bounds(&state.graph, first_id).unwrap();

        // Hit inside the node body.
        let hit = hit_test(&state, CanvasPoint::new(b.x.plus(2), b.y.plus(1)));
        assert!(matches!(hit, HitTarget::Node(id) if id == first_id));
    }

    #[test]
    fn hit_test_empty() {
        let state = make_state();
        let hit = hit_test(
            &state,
            CanvasPoint::new(CanvasX::from_scaled(500), CanvasY::from_scaled(500)),
        );
        assert_eq!(hit, HitTarget::Empty);
    }

    #[test]
    fn hit_test_port() {
        let state = make_state();
        let ids = state.graph.node_ids();
        let first_node = state.graph.node(ids[0]).unwrap();
        let input_port = &first_node.input_ports[0];

        let b = node_bounds(&state.graph, ids[0]).unwrap();
        // Input port is on the left edge, row = y + 2.
        let hit = hit_test(&state, CanvasPoint::new(b.x, b.y.plus(2)));
        assert!(matches!(hit, HitTarget::Port(pid) if pid == input_port.id));
    }

    fn rendered_rows(state: &mut NodeGraphState) -> Vec<String> {
        let area = Rect::new(0, 0, 80, 24);
        let mut buffer = Buffer::empty(area);
        NodeGraphWidget::default().render(area, &mut buffer, state);
        (0..area.height)
            .map(|y| {
                (0..area.width)
                    .map(|x| buffer[(x, y)].symbol().to_string())
                    .collect::<String>()
            })
            .collect()
    }

    #[test]
    fn every_port_is_drawn_on_the_row_where_it_is_hit() {
        let mut state = make_state();
        let rows = rendered_rows(&mut state);
        for label in ["data", "result", "error", "input"] {
            assert!(
                rows.iter().any(|row| row.contains(label)),
                "port `{label}` was never drawn:\n{}",
                rows[..8].join("\n")
            );
        }

        let ids = state.graph.node_ids();
        let node = state.graph.node(ids[0]).unwrap().clone();
        let bounds = node_bounds(&state.graph, ids[0]).unwrap();
        for (index, port) in node.output_ports.iter().enumerate() {
            let row = bounds.y.get() + 2 + index as i32;
            assert!(
                rows[row as usize].contains(&port.label),
                "`{}` is not drawn on its hit row {row}:\n{}",
                port.label,
                rows[..8].join("\n")
            );
            // The visible marker, one cell inside the border, hits the same port.
            let marker = CanvasPoint::new(
                bounds.x.plus(bounds.width as i32 - 2),
                bounds.y.plus(2 + index as i32),
            );
            assert_eq!(hit_test(&state, marker), HitTarget::Port(port.id));
        }
    }

    #[test]
    fn click_selects_node() {
        let mut state = make_state();
        state.set_viewport(Rect::new(0, 0, 80, 24));
        let ids = state.graph.node_ids();
        let first_id = ids[0];
        let b = node_bounds(&state.graph, first_id).unwrap();

        // Simulate click at node center (screen coords = canvas coords when offset=0).
        let actions =
            state.handle_mouse_click((b.x.get() + 2) as u16, (b.y.get() + 1) as u16, false);

        assert!(!actions.is_empty());
        assert!(state.interaction.selected().contains(&first_id));
    }

    #[test]
    fn click_empty_clears_selection() {
        let mut state = make_state();
        state.set_viewport(Rect::new(0, 0, 80, 24));
        let ids = state.graph.node_ids();
        let _ = state.dispatch(NodeGraphMessage::SelectNode {
            id: ids[0],
            additive: false,
            graph_generation: state.graph_generation,
        });

        let actions = state.handle_mouse_click(70, 20, false);
        assert!(state.interaction.selected().is_empty());
        assert!(actions.iter().any(
            |a| matches!(a, GraphAction::SelectionChanged { selected } if selected.is_empty())
        ));
    }

    #[test]
    fn arrow_key_nudge() {
        let mut state = make_state();
        let ids = state.graph.node_ids();
        let id = ids[0];
        let _ = state.dispatch(NodeGraphMessage::SelectNode {
            id,
            additive: false,
            graph_generation: state.graph_generation,
        });

        let orig_x = state.graph.node(id).unwrap().x;
        let actions = state.handle_key("Right", false);
        state.apply_actions(&actions);

        assert_eq!(state.graph.node(id).unwrap().x, orig_x + 1);
        assert!(
            actions
                .iter()
                .any(|a| matches!(a, GraphAction::NodeMoved { .. }))
        );
    }

    #[test]
    fn escape_cancels_wiring() {
        let mut state = make_state();
        let ids = state.graph.node_ids();
        let node = state.graph.node(ids[0]).unwrap();
        let out_port = node.output_ports[0].id;

        let _ = state.dispatch(NodeGraphMessage::StartWiring {
            source: out_port,
            graph_generation: state.graph_generation,
        });

        let actions = state.handle_key("Escape", false);
        assert!(matches!(
            state.interaction.session(),
            NodeGraphSession::Normal
        ));
        assert!(
            actions
                .iter()
                .any(|a| matches!(a, GraphAction::WiringCancelled))
        );
    }

    #[test]
    fn tab_cycles_focus() {
        let mut state = make_state();
        state.set_viewport(Rect::new(0, 0, 80, 24));

        let _actions1 = state.handle_key("Tab", false);
        let first_focus = state.interaction.focused();
        assert!(first_focus.is_some());

        let _actions2 = state.handle_key("Tab", false);
        let second_focus = state.interaction.focused();
        assert!(second_focus.is_some());
        assert_ne!(first_focus, second_focus);
    }

    #[test]
    fn keyboard_wiring_flow() {
        let mut state = make_state();
        state.set_viewport(Rect::new(0, 0, 80, 24));

        // Focus the node that has output ports ("Transform").
        let src_node = state
            .graph
            .nodes()
            .find(|n| !n.output_ports.is_empty())
            .unwrap()
            .id;
        let _ = state.dispatch(NodeGraphMessage::FocusNode {
            id: src_node,
            graph_generation: state.graph_generation,
        });

        // Enter starts wiring from first output port.
        let actions = state.handle_key("Enter", false);
        assert!(
            actions
                .iter()
                .any(|a| matches!(a, GraphAction::WiringStarted { .. }))
        );
        assert!(matches!(
            state.interaction.session(),
            NodeGraphSession::Wiring { .. }
        ));

        // Tab cycles to a compatible target port.
        state.handle_key("Tab", false);
        assert!(state.interaction.focused_port().is_some());

        // Enter completes the wire.
        let actions = state.handle_key("Enter", false);
        state.apply_actions(&actions);
        assert!(matches!(
            state.interaction.session(),
            NodeGraphSession::Normal
        ));
        // Edge should have been created (same type "string").
        assert!(
            actions
                .iter()
                .any(|a| matches!(a, GraphAction::EdgeCreated { .. }))
        );
    }

    // r[verify nodegraph_interaction.renderer_state.scenario]
    #[test]
    fn rendering_updates_only_disposable_renderer_state() {
        let mut state = make_state();
        let interaction_before = state.interaction.clone();
        let graph_before = state
            .graph
            .nodes()
            .map(|node| (node.id, node.x, node.y))
            .collect::<Vec<_>>();
        let edges_before = state.graph.edges().to_vec();
        let area = Rect::new(0, 0, 80, 24);
        let mut buffer = Buffer::empty(area);
        NodeGraphWidget::default().render(area, &mut buffer, &mut state);
        assert_eq!(state.interaction, interaction_before);
        assert_eq!(
            state
                .graph
                .nodes()
                .map(|node| (node.id, node.x, node.y))
                .collect::<Vec<_>>(),
            graph_before
        );
        assert_eq!(state.graph.edges(), edges_before);
        assert_eq!(state.renderer.area, area);
        assert!(!state.renderer.bounds_cache.is_empty());
    }

    #[test]
    fn rendering_into_an_empty_area_draws_nothing_and_keeps_the_viewport() {
        for area in [
            Rect::new(0, 0, 80, 0),
            Rect::new(0, 0, 0, 24),
            Rect::new(0, 0, 0, 0),
        ] {
            let mut state = make_state();
            let area_before = state.renderer.area;
            let mut buffer = Buffer::empty(Rect::new(0, 0, 80, 24));
            let blank = buffer.clone();

            NodeGraphWidget::default().render(area, &mut buffer, &mut state);

            assert_eq!(buffer, blank);
            assert_eq!(state.renderer.area, area_before);
        }
    }

    #[test]
    fn rendering_multibyte_port_labels_sizes_by_characters_and_does_not_panic() {
        let mut graph = Graph::new();
        let node = graph.add_node("Nœud", &[sp("é"), sp("x")], &[sp("sortie"), sp("ü")]);
        let bounds = node_bounds(&graph, node).unwrap();
        let mut state = NodeGraphState::new(graph, 80, 24);
        let area = Rect::new(0, 0, 80, 24);
        let mut buffer = Buffer::empty(area);

        NodeGraphWidget::default().render(area, &mut buffer, &mut state);

        let text: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
        assert!(text.contains('é'));
        // Marker(2) + "é"(1) + gap(3) + "sortie"(6) + marker(2) + borders(2).
        assert_eq!(bounds.width, 16);
    }

    // r[verify nodegraph_interaction.adapter.scenario]
    #[test]
    fn adapter_fails_closed_for_outside_stale_unknown_missing_capture_and_cancel() {
        let mut state = make_state();
        state.set_viewport(Rect::new(10, 10, 20, 10));
        let before = state.interaction.clone();
        assert!(state.handle_mouse_click(0, 0, false).is_empty());
        assert_eq!(state.interaction, before);

        let _ = state.handle_hit(
            HitTarget::Node(NodeId(999)),
            false,
            CanvasPoint::new(CanvasX::from_scaled(0), CanvasY::from_scaled(0)),
        );
        assert_eq!(
            state.renderer.diagnostics[0].code,
            crate::interaction::NodeGraphDiagnosticCode::UnknownNode
        );
        assert_eq!(state.interaction, before);

        let stale = state.dispatch_semantic(NodeGraphMessage::FocusNode {
            id: NodeId(0),
            graph_generation: 0,
        });
        assert_eq!(
            stale.diagnostics[0].code,
            crate::interaction::NodeGraphDiagnosticCode::StaleGeneration
        );
        assert_eq!(state.interaction, before);

        state.renderer.mode = InteractionMode::BoxSelect {
            start_x: CanvasX::from_scaled(0),
            start_y: CanvasY::from_scaled(0),
            end_x: CanvasX::from_scaled(1),
            end_y: CanvasY::from_scaled(1),
        };
        state.renderer.pointer_capture = false;
        assert!(state.finish_box_select().is_empty());
        assert_eq!(state.interaction, before);

        let source = state.graph.node(NodeId(0)).unwrap().output_ports[0].id;
        let _ = state.dispatch_semantic(NodeGraphMessage::StartWiring {
            source,
            graph_generation: state.graph_generation,
        });
        let actions = state.handle_key("Escape", false);
        assert_eq!(actions, vec![GraphAction::WiringCancelled]);
        assert_eq!(state.interaction.session(), NodeGraphSession::Normal);
    }

    #[test]
    fn oversized_graph_replacement_preserves_graph_generation_and_interaction() {
        let mut state = make_state();
        let generation = state.graph_generation;
        let interaction = state.interaction.clone();
        let graph_count = state.graph.node_count();
        let mut oversized = Graph::new();
        for index in 0..=crate::interaction::MAX_INTERACTION_NODES {
            let _ = oversized.add_node(format!("node-{index}"), &[], &[]);
        }
        let transition = state.replace_graph(oversized);
        assert_eq!(
            transition.kind,
            crate::interaction::NodeGraphTransitionKind::Rejected
        );
        assert_eq!(
            transition.diagnostics[0].code,
            crate::interaction::NodeGraphDiagnosticCode::SnapshotTooLarge
        );
        assert_eq!(state.graph_generation, generation);
        assert_eq!(state.graph.node_count(), graph_count);
        assert_eq!(state.interaction, interaction);
    }

    #[test]
    fn delete_removes_selected_edge() {
        let mut state = make_state();

        // Find the node with output ports ("Transform") and the one with input ports ("Output").
        let src_node = state
            .graph
            .nodes()
            .find(|n| !n.output_ports.is_empty())
            .unwrap()
            .id;
        let tgt_node = state
            .graph
            .nodes()
            .find(|n| n.id != src_node && !n.input_ports.is_empty())
            .unwrap()
            .id;

        // Create an edge.
        let src = state.graph.node(src_node).unwrap().output_ports[0].id;
        let tgt = state.graph.node(tgt_node).unwrap().input_ports[0].id;
        state.graph.add_edge(src, tgt).unwrap();
        state.refresh_graph_snapshot();
        assert_eq!(state.graph.edge_count(), 1);

        // Select and delete it.
        let _ = state.dispatch(NodeGraphMessage::SelectEdge {
            id: GraphEdgeId {
                source: src,
                target: tgt,
            },
            graph_generation: state.graph_generation,
        });
        let actions = state.handle_key("Delete", false);
        state.apply_actions(&actions);
        assert_eq!(state.graph.edge_count(), 0);
        assert!(
            actions
                .iter()
                .any(|a| matches!(a, GraphAction::EdgeDeleted { .. }))
        );
    }

    #[test]
    fn new_with_oversized_graph_fails_closed_without_panicking() {
        let mut graph = Graph::new();
        for idx in 0..=crate::interaction::MAX_INTERACTION_NODES {
            graph.add_node(format!("N{idx}"), &[], &[]);
        }
        let state = NodeGraphState::new(graph, 80, 24);
        assert_eq!(state.graph_generation(), 1);
        assert_eq!(state.renderer.diagnostics.len(), 1);
        assert_eq!(
            state.renderer.diagnostics[0].code,
            crate::interaction::NodeGraphDiagnosticCode::SnapshotTooLarge
        );
    }
}

#[cfg(test)]
mod wide_label_tests {
    use super::*;
    use crate::model::PortSpec;

    fn wide_state() -> NodeGraphState {
        let mut graph = Graph::new();
        let id = graph.add_node("中文节点标题", &[PortSpec::new("中", "string")], &[]);
        graph.node_mut(id).unwrap().x = 0;
        graph.node_mut(id).unwrap().y = 0;
        NodeGraphState::new(graph, 40, 10)
    }

    #[test]
    fn a_wide_label_widens_its_node_to_its_display_width() {
        let state = wide_state();
        let id = state.graph.node_ids()[0];
        let bounds = node_bounds(&state.graph, id).expect("bounds");

        // Six wide characters are twelve cells, so the label row needs 12 + 4 cells, not 6 + 4.
        assert!(bounds.width >= 16, "width {}", bounds.width);
    }

    #[test]
    fn a_wide_label_paints_each_character_once_in_its_own_columns() {
        let mut state = wide_state();
        let area = Rect::new(0, 0, 40, 10);
        let mut buffer = Buffer::filled(area, ratatui::buffer::Cell::new("·"));
        NodeGraphWidget::default().render(area, &mut buffer, &mut state);

        // Label row is row 1, starting two cells inside the border.
        assert_eq!(buffer[(2, 1)].symbol(), "中");
        assert_eq!(buffer[(4, 1)].symbol(), "文");
        // The cell the wide character covers keeps whatever was behind it: writing a blank there
        // makes the terminal advance three columns for two characters.
        assert_eq!(
            buffer[(3, 1)].symbol(),
            "·",
            "covered cell must not be rewritten"
        );
    }
}

#[cfg(test)]
mod render_purity {
    use super::*;

    fn graph_state() -> NodeGraphState {
        let mut graph = Graph::new();
        let _ = graph.add_node("Alpha", &[], &[]);
        NodeGraphState::new(graph, 80, 24)
    }

    #[test]
    fn rendering_does_not_mutate_nodegraph_state() {
        let mut state = graph_state();
        state.set_viewport(Rect::new(0, 0, 80, 24));
        let before = (
            state.renderer.area,
            state.renderer.viewport.width,
            state.renderer.viewport.height,
            state.renderer.bounds_cache.clone(),
            state.interaction.selected().clone(),
            state.interaction.selected_edge(),
        );

        for (width, height) in [(80u16, 24u16), (40, 12)] {
            let area = Rect::new(0, 0, width, height);
            let mut buffer = Buffer::empty(area);
            ratatui::widgets::StatefulWidget::render(
                NodeGraphWidget::default(),
                area,
                &mut buffer,
                &mut state,
            );
        }

        assert_eq!(
            (
                state.renderer.area,
                state.renderer.viewport.width,
                state.renderer.viewport.height,
                state.renderer.bounds_cache.clone(),
                state.interaction.selected().clone(),
                state.interaction.selected_edge(),
            ),
            before,
            "rendering wrote node graph state"
        );
    }
}
