const KNOWLEDGE_FIXTURE_ID: &str = "knowledge.workflow";
const KNOWLEDGE_GRAPH_KEY: &str = "graph";
const KNOWLEDGE_AGENDA_KEY: &str = "agenda";
const KNOWLEDGE_METADATA_KEY: &str = "metadata";
const KNOWLEDGE_DIAGNOSTICS_KEY: &str = "diagnostics";
const MISSING_KNOWLEDGE_FACT: &str = "missing";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Projection {
    pub(super) fixture_id: String,
    pub(super) state_labels: Vec<String>,
    pub(super) control_labels: Vec<String>,
    pub(super) graph: String,
    pub(super) graph_model: ratcore::knowledge_kit::KnowledgeGraphModel,
    pub(super) agenda: String,
    pub(super) metadata: String,
    pub(super) diagnostics: String,
    pub(super) issues: Vec<String>,
}

impl Projection {
    pub(super) fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }
}

pub(super) fn workflow_projection() -> Projection {
    let workspace = ratcore::showcase_fixtures::built_in_knowledge_workspace();
    build_projection(&ratcore::showcase_fixtures::built_in_fixtures(), Some(&workspace))
}

fn build_projection(
    fixtures: &[ratcore::showcase_fixtures::ShowcaseFixture],
    workspace: Option<&ratcore::knowledge_kit::KnowledgeWorkspaceInput>,
) -> Projection {
    debug_assert!(!KNOWLEDGE_FIXTURE_ID.is_empty());
    debug_assert!(!MISSING_KNOWLEDGE_FACT.is_empty());
    let Some(fixture) = fixtures.iter().find(|fixture| fixture.id == KNOWLEDGE_FIXTURE_ID) else {
        return missing_projection("knowledge.workflow fixture is missing");
    };
    let state_labels = fixture.states.iter().map(|state| state.label.clone()).collect::<Vec<_>>();
    let control_labels = fixture.controls.iter().map(|control| control.label.clone()).collect::<Vec<_>>();
    let facts = fixture
        .states
        .iter()
        .flat_map(|state| state.data.iter())
        .map(|datum| (datum.key.as_str(), datum.value.as_str()))
        .collect::<std::collections::BTreeMap<_, _>>();
    let required_facts = [
        KNOWLEDGE_GRAPH_KEY,
        KNOWLEDGE_AGENDA_KEY,
        KNOWLEDGE_METADATA_KEY,
        KNOWLEDGE_DIAGNOSTICS_KEY,
    ];
    let issues = required_facts
        .iter()
        .filter(|key| !facts.contains_key(**key))
        .map(|key| format!("knowledge.workflow missing `{key}` fixture data"))
        .collect::<Vec<_>>();

    Projection {
        fixture_id: fixture.id.to_string(),
        state_labels,
        control_labels,
        graph: fact(&facts, KNOWLEDGE_GRAPH_KEY),
        graph_model: workspace.map(ratcore::knowledge_kit::KnowledgeGraphModel::from_workspace).unwrap_or_default(),
        agenda: fact(&facts, KNOWLEDGE_AGENDA_KEY),
        metadata: fact(&facts, KNOWLEDGE_METADATA_KEY),
        diagnostics: fact(&facts, KNOWLEDGE_DIAGNOSTICS_KEY),
        issues,
    }
}

fn missing_projection(issue: &str) -> Projection {
    Projection {
        fixture_id: KNOWLEDGE_FIXTURE_ID.to_string(),
        state_labels: Vec::new(),
        control_labels: Vec::new(),
        graph: MISSING_KNOWLEDGE_FACT.to_string(),
        graph_model: ratcore::knowledge_kit::KnowledgeGraphModel::default(),
        agenda: MISSING_KNOWLEDGE_FACT.to_string(),
        metadata: MISSING_KNOWLEDGE_FACT.to_string(),
        diagnostics: MISSING_KNOWLEDGE_FACT.to_string(),
        issues: vec![issue.to_string()],
    }
}

fn fact(facts: &std::collections::BTreeMap<&str, &str>, key: &'static str) -> String {
    facts.get(key).copied().unwrap_or(MISSING_KNOWLEDGE_FACT).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_uses_shared_fixture_data() {
        let projection = workflow_projection();

        assert!(projection.is_valid());
        assert_eq!(projection.fixture_id, KNOWLEDGE_FIXTURE_ID);
        assert_eq!(projection.graph, "doc -> other");
        assert_eq!(projection.graph_model.nodes().len(), 2);
        assert_eq!(projection.graph_model.edges().len(), 1);
        assert_eq!(projection.agenda, "2026-06-11 Review");
        assert!(projection.metadata.contains("documents=2"));
        assert!(projection.diagnostics.contains("valid workspace"));
        assert!(projection.control_labels.iter().any(|label| label == "Search knowledge graph"));
    }

    #[test]
    fn projection_reports_missing_fixture_data() {
        let incomplete =
            ratcore::showcase_fixtures::ShowcaseFixture::new(KNOWLEDGE_FIXTURE_ID, "knowledge", "Knowledge");
        let projection = build_projection(&[incomplete], None);

        assert!(!projection.is_valid());
        assert_eq!(projection.graph, MISSING_KNOWLEDGE_FACT);
        assert!(projection.graph_model.nodes().is_empty());
        assert!(projection.issues.iter().any(|issue| issue.contains(KNOWLEDGE_GRAPH_KEY)));
    }
}
