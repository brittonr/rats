//! Accessible read-only knowledge graph projection for Dioxus.
//!
//! The application supplies a fresh [`ratcore::knowledge_kit::KnowledgeGraphModel`]
//! and remains authoritative for document state. This component owns only
//! renderer layout and emits typed selection or activation intents.

use dioxus::prelude::*;
use ratcore::knowledge_kit::DocumentId;
use ratcore::knowledge_kit::KnowledgeGraphInput;
use ratcore::knowledge_kit::KnowledgeGraphIntent;
use ratcore::knowledge_kit::KnowledgeGraphModel;
use ratcore::knowledge_kit::KnowledgeGraphNavigation;
use ratcore::knowledge_kit::resolve_knowledge_graph_input;

use self::layout::NODE_HEIGHT;
use self::layout::NODE_WIDTH;
use self::layout::layout_graph;
use self::layout::omission_status;

mod layout;

const BASE_CLASS: &str = "met-knowledge-graph";
const SELECTED_NODE_CLASSES: &str = "met-knowledge-graph-node met-knowledge-graph-node-selected";

/// Properties for [`KnowledgeGraph`].
#[derive(Props, Clone, PartialEq)]
pub struct KnowledgeGraphProps {
    /// Fresh normalized topology supplied by the application adapter.
    pub model: KnowledgeGraphModel,
    /// Externally controlled selected document.
    #[props(default)]
    pub selected: Option<DocumentId>,
    /// Receives typed selection and activation requests.
    #[props(default)]
    pub on_intent: Option<EventHandler<KnowledgeGraphIntent>>,
    /// Accessible name for the graph region.
    #[props(default = "Knowledge graph".to_string())]
    pub label: String,
    /// Extra CSS class on the root element.
    #[props(default)]
    pub class: String,
}

/// Renders a finite, keyboard-navigable knowledge graph.
///
/// Arrow up/down traverse stable node order, left/right follow incoming or
/// outgoing edges, Home/End select the boundaries, and Enter requests
/// activation. Pointer selection and double-click activation emit the same
/// renderer-neutral intents.
#[component]
pub fn KnowledgeGraph(props: KnowledgeGraphProps) -> Element {
    let class = join_classes(&[BASE_CLASS, &props.class]);
    let layout = layout_graph(&props.model);
    let model = props.model.clone();
    let selected = props.selected.clone();
    let on_intent = props.on_intent;

    if layout.nodes.is_empty() {
        return rsx! {
            section {
                class: "{class}",
                role: "region",
                "aria-label": "{props.label}",
                p { class: "met-knowledge-graph-empty", role: "status", "No knowledge graph nodes" }
            }
        };
    }

    let canvas_style = format!("width: {}px; height: {}px;", layout.width, layout.height);
    let svg_view_box = format!("0 0 {} {}", layout.width, layout.height);
    let omitted_status = omission_status(&layout);

    rsx! {
        section {
            class: "{class}",
            role: "region",
            "aria-label": "{props.label}",
            div {
                class: "met-knowledge-graph-canvas",
                style: "{canvas_style}",
                svg {
                    class: "met-knowledge-graph-edges",
                    xmlns: "http://www.w3.org/2000/svg",
                    view_box: "{svg_view_box}",
                    width: "{layout.width}",
                    height: "{layout.height}",
                    "aria-hidden": "true",
                    "focusable": "false",
                    for edge in layout.edges.iter() {
                        path {
                            class: "met-knowledge-graph-edge",
                            d: "{edge.path}",
                            fill: "none",
                        }
                        circle {
                            class: "met-knowledge-graph-edge-target",
                            cx: "{edge.target_x}",
                            cy: "{edge.target_y}",
                            r: "3",
                        }
                    }
                }

                for node in layout.nodes.iter() {
                    {
                        let document_id = node.document_id.clone();
                        let click_id = document_id.clone();
                        let double_click_id = document_id.clone();
                        let focused_id = document_id.clone();
                        let keyboard_id = selected
                            .as_ref()
                            .filter(|selected_id| model.node(selected_id).is_some())
                            .cloned()
                            .unwrap_or_else(|| document_id.clone());
                        let click_model = model.clone();
                        let double_click_model = model.clone();
                        let keyboard_model = model.clone();
                        let click_handler = on_intent;
                        let double_click_handler = on_intent;
                        let keyboard_handler = on_intent;
                        let is_selected = selected.as_ref() == Some(&document_id);
                        let node_class = node_class(is_selected);
                        let node_style = format!(
                            "left: {}px; top: {}px; width: {}px; min-height: {}px;",
                            node.x, node.y, NODE_WIDTH, NODE_HEIGHT,
                        );

                        rsx! {
                            button {
                                class: "{node_class}",
                                style: "{node_style}",
                                r#type: "button",
                                "data-document-id": "{document_id}",
                                "aria-pressed": if is_selected { "true" } else { "false" },
                                onclick: move |_| emit_resolved(
                                    &click_model,
                                    &click_id,
                                    KnowledgeGraphInput::Select(click_id.clone()),
                                    click_handler,
                                ),
                                ondoubleclick: move |_| emit_resolved(
                                    &double_click_model,
                                    &double_click_id,
                                    KnowledgeGraphInput::Activate,
                                    double_click_handler,
                                ),
                                onkeydown: move |event: KeyboardEvent| {
                                    if let Some((input, subject)) =
                                        keyboard_input(&event.key(), &focused_id, &keyboard_id)
                                    {
                                        emit_resolved(
                                            &keyboard_model,
                                            &subject,
                                            input,
                                            keyboard_handler,
                                        );
                                        event.prevent_default();
                                    }
                                },
                                span { class: "met-knowledge-graph-node-label", "{node.label}" }
                                span { class: "met-knowledge-graph-node-id", "{document_id}" }
                            }
                        }
                    }
                }
            }

            ul {
                class: "met-knowledge-graph-semantic-edges",
                "aria-label": "Knowledge graph relationships",
                for edge in layout.edges.iter() {
                    li { "{edge.source_label} links to {edge.target_label}" }
                }
            }

            if let Some(status) = omitted_status {
                p { class: "met-knowledge-graph-limit", role: "status", "{status}" }
            }
        }
    }
}

/// The logical input a key produces on the node `focused` and the document it is resolved
/// against. Enter and Space are about the node the key was pressed on, as a click or a
/// double-click on it is (with another node selected, Space on a focused node used to "select"
/// the already-selected one and Enter activated it); arrows move from `navigation_origin`, the
/// selected document (or `focused` without one).
fn keyboard_input(
    key: &Key,
    focused: &DocumentId,
    navigation_origin: &DocumentId,
) -> Option<(KnowledgeGraphInput, DocumentId)> {
    let input = input_for_key(key, focused)?;
    let subject = match input {
        KnowledgeGraphInput::Navigate(_) => navigation_origin,
        _ => focused,
    };
    Some((input, subject.clone()))
}

fn input_for_key(key: &Key, document_id: &DocumentId) -> Option<KnowledgeGraphInput> {
    match key {
        Key::ArrowDown => Some(KnowledgeGraphInput::Navigate(KnowledgeGraphNavigation::Next)),
        Key::ArrowUp => Some(KnowledgeGraphInput::Navigate(KnowledgeGraphNavigation::Previous)),
        Key::ArrowRight => Some(KnowledgeGraphInput::Navigate(KnowledgeGraphNavigation::Outgoing)),
        Key::ArrowLeft => Some(KnowledgeGraphInput::Navigate(KnowledgeGraphNavigation::Incoming)),
        Key::Home => Some(KnowledgeGraphInput::Navigate(KnowledgeGraphNavigation::First)),
        Key::End => Some(KnowledgeGraphInput::Navigate(KnowledgeGraphNavigation::Last)),
        Key::Enter => Some(KnowledgeGraphInput::Activate),
        Key::Character(character) if character == " " => Some(KnowledgeGraphInput::Select(document_id.clone())),
        _ => None,
    }
}

fn emit_resolved(
    model: &KnowledgeGraphModel,
    current: &DocumentId,
    input: KnowledgeGraphInput,
    handler: Option<EventHandler<KnowledgeGraphIntent>>,
) {
    if let Some(intent) = resolve_knowledge_graph_input(model, Some(current), input)
        && let Some(handler) = handler
    {
        handler.call(intent);
    }
}

fn node_class(selected: bool) -> &'static str {
    if selected {
        SELECTED_NODE_CLASSES
    } else {
        "met-knowledge-graph-node"
    }
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
#[path = "knowledge_graph/tests.rs"]
mod tests;
