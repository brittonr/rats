//! Node-based graph editor widget for ratatui.
//!
//! Provides a directed graph data model with typed ports, a ratatui
//! `StatefulWidget` for rendering nodes and edges on an infinite canvas,
//! interaction handlers for selection/dragging/wiring, and a Sugiyama-style
//! auto-layout engine.
//!
//! # Architecture
//!
//! - [`model`] — Pure graph data and authoritative topology validation.
//! - [`interaction`] — Pure generation-bound semantic state, reducer, intents,
//!   diagnostics, and traversal projection. It has no Ratatui dependency.
//! - [`view`] — Renderer geometry, hit adapters, the staged `NodeGraphState`
//!   compatibility shell, and `NodeGraphWidget`. Graph-changing actions remain
//!   caller proposals.
//! - [`layout`] — `auto_layout()` positions nodes using a layered algorithm
//!   with configurable direction, spacing, and snap-to-grid.
//!
//! Graph topology remains authoritative in [`model`]. Semantic interaction is
//! authoritative in [`interaction`]. Rendering owns only disposable geometry.
//! The deferred evaluation in `docs/scene-intent-evaluation.md` identified
//! Manhattan paint/hit geometry as a possible immutable projection, but did not
//! add a shared scene API. Geometry should first be reused locally rather than
//! creating another mutable graph model.
//!
//! # Quick start
//!
//! ```rust,no_run
//! use rat_nodegraph::model::{Graph, PortSpec};
//! use rat_nodegraph::layout::{auto_layout, LayoutConfig};
//! use rat_nodegraph::view::{NodeGraphState, NodeGraphWidget};
//!
//! let mut graph = Graph::new();
//! let a = graph.add_node("Source", &[], &[PortSpec::new("out", "string")]);
//! let b = graph.add_node("Sink", &[PortSpec::new("in", "string")], &[]);
//!
//! let src = graph.node(a).unwrap().output_ports[0].id;
//! let tgt = graph.node(b).unwrap().input_ports[0].id;
//! graph.add_edge(src, tgt).unwrap();
//!
//! auto_layout(&mut graph, &LayoutConfig::default());
//!
//! let mut state = NodeGraphState::new(graph, 80, 24);
//! // In your ratatui render loop:
//! // frame.render_stateful_widget(NodeGraphWidget::default(), area, &mut state);
//! ```

pub mod interaction;
pub mod layout;
pub mod model;
pub mod view;
