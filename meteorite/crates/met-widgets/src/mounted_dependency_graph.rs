//! Closed mounted-browser fixture for the production dependency graph.
//!
//! The fixture supplies declared DAG cohorts, diagnostics scenarios and a
//! caller-owned selection. Intents are recorded, never auto-applied; the
//! "accept" control is the explicit caller commit and stale generations are
//! rejected before a node identity can be reused.

use dioxus::prelude::*;
use met_widgets::DependencyGraph;
use met_widgets::DependencyInput;
use met_widgets::DependencyIntent;
use met_widgets::DependencyLayoutMode;
use met_widgets::DependencyLimits;
use met_widgets::DependencyNode;
use met_widgets::TopologyAvailability;

const FIXTURE_ID: &str = "mounted-dependency-graph.meteorite.v1";
const DEP_FIXTURE_CSS: &str = r#"
.mounted-dep-fixture { display: flex; flex-direction: column; gap: 12px; max-width: 100%; overflow-x: auto; }
.mounted-dep-instance { border: 1px solid #9aa4b2; padding: 12px; max-width: 100%; }
.mounted-dep-controls { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 12px; }
.mounted-dep-dark { background: #111827; color: #f9fafb; }
.mounted-dep-narrow { max-width: 360px; }
.met-dependency-graph { max-width: 100%; }
.met-dependency-graph-canvas { position: relative; max-width: 100%; overflow: auto; border: 1px dashed #9aa4b2; }
.met-dependency-node { position: absolute; display: flex; flex-direction: column; gap: 2px; text-align: left; padding: 6px; overflow-wrap: anywhere; background: #ffffff; color: #111827; transition: background-color 100ms ease; }
.met-dependency-node.met-selected { outline: 3px solid #2563eb; outline-offset: 2px; }
.met-dependency-node:focus-visible { outline: 3px solid #b45309; outline-offset: 2px; }
.met-dependency-list { border-collapse: collapse; width: 100%; }
.met-dependency-list th, .met-dependency-list td { border: 1px solid #9aa4b2; padding: 4px 6px; text-align: left; overflow-wrap: anywhere; }
.met-dependency-diagnostics { color: #7f1d1d; }
.met-dependency-edge { stroke: #6b7280; stroke-width: 2; }
.mounted-dep-outside-input { margin-top: 8px; }
@media (prefers-reduced-motion: reduce) { .met-dependency-node { transition: none !important; animation: none !important; } }
@media (max-width: 640px) { .mounted-dep-instance { width: 100%; } }
"#;

#[derive(Debug, Clone, PartialEq)]
struct PendingIntent {
    kind: String,
    generation: String,
    node_id: String,
}

/// Mounts the production graph over declared DAG and diagnostic cohorts.
#[component]
pub fn BrowserMountedDependencyGraphFixture() -> Element {
    let mut scenario = use_signal(|| String::from("linear"));
    let mut generation = use_signal(|| String::from("gen-linear"));
    let mut selected = use_signal(|| Some(String::from("a")));
    let mut intents = use_signal(|| 0_usize);
    let mut last_intent = use_signal(|| String::from("none"));
    let mut select_count = use_signal(|| 0_usize);
    let mut activate_count = use_signal(|| 0_usize);
    let mut accepted_count = use_signal(|| 0_usize);
    let mut stale_rejected = use_signal(|| 0_usize);
    let mut pending = use_signal(|| None::<PendingIntent>);
    let mut dark = use_signal(|| false);
    let mut narrow = use_signal(|| false);
    let scenario_name = scenario();
    let (input, availability, mode, limits) = dependency_scenario(&scenario_name);
    let selected_value = selected();
    let selected_removed = selected_value
        .as_ref()
        .is_some_and(|id| !input.nodes.iter().any(|node| node.id == *id));
    let pending_generation = pending().map(|intent| intent.generation);
    let root_class = if dark() { "mounted-dep-instance mounted-dep-dark" } else { "mounted-dep-instance" };

    let mut switch = move |name: &str, first: Option<&str>| {
        scenario.set(name.to_string());
        generation.set(format!("gen-{name}"));
        selected.set(first.map(String::from));
        pending.set(None);
    };

    rsx! {
        style { "{DEP_FIXTURE_CSS}" }
        section {
            id: "mounted-dependency-graph-fixture",
            class: "mounted-dep-fixture",
            "data-mounted-dependency-graph": FIXTURE_ID,
            "data-dependency-graph-ready": "true",
            div {
                class: "{root_class}",
                "data-dep-instance": "primary",
                "data-dep-scenario": "{scenario_name}",
                "data-dep-generation": generation(),
                "data-dep-selected": selected_value.clone().unwrap_or_default(),
                "data-dep-selected-removed": if selected_removed { "true" } else { "false" },
                "data-dep-intents": intents(),
                "data-dep-last-intent": last_intent(),
                "data-dep-select-count": select_count(),
                "data-dep-activate-count": activate_count(),
                "data-dep-accepted-count": accepted_count(),
                "data-dep-stale-rejected": stale_rejected(),
                "data-dep-pending-generation": pending_generation.clone().unwrap_or_default(),
                "data-dep-dark": if dark() { "true" } else { "false" },
                "data-dep-narrow": if narrow() { "true" } else { "false" },
                "data-dep-authorized-effects": "0",
                div { class: "mounted-dep-controls",
                    button { id: "dep-scenario-linear", r#type: "button", onclick: move |_| switch("linear", Some("a")), "Linear" }
                    button { id: "dep-scenario-graph", r#type: "button", onclick: move |_| switch("graph", Some("a")), "Linear graph" }
                    button { id: "dep-scenario-branching", r#type: "button", onclick: move |_| switch("branching", Some("root")), "Branching" }
                    button { id: "dep-scenario-merging", r#type: "button", onclick: move |_| switch("merging", Some("merge")), "Merging" }
                    button { id: "dep-scenario-disconnected", r#type: "button", onclick: move |_| switch("disconnected", Some("x")), "Disconnected" }
                    button { id: "dep-scenario-empty", r#type: "button", onclick: move |_| switch("empty", None), "Empty" }
                    button { id: "dep-scenario-unavailable", r#type: "button", onclick: move |_| switch("unavailable", Some("a")), "Unavailable" }
                    button { id: "dep-scenario-duplicate-node", r#type: "button", onclick: move |_| switch("duplicate-node", Some("a")), "Duplicate node" }
                    button { id: "dep-scenario-duplicate-edge", r#type: "button", onclick: move |_| switch("duplicate-edge", Some("a")), "Duplicate edge" }
                    button { id: "dep-scenario-dangling", r#type: "button", onclick: move |_| switch("dangling", Some("a")), "Dangling edge" }
                    button { id: "dep-scenario-cycle", r#type: "button", onclick: move |_| switch("cycle", Some("a")), "Cycle" }
                    button { id: "dep-scenario-bounds", r#type: "button", onclick: move |_| switch("bounds", Some("a")), "Bounds and long labels" }
                    button { id: "dep-accept", r#type: "button", onclick: move |_| {
                        if let Some(intent) = pending() && intent.generation == generation() && intent.kind == "select" {
                            selected.set(Some(intent.node_id));
                            accepted_count += 1;
                        }
                    }, "Accept pending selection" }
                    button { id: "dep-apply-stale", r#type: "button", onclick: move |_| {
                        if let Some(intent) = pending() {
                            if intent.generation == generation() {
                                if intent.kind == "select" {
                                    selected.set(Some(intent.node_id.clone()));
                                }
                                accepted_count += 1;
                            } else {
                                stale_rejected += 1;
                            }
                        }
                    }, "Apply pending intent with generation check" }
                    button { id: "dep-replace-snapshot", r#type: "button", onclick: move |_| {
                        scenario.set(String::from("replaced"));
                        generation.set(String::from("gen-2"));
                    }, "Replace snapshot without selected node" }
                    button { id: "dep-dark", r#type: "button", onclick: move |_| dark.set(!dark()), "Toggle dark" }
                    button { id: "dep-narrow", r#type: "button", onclick: move |_| narrow.set(!narrow()), "Toggle narrow" }
                }
                div {
                    id: "mounted-dependency-production",
                    class: if narrow() { "mounted-dep-narrow" } else { "" },
                    DependencyGraph {
                        input,
                        availability,
                        mode,
                        limits,
                        selected: selected_value.clone(),
                        generation: generation(),
                        label: "Mounted dependency graph",
                        on_intent: move |intent| {
                            intents += 1;
                            match intent {
                                DependencyIntent::Select { generation, node_id } => {
                                    select_count += 1;
                                    last_intent.set(format!("select:{generation}:{node_id}"));
                                    pending.set(Some(PendingIntent {
                                        kind: String::from("select"),
                                        generation,
                                        node_id,
                                    }));
                                }
                                DependencyIntent::Activate { generation, node_id } => {
                                    activate_count += 1;
                                    last_intent.set(format!("activate:{generation}:{node_id}"));
                                    pending.set(Some(PendingIntent {
                                        kind: String::from("activate"),
                                        generation,
                                        node_id,
                                    }));
                                }
                            }
                        },
                    }
                }
                input {
                    class: "mounted-dep-outside-input",
                    "aria-label": "Unrelated dependency host input",
                    placeholder: "host input"
                }
            }
        }
    }
}

fn node(id: &str, label: &str) -> DependencyNode {
    DependencyNode::new(id, label)
}

fn dependency_scenario(
    name: &str,
) -> (DependencyInput, TopologyAvailability, DependencyLayoutMode, DependencyLimits) {
    let (input, availability, limits) = match name {
        "graph" | "linear" => (
            DependencyInput::new(
                vec![node("a", "Alpha"), node("b", "Beta"), node("c", "Gamma")],
                vec![
                    met_widgets::DependencyEdge::new("a", "b"),
                    met_widgets::DependencyEdge::new("b", "c"),
                ],
            ),
            TopologyAvailability::Available,
            DependencyLimits::default(),
        ),
        "branching" => (
            DependencyInput::new(
                vec![node("root", "Root"), node("a", "Branch A"), node("b", "Branch B")],
                vec![
                    met_widgets::DependencyEdge::new("root", "a"),
                    met_widgets::DependencyEdge::new("root", "b"),
                ],
            ),
            TopologyAvailability::Available,
            DependencyLimits::default(),
        ),
        "merging" => (
            DependencyInput::new(
                vec![node("a", "Merge A"), node("b", "Merge B"), node("merge", "Joined")],
                vec![
                    met_widgets::DependencyEdge::new("a", "merge"),
                    met_widgets::DependencyEdge::new("b", "merge"),
                ],
            ),
            TopologyAvailability::Available,
            DependencyLimits::default(),
        ),
        "disconnected" => (
            DependencyInput::new(vec![node("x", "Isolated X"), node("y", "Isolated Y")], vec![]),
            TopologyAvailability::Available,
            DependencyLimits::default(),
        ),
        "empty" => (DependencyInput::new(vec![], vec![]), TopologyAvailability::Available, DependencyLimits::default()),
        "unavailable" => (
            DependencyInput::new(
                vec![node("a", "Alpha"), node("b", "Beta")],
                vec![met_widgets::DependencyEdge::new("a", "b")],
            ),
            TopologyAvailability::Unavailable(String::from("provider timeout")),
            DependencyLimits::default(),
        ),
        "duplicate-node" => (
            DependencyInput::new(vec![node("a", "Alpha"), node("a", "Alpha again")], vec![]),
            TopologyAvailability::Available,
            DependencyLimits::default(),
        ),
        "duplicate-edge" => (
            DependencyInput::new(
                vec![node("a", "Alpha"), node("b", "Beta")],
                vec![
                    met_widgets::DependencyEdge::new("a", "b"),
                    met_widgets::DependencyEdge::new("a", "b"),
                ],
            ),
            TopologyAvailability::Available,
            DependencyLimits::default(),
        ),
        "dangling" => (
            DependencyInput::new(
                vec![node("a", "Alpha")],
                vec![met_widgets::DependencyEdge::new("a", "missing")],
            ),
            TopologyAvailability::Available,
            DependencyLimits::default(),
        ),
        "cycle" => (
            DependencyInput::new(
                vec![node("a", "Alpha"), node("b", "Beta")],
                vec![
                    met_widgets::DependencyEdge::new("a", "b"),
                    met_widgets::DependencyEdge::new("b", "a"),
                ],
            ),
            TopologyAvailability::Available,
            DependencyLimits::default(),
        ),
        "bounds" => (
            DependencyInput::new(
                vec![
                    node("a", "Alpha component label"),
                    node("b", "Beta component label"),
                    node("c", "Gamma component label"),
                    node("d", "Delta component label"),
                    node("e", "Epsilon component label"),
                ],
                vec![
                    met_widgets::DependencyEdge::new("a", "b"),
                    met_widgets::DependencyEdge::new("b", "c"),
                    met_widgets::DependencyEdge::new("c", "d"),
                    met_widgets::DependencyEdge::new("d", "e"),
                ],
            ),
            TopologyAvailability::Available,
            DependencyLimits { max_nodes: 3, max_edges: 2, max_label_bytes: 12, max_parallel_width: 1 },
        ),
        "replaced" => (
            DependencyInput::new(
                vec![node("a", "Alpha"), node("z", "Replacement"), node("c", "Gamma")],
                vec![
                    met_widgets::DependencyEdge::new("a", "z"),
                    met_widgets::DependencyEdge::new("z", "c"),
                ],
            ),
            TopologyAvailability::Available,
            DependencyLimits::default(),
        ),
        _ => (
            DependencyInput::new(
                vec![node("a", "Alpha"), node("b", "Beta"), node("c", "Gamma")],
                vec![
                    met_widgets::DependencyEdge::new("a", "b"),
                    met_widgets::DependencyEdge::new("b", "c"),
                ],
            ),
            TopologyAvailability::Available,
            DependencyLimits::default(),
        ),
    };
    let mode = if name == "graph" { DependencyLayoutMode::Graph } else { DependencyLayoutMode::Auto };
    (input, availability, mode, limits)
}

#[cfg(test)]
mod tests {
    use super::*;
    use met_widgets::DependencyLayout;

    fn project(name: &str) -> met_widgets::DependencyProjection {
        let (input, availability, mode, limits) = dependency_scenario(name);
        met_widgets::project_dependency_graph(&input, &availability, mode, limits)
    }

    #[test]
    fn fixture_cohorts_preserve_identity_and_declared_outcomes() {
        let linear = project("linear");
        assert_eq!(linear.layout, DependencyLayout::List);
        assert_eq!(linear.nodes.iter().map(|node| node.id.as_str()).collect::<Vec<_>>(), vec!["a", "b", "c"]);

        assert_eq!(project("branching").parallel_width, 2);
        assert_eq!(project("merging").nodes[2].incoming, vec!["a", "b"]);
        assert!(project("empty").nodes.is_empty());

        for name in ["unavailable", "duplicate-edge", "dangling", "cycle"] {
            let projection = project(name);
            assert_eq!(projection.layout, DependencyLayout::Unavailable, "{name}");
            assert!(projection.edges.is_empty(), "{name}");
            assert!(!projection.diagnostics.is_empty(), "{name}");
        }

        let bounds = project("bounds");
        assert_eq!(bounds.omitted_nodes, 2);
        assert_eq!(bounds.omitted_edges, 2);
        assert!(!bounds.complete);
        assert!(bounds.nodes[0].label.ends_with('…'));
        assert!(bounds.nodes.iter().all(|node| node.label.len() <= 15));
    }
}
