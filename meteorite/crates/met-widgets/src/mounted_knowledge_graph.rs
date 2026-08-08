//! Closed mounted-browser fixture for the production knowledge graph component.
//!
//! The fixture records typed intents and applies selection as an explicit caller
//! commit. It does not authorize or perform document effects.

use dioxus::prelude::*;
use ratcore::knowledge_kit::DocumentId;
use ratcore::knowledge_kit::KnowledgeGraphEdge;
use ratcore::knowledge_kit::KnowledgeGraphIntent;
use ratcore::knowledge_kit::KnowledgeGraphModel;
use ratcore::knowledge_kit::KnowledgeGraphNode;

use crate::KnowledgeGraph;

const FIXTURE_ID: &str = "mounted-knowledge-graph.meteorite.v1";
const DOCUMENT_ID: &str = "doc";
const OTHER_ID: &str = "other";
const THIRD_ID: &str = "third";

/// Mounts a bounded graph over the production component for Chromium evidence.
#[component]
pub fn BrowserMountedKnowledgeGraphFixture() -> Element {
    let model = fixture_model();
    let mut selected = use_signal(|| DocumentId::new(DOCUMENT_ID));
    let mut last_intent = use_signal(|| String::from("none"));
    let mut selection_count = use_signal(|| 0_usize);
    let mut activation_count = use_signal(|| 0_usize);
    let selected_value = selected();

    rsx! {
        section {
            id: "mounted-knowledge-graph-runtime-fixture",
            "data-mounted-knowledge-graph-fixture": FIXTURE_ID,
            "data-mounted-knowledge-graph-ready": "true",
            "data-mounted-knowledge-graph-selected": selected_value.as_str(),
            "data-mounted-knowledge-graph-last-intent": last_intent(),
            "data-mounted-knowledge-graph-selection-count": selection_count(),
            "data-mounted-knowledge-graph-activation-count": activation_count(),
            "data-mounted-knowledge-graph-authorized-effects": "0",
            KnowledgeGraph {
                model,
                selected: Some(selected_value.clone()),
                label: "Mounted knowledge graph",
                on_intent: move |intent| match intent {
                    KnowledgeGraphIntent::SelectDocument { document_id } => {
                        last_intent.set(format!("select:{document_id}"));
                        selection_count += 1;
                        selected.set(document_id);
                    }
                    KnowledgeGraphIntent::ActivateDocument { document_id } => {
                        last_intent.set(format!("activate:{document_id}"));
                        activation_count += 1;
                    }
                },
            }
        }
    }
}

fn fixture_model() -> KnowledgeGraphModel {
    KnowledgeGraphModel::new(
        vec![
            KnowledgeGraphNode::new(DOCUMENT_ID, "Document"),
            KnowledgeGraphNode::new(OTHER_ID, "Other"),
            KnowledgeGraphNode::new(THIRD_ID, "Third"),
        ],
        vec![
            KnowledgeGraphEdge::new(DOCUMENT_ID, OTHER_ID),
            KnowledgeGraphEdge::new(OTHER_ID, THIRD_ID),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_topology_is_closed_and_stable() {
        let model = fixture_model();
        assert_eq!(model.nodes().len(), 3);
        assert_eq!(model.edges().len(), 2);
        assert_eq!(model.outgoing(&DocumentId::new(DOCUMENT_ID)).next(), Some(&DocumentId::new(OTHER_ID)));
    }
}
