use super::*;

const DOC: &str = "doc";
const OTHER: &str = "other";

#[test]
fn valid_workspace_builds_panel_models() {
    let input = valid_workspace();

    let build = build_knowledge_workflow(&input);

    assert!(build.is_valid());
    assert_eq!(KnowledgePanels::panel_ids().len(), 8);
    assert_eq!(build.panels.outline[0].1, "Heading");
    assert_eq!(build.panels.capture_targets, vec!["Inbox".to_string()]);
    assert_eq!(
        build.panels.graph.get(DOC),
        Some(&vec![DocumentId::new(OTHER)])
    );
    assert_eq!(build.panels.graph_model.nodes().len(), 2);
    assert_eq!(build.panels.graph_model.edges(), input.graph.as_slice());
}

#[test]
fn malformed_workspace_reports_deterministic_issues() {
    let mut input = valid_workspace();
    input
        .documents
        .push(KnowledgeDocument::new(DOC, "Duplicate", ""));
    input.headings.push(KnowledgeHeading::new("missing", "", 0));
    input.tags.push(KnowledgeTag::new(DOC, "bad"));
    input.backlinks.push(KnowledgeBacklink::new(DOC, "missing"));
    input.graph.push(KnowledgeGraphEdge::new(DOC, "missing"));
    let malformed = RawKnowledgeAgendaItem::new(DOC, "Bad", "2026-99").with_end("2025-01-01");
    assert!(matches!(
        malformed.validate(),
        Err(KnowledgeAgendaDateError::InvalidDate { field: "start", .. })
    ));
    input.agenda.push(KnowledgeAgendaItem::new(
        "missing",
        "Bad",
        crate::caldate::CalDate::parse("2026-06-11").unwrap(),
    ));
    input
        .captures
        .push(KnowledgeCaptureTarget::new("readonly", "Read-only", false));
    input.search.clear();

    let build = build_knowledge_workflow(&input);

    assert!(!build.is_valid());
    assert!(!build.issues.is_empty());
    assert_issue(&build, KnowledgeIssueCode::DuplicateDocument);
    assert_issue(&build, KnowledgeIssueCode::MalformedHeading);
    assert_issue(&build, KnowledgeIssueCode::InvalidTag);
    assert_issue(&build, KnowledgeIssueCode::MissingLinkTarget);
    assert_issue(&build, KnowledgeIssueCode::MissingGraphNode);
    assert_issue(&build, KnowledgeIssueCode::BadDateRange);
    assert_eq!(build.panels.graph_model.edges().len(), 1);
    assert_issue(&build, KnowledgeIssueCode::FailedCaptureTarget);
    assert_issue(&build, KnowledgeIssueCode::EmptySearch);
}

#[test]
fn empty_workspace_fails_safely() {
    let build = build_knowledge_workflow(&KnowledgeWorkspaceInput::default());

    assert_issue(&build, KnowledgeIssueCode::EmptyDocuments);
    assert_issue(&build, KnowledgeIssueCode::EmptySearch);
    assert!(build.panels.outline.is_empty());
}

#[test]
fn graph_model_normalizes_topology_and_resolves_typed_intents() {
    let model = KnowledgeGraphModel::new(
        vec![
            KnowledgeGraphNode::new(OTHER, "Other"),
            KnowledgeGraphNode::new(DOC, "Doc"),
            KnowledgeGraphNode::new(DOC, "Duplicate"),
        ],
        vec![
            KnowledgeGraphEdge::new(DOC, OTHER),
            KnowledgeGraphEdge::new(DOC, OTHER),
            KnowledgeGraphEdge::new(OTHER, "missing"),
        ],
    );

    assert_eq!(
        model
            .nodes()
            .iter()
            .map(|node| node.id.as_str())
            .collect::<Vec<_>>(),
        vec![DOC, OTHER]
    );
    assert_eq!(model.edges(), &[KnowledgeGraphEdge::new(DOC, OTHER)]);
    assert_eq!(
        knowledge_graph_destination(
            &model,
            Some(&DocumentId::new(DOC)),
            KnowledgeGraphNavigation::Outgoing,
        ),
        Some(DocumentId::new(OTHER))
    );
    assert_eq!(
        resolve_knowledge_graph_input(
            &model,
            Some(&DocumentId::new(OTHER)),
            KnowledgeGraphInput::Activate,
        ),
        Some(KnowledgeGraphIntent::ActivateDocument {
            document_id: DocumentId::new(OTHER),
        })
    );
    assert_eq!(
        resolve_knowledge_graph_input(
            &model,
            None,
            KnowledgeGraphInput::Select(DocumentId::new("missing")),
        ),
        None
    );
}

#[test]
fn ordered_graph_navigation_wraps_and_empty_graph_ignores_input() {
    let model = KnowledgeGraphModel::from_workspace(&valid_workspace());

    assert_eq!(
        knowledge_graph_destination(
            &model,
            Some(&DocumentId::new(OTHER)),
            KnowledgeGraphNavigation::Next,
        ),
        Some(DocumentId::new(DOC))
    );
    assert_eq!(
        knowledge_graph_destination(
            &model,
            Some(&DocumentId::new(DOC)),
            KnowledgeGraphNavigation::Previous,
        ),
        Some(DocumentId::new(OTHER))
    );
    assert_eq!(
        resolve_knowledge_graph_input(
            &KnowledgeGraphModel::default(),
            None,
            KnowledgeGraphInput::Navigate(KnowledgeGraphNavigation::First),
        ),
        None
    );
}

fn valid_workspace() -> KnowledgeWorkspaceInput {
    KnowledgeWorkspaceInput {
        documents: vec![
            KnowledgeDocument::new(DOC, "Doc", "Body"),
            KnowledgeDocument::new(OTHER, "Other", "Other body"),
        ],
        headings: vec![KnowledgeHeading::new(DOC, "Heading", 1)],
        tags: vec![KnowledgeTag::new(DOC, "#tag")],
        backlinks: vec![KnowledgeBacklink::new(OTHER, DOC)],
        agenda: vec![KnowledgeAgendaItem::new(
            DOC,
            "Review",
            crate::caldate::CalDate::parse("2026-06-11").unwrap(),
        )],
        captures: vec![KnowledgeCaptureTarget::new("inbox", "Inbox", true)],
        search: vec![KnowledgeSearchRecord::new(DOC, "Doc Heading Body")],
        graph: vec![KnowledgeGraphEdge::new(DOC, OTHER)],
    }
}

fn assert_issue(build: &KnowledgeWorkflowBuild, code: KnowledgeIssueCode) {
    assert!(build.issues.iter().any(|issue| issue.code == code));
}
