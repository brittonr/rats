//! Renderer-neutral knowledge workflow adapter core.
//!
//! This module normalizes application-owned document, heading, tag, backlink,
//! agenda, capture, search, and graph data into panel-ready models. It performs
//! deterministic validation only; applications remain responsible for storage,
//! commits, indexing, and filesystem writes.

const PANEL_OUTLINE: &str = "outline";
const PANEL_CAPTURE: &str = "capture";
const PANEL_TAGS: &str = "tags";
const PANEL_BACKLINKS: &str = "backlinks";
const PANEL_AGENDA: &str = "agenda";
const PANEL_MARKDOWN: &str = "markdown";
const PANEL_SEARCH: &str = "search";
const PANEL_GRAPH: &str = "graph";
const TAG_PREFIX: char = '#';

/// Normalized document supplied by an application adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeDocument {
    /// Stable document ID.
    pub id: String,
    /// Display title.
    pub title: String,
    /// Raw or rendered body text owned by the application.
    pub body: String,
}

impl KnowledgeDocument {
    /// Creates a normalized document.
    #[must_use]
    pub fn new(id: impl Into<String>, title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            body: body.into(),
        }
    }
}

/// Normalized heading record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeHeading {
    /// Owning document ID.
    pub document_id: String,
    /// Heading text.
    pub title: String,
    /// Nesting level, starting at one.
    pub level: u8,
}

impl KnowledgeHeading {
    /// Creates a heading.
    #[must_use]
    pub fn new(document_id: impl Into<String>, title: impl Into<String>, level: u8) -> Self {
        Self {
            document_id: document_id.into(),
            title: title.into(),
            level,
        }
    }
}

/// Normalized tag assignment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeTag {
    /// Owning document ID.
    pub document_id: String,
    /// Tag label, including the `#` prefix.
    pub label: String,
}

impl KnowledgeTag {
    /// Creates a tag assignment.
    #[must_use]
    pub fn new(document_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            document_id: document_id.into(),
            label: label.into(),
        }
    }
}

/// Normalized backlink edge between documents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeBacklink {
    /// Source document ID.
    pub source_id: String,
    /// Target document ID.
    pub target_id: String,
}

impl KnowledgeBacklink {
    /// Creates a backlink edge.
    #[must_use]
    pub fn new(source_id: impl Into<String>, target_id: impl Into<String>) -> Self {
        Self {
            source_id: source_id.into(),
            target_id: target_id.into(),
        }
    }
}

/// Normalized agenda item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeAgendaItem {
    /// Owning document ID.
    pub document_id: String,
    /// Item title.
    pub title: String,
    /// Inclusive start date in `YYYY-MM-DD` form.
    pub start: String,
    /// Optional inclusive end date in `YYYY-MM-DD` form.
    pub end: Option<String>,
}

impl KnowledgeAgendaItem {
    /// Creates an agenda item.
    #[must_use]
    pub fn new(
        document_id: impl Into<String>,
        title: impl Into<String>,
        start: impl Into<String>,
    ) -> Self {
        Self {
            document_id: document_id.into(),
            title: title.into(),
            start: start.into(),
            end: None,
        }
    }

    /// Sets an end date.
    #[must_use]
    pub fn with_end(mut self, end: impl Into<String>) -> Self {
        self.end = Some(end.into());
        self
    }
}

/// Application-owned capture target status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeCaptureTarget {
    /// Stable capture target ID.
    pub id: String,
    /// Display label.
    pub label: String,
    /// Whether this target can currently accept capture content.
    pub writable: bool,
}

impl KnowledgeCaptureTarget {
    /// Creates a capture target.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>, writable: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            writable,
        }
    }
}

/// Search index record supplied by the application.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeSearchRecord {
    /// Owning document ID.
    pub document_id: String,
    /// Searchable title or snippet.
    pub text: String,
}

impl KnowledgeSearchRecord {
    /// Creates a search record.
    #[must_use]
    pub fn new(document_id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            document_id: document_id.into(),
            text: text.into(),
        }
    }
}

/// Graph edge between knowledge records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeGraphEdge {
    /// Source node ID.
    pub source_id: String,
    /// Target node ID.
    pub target_id: String,
}

impl KnowledgeGraphEdge {
    /// Creates a graph edge.
    #[must_use]
    pub fn new(source_id: impl Into<String>, target_id: impl Into<String>) -> Self {
        Self {
            source_id: source_id.into(),
            target_id: target_id.into(),
        }
    }
}

/// Application adapter boundary for supplying knowledge workspace data.
pub trait KnowledgeWorkspaceAdapter {
    /// Returns a normalized snapshot owned by the application adapter.
    fn workspace_snapshot(&self) -> KnowledgeWorkspaceInput;
}

/// Adapter snapshot supplied by an application.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KnowledgeWorkspaceInput {
    /// Documents in the workspace.
    pub documents: Vec<KnowledgeDocument>,
    /// Heading records.
    pub headings: Vec<KnowledgeHeading>,
    /// Tag assignments.
    pub tags: Vec<KnowledgeTag>,
    /// Backlink edges.
    pub backlinks: Vec<KnowledgeBacklink>,
    /// Agenda items.
    pub agenda: Vec<KnowledgeAgendaItem>,
    /// Capture targets.
    pub captures: Vec<KnowledgeCaptureTarget>,
    /// Search records.
    pub search: Vec<KnowledgeSearchRecord>,
    /// Graph edges.
    pub graph: Vec<KnowledgeGraphEdge>,
}

/// Stable knowledge diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum KnowledgeIssueCode {
    /// No documents were supplied.
    EmptyDocuments,
    /// A document ID is duplicated.
    DuplicateDocument,
    /// A heading is malformed.
    MalformedHeading,
    /// A tag label is invalid.
    InvalidTag,
    /// A link references a missing document.
    MissingLinkTarget,
    /// An agenda date range is invalid.
    BadDateRange,
    /// A capture target cannot accept writes.
    FailedCaptureTarget,
    /// Search data is required but empty.
    EmptySearch,
}

/// Deterministic knowledge diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeIssue {
    /// Stable issue code.
    pub code: KnowledgeIssueCode,
    /// Affected record ID or logical field.
    pub subject: String,
    /// Human-readable diagnostic.
    pub message: String,
}

impl KnowledgeIssue {
    fn new(
        code: KnowledgeIssueCode,
        subject: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            subject: subject.into(),
            message: message.into(),
        }
    }
}

/// Panel-ready knowledge workflow data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgePanels {
    /// Outline rows `(document title, heading title, level)`.
    pub outline: Vec<(String, String, u8)>,
    /// Capture target labels that are writable.
    pub capture_targets: Vec<String>,
    /// Tag labels mapped to document IDs.
    pub tags: std::collections::BTreeMap<String, Vec<String>>,
    /// Backlink target IDs mapped to source IDs.
    pub backlinks: std::collections::BTreeMap<String, Vec<String>>,
    /// Agenda item labels.
    pub agenda: Vec<String>,
    /// Markdown preview bodies by document ID.
    pub markdown: std::collections::BTreeMap<String, String>,
    /// Search records by document ID.
    pub search: std::collections::BTreeMap<String, String>,
    /// Graph adjacency by source ID.
    pub graph: std::collections::BTreeMap<String, Vec<String>>,
}

impl KnowledgePanels {
    /// Returns the canonical panel IDs used by the workflow composition.
    #[must_use]
    pub fn panel_ids() -> Vec<&'static str> {
        vec![
            PANEL_OUTLINE,
            PANEL_CAPTURE,
            PANEL_TAGS,
            PANEL_BACKLINKS,
            PANEL_AGENDA,
            PANEL_MARKDOWN,
            PANEL_SEARCH,
            PANEL_GRAPH,
        ]
    }
}

/// Knowledge workflow build result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeWorkflowBuild {
    /// Panel data safe to render.
    pub panels: KnowledgePanels,
    /// Deterministic diagnostics.
    pub issues: Vec<KnowledgeIssue>,
}

impl KnowledgeWorkflowBuild {
    /// Returns true when the workspace has no diagnostics.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }
}

/// Builds deterministic panel models from adapter input.
#[must_use]
pub fn build_knowledge_workflow(input: &KnowledgeWorkspaceInput) -> KnowledgeWorkflowBuild {
    let issues = validate_workspace(input);
    let panels = build_panels(input);
    KnowledgeWorkflowBuild { panels, issues }
}

fn validate_workspace(input: &KnowledgeWorkspaceInput) -> Vec<KnowledgeIssue> {
    let mut issues = Vec::new();
    let document_ids = document_id_set(&input.documents);
    debug_assert!(document_ids.len() <= input.documents.len());
    debug_assert!(issues.len() <= issues.capacity());
    if input.documents.is_empty() {
        issues.push(KnowledgeIssue::new(
            KnowledgeIssueCode::EmptyDocuments,
            "documents",
            "at least one document is required",
        ));
    }
    issues.extend(duplicate_document_issues(&input.documents));
    issues.extend(heading_issues(&input.headings, &document_ids));
    issues.extend(tag_issues(&input.tags, &document_ids));
    issues.extend(backlink_issues(&input.backlinks, &document_ids));
    issues.extend(agenda_issues(&input.agenda, &document_ids));
    issues.extend(capture_issues(&input.captures));
    if input.search.is_empty() {
        issues.push(KnowledgeIssue::new(
            KnowledgeIssueCode::EmptySearch,
            "search",
            "search records are required for the knowledge workflow",
        ));
    }
    debug_assert!(issues.len() <= issues.capacity());
    issues
}

fn document_id_set(documents: &[KnowledgeDocument]) -> std::collections::BTreeSet<String> {
    documents
        .iter()
        .map(|document| document.id.clone())
        .collect()
}

fn duplicate_document_issues(documents: &[KnowledgeDocument]) -> Vec<KnowledgeIssue> {
    let mut seen = std::collections::BTreeSet::new();
    let mut issues = Vec::with_capacity(documents.len());
    for document in documents {
        if !seen.insert(document.id.clone()) {
            issues.push(KnowledgeIssue::new(
                KnowledgeIssueCode::DuplicateDocument,
                document.id.clone(),
                "duplicate document ID",
            ));
        }
    }
    issues
}

fn heading_issues(
    headings: &[KnowledgeHeading],
    document_ids: &std::collections::BTreeSet<String>,
) -> Vec<KnowledgeIssue> {
    headings
        .iter()
        .filter(|heading| {
            heading.title.trim().is_empty()
                || heading.level == 0
                || !document_ids.contains(&heading.document_id)
        })
        .map(|heading| {
            KnowledgeIssue::new(
                KnowledgeIssueCode::MalformedHeading,
                heading.document_id.clone(),
                "heading must reference a document, have text, and use level >= 1",
            )
        })
        .collect()
}

fn tag_issues(
    tags: &[KnowledgeTag],
    document_ids: &std::collections::BTreeSet<String>,
) -> Vec<KnowledgeIssue> {
    tags.iter()
        .filter(|tag| {
            !tag.label.starts_with(TAG_PREFIX) || !document_ids.contains(&tag.document_id)
        })
        .map(|tag| {
            KnowledgeIssue::new(
                KnowledgeIssueCode::InvalidTag,
                tag.label.clone(),
                "tag must start with # and reference an existing document",
            )
        })
        .collect()
}

fn backlink_issues(
    backlinks: &[KnowledgeBacklink],
    document_ids: &std::collections::BTreeSet<String>,
) -> Vec<KnowledgeIssue> {
    backlinks
        .iter()
        .filter(|link| {
            !document_ids.contains(&link.source_id) || !document_ids.contains(&link.target_id)
        })
        .map(|link| {
            KnowledgeIssue::new(
                KnowledgeIssueCode::MissingLinkTarget,
                format!("{}->{}", link.source_id, link.target_id),
                "backlink source and target must exist",
            )
        })
        .collect()
}

fn agenda_issues(
    agenda: &[KnowledgeAgendaItem],
    document_ids: &std::collections::BTreeSet<String>,
) -> Vec<KnowledgeIssue> {
    agenda
        .iter()
        .filter(|item| {
            !document_ids.contains(&item.document_id)
                || !is_iso_date(&item.start)
                || item
                    .end
                    .as_ref()
                    .is_some_and(|end| !is_iso_date(end) || end < &item.start)
        })
        .map(|item| {
            KnowledgeIssue::new(
                KnowledgeIssueCode::BadDateRange,
                item.title.clone(),
                "agenda item must reference a document and use an ordered YYYY-MM-DD date range",
            )
        })
        .collect()
}

fn capture_issues(captures: &[KnowledgeCaptureTarget]) -> Vec<KnowledgeIssue> {
    captures
        .iter()
        .filter(|target| !target.writable)
        .map(|target| {
            KnowledgeIssue::new(
                KnowledgeIssueCode::FailedCaptureTarget,
                target.id.clone(),
                "capture target is not writable by the application adapter",
            )
        })
        .collect()
}

fn build_panels(input: &KnowledgeWorkspaceInput) -> KnowledgePanels {
    let titles = input
        .documents
        .iter()
        .map(|document| (document.id.clone(), document.title.clone()))
        .collect::<std::collections::BTreeMap<_, _>>();
    let panels = KnowledgePanels {
        outline: input
            .headings
            .iter()
            .filter_map(|heading| {
                let title = titles.get(&heading.document_id)?;
                Some((title.clone(), heading.title.clone(), heading.level))
            })
            .collect(),
        capture_targets: input
            .captures
            .iter()
            .filter(|target| target.writable)
            .map(|target| target.label.clone())
            .collect(),
        tags: group_pairs(
            input
                .tags
                .iter()
                .map(|tag| (tag.label.clone(), tag.document_id.clone())),
        ),
        backlinks: group_pairs(
            input
                .backlinks
                .iter()
                .map(|link| (link.target_id.clone(), link.source_id.clone())),
        ),
        agenda: input
            .agenda
            .iter()
            .map(|item| format!("{} {}", item.start, item.title))
            .collect(),
        markdown: input
            .documents
            .iter()
            .map(|document| (document.id.clone(), document.body.clone()))
            .collect(),
        search: input
            .search
            .iter()
            .map(|record| (record.document_id.clone(), record.text.clone()))
            .collect(),
        graph: group_pairs(
            input
                .graph
                .iter()
                .map(|edge| (edge.source_id.clone(), edge.target_id.clone())),
        ),
    };
    debug_assert!(panels.markdown.len() <= input.documents.len());
    debug_assert!(panels.search.len() <= input.search.len());
    panels
}

fn group_pairs<I>(pairs: I) -> std::collections::BTreeMap<String, Vec<String>>
where
    I: IntoIterator<Item = (String, String)>,
{
    let mut grouped: std::collections::BTreeMap<String, Vec<String>> =
        std::collections::BTreeMap::new();
    for (key, value) in pairs {
        grouped.entry(key).or_default().push(value);
    }
    grouped
}

fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7) || byte.is_ascii_digit())
}

#[cfg(test)]
mod tests {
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
        assert_eq!(build.panels.graph.get(DOC), Some(&vec![OTHER.to_string()]));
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
        input
            .agenda
            .push(KnowledgeAgendaItem::new(DOC, "Bad", "2026-99").with_end("2025-01-01"));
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
        assert_issue(&build, KnowledgeIssueCode::BadDateRange);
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

    fn valid_workspace() -> KnowledgeWorkspaceInput {
        KnowledgeWorkspaceInput {
            documents: vec![
                KnowledgeDocument::new(DOC, "Doc", "Body"),
                KnowledgeDocument::new(OTHER, "Other", "Other body"),
            ],
            headings: vec![KnowledgeHeading::new(DOC, "Heading", 1)],
            tags: vec![KnowledgeTag::new(DOC, "#tag")],
            backlinks: vec![KnowledgeBacklink::new(OTHER, DOC)],
            agenda: vec![KnowledgeAgendaItem::new(DOC, "Review", "2026-06-11")],
            captures: vec![KnowledgeCaptureTarget::new("inbox", "Inbox", true)],
            search: vec![KnowledgeSearchRecord::new(DOC, "Doc Heading Body")],
            graph: vec![KnowledgeGraphEdge::new(DOC, OTHER)],
        }
    }

    fn assert_issue(build: &KnowledgeWorkflowBuild, code: KnowledgeIssueCode) {
        assert!(build.issues.iter().any(|issue| issue.code == code));
    }
}
