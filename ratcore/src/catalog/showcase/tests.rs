use super::*;

#[test]
fn knowledge_fixture_contains_projection_fields() {
    let fixtures = built_in_fixtures();
    let knowledge = fixtures
        .iter()
        .find(|fixture| fixture.id == FIXTURE_KNOWLEDGE_WORKFLOW)
        .expect("knowledge fixture is present");
    let data = knowledge
        .states
        .first()
        .expect("knowledge state is present")
        .data
        .iter()
        .map(|datum| (datum.key.as_str(), datum.value.as_str()))
        .collect::<std::collections::BTreeMap<_, _>>();

    assert_eq!(data.get(KNOWLEDGE_DATA_GRAPH), Some(&KNOWLEDGE_GRAPH_FACTS));
    assert_eq!(
        data.get(KNOWLEDGE_DATA_AGENDA),
        Some(&KNOWLEDGE_AGENDA_FACTS)
    );
    assert_eq!(
        data.get(KNOWLEDGE_DATA_METADATA),
        Some(&KNOWLEDGE_METADATA_FACTS)
    );
    assert_eq!(
        data.get(KNOWLEDGE_DATA_DIAGNOSTICS),
        Some(&KNOWLEDGE_DIAGNOSTIC_FACTS)
    );

    let workspace = built_in_knowledge_workspace();
    let build = crate::knowledge_kit::build_knowledge_workflow(&workspace);
    assert!(build.is_valid());
    assert_eq!(build.panels.graph_model.nodes().len(), 2);
    assert_eq!(build.panels.graph_model.edges().len(), 1);
}
