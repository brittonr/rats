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

mod assembly;
pub use assembly::{KnowledgePanels, KnowledgeWorkflowBuild, build_knowledge_workflow};

semantic_string_id! {
    /// Stable identity for a document in a knowledge workspace.
    ///
    /// ```compile_fail
    /// use ratcore::{knowledge_kit::DocumentId, showcase_fixtures::FixtureId};
    /// let fixture = FixtureId::new("doc");
    /// let _: DocumentId = fixture;
    /// ```
    pub struct DocumentId;
}

/// Normalized document supplied by an application adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeDocument {
    /// Stable document ID.
    pub id: DocumentId,
    /// Display title.
    pub title: String,
    /// Raw or rendered body text owned by the application.
    pub body: String,
}

impl KnowledgeDocument {
    /// Creates a normalized document.
    #[must_use]
    pub fn new(
        id: impl Into<DocumentId>,
        title: impl Into<String>,
        body: impl Into<String>,
    ) -> Self {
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
    pub document_id: DocumentId,
    /// Heading text.
    pub title: String,
    /// Nesting level, starting at one.
    pub level: u8,
}

impl KnowledgeHeading {
    /// Creates a heading.
    #[must_use]
    pub fn new(document_id: impl Into<DocumentId>, title: impl Into<String>, level: u8) -> Self {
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
    pub document_id: DocumentId,
    /// Tag label, including the `#` prefix.
    pub label: String,
}

impl KnowledgeTag {
    /// Creates a tag assignment.
    #[must_use]
    pub fn new(document_id: impl Into<DocumentId>, label: impl Into<String>) -> Self {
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
    pub source_id: DocumentId,
    /// Target document ID.
    pub target_id: DocumentId,
}

impl KnowledgeBacklink {
    /// Creates a backlink edge.
    #[must_use]
    pub fn new(source_id: impl Into<DocumentId>, target_id: impl Into<DocumentId>) -> Self {
        Self {
            source_id: source_id.into(),
            target_id: target_id.into(),
        }
    }
}

/// Raw agenda DTO preserving configured date text for diagnostics and recovery.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawKnowledgeAgendaItem {
    /// Owning document ID.
    pub document_id: DocumentId,
    /// Item title.
    pub title: String,
    /// Unvalidated inclusive start date text.
    pub start: String,
    /// Unvalidated optional inclusive end date text.
    pub end: Option<String>,
}

impl RawKnowledgeAgendaItem {
    /// Creates a raw agenda DTO without accepting it into operational state.
    #[must_use]
    pub fn new(
        document_id: impl Into<DocumentId>,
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

    /// Sets unvalidated end-date text.
    #[must_use]
    pub fn with_end(mut self, end: impl Into<String>) -> Self {
        self.end = Some(end.into());
        self
    }

    /// Atomically validates the complete raw record.
    pub fn validate(&self) -> Result<KnowledgeAgendaItem, KnowledgeAgendaDateError> {
        let start = crate::caldate::CalDate::parse(&self.start).map_err(|source| {
            KnowledgeAgendaDateError::InvalidDate {
                field: "start",
                source,
            }
        })?;
        let end = self
            .end
            .as_deref()
            .map(crate::caldate::CalDate::parse)
            .transpose()
            .map_err(|source| KnowledgeAgendaDateError::InvalidDate {
                field: "end",
                source,
            })?;
        KnowledgeAgendaItem::new(self.document_id.clone(), self.title.clone(), start)
            .with_optional_end(end)
    }
}

/// Validated normalized agenda item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeAgendaItem {
    /// Owning document ID.
    pub document_id: DocumentId,
    /// Item title.
    pub title: String,
    /// Inclusive canonical start date.
    pub start: crate::caldate::CalDate,
    /// Optional inclusive canonical end date.
    pub end: Option<crate::caldate::CalDate>,
}

impl KnowledgeAgendaItem {
    /// Creates an agenda item with one validated date.
    #[must_use]
    pub fn new(
        document_id: impl Into<DocumentId>,
        title: impl Into<String>,
        start: crate::caldate::CalDate,
    ) -> Self {
        Self {
            document_id: document_id.into(),
            title: title.into(),
            start,
            end: None,
        }
    }

    /// Sets an ordered inclusive end date.
    pub fn with_end(self, end: crate::caldate::CalDate) -> Result<Self, KnowledgeAgendaDateError> {
        self.with_optional_end(Some(end))
    }

    fn with_optional_end(
        mut self,
        end: Option<crate::caldate::CalDate>,
    ) -> Result<Self, KnowledgeAgendaDateError> {
        if end.is_some_and(|value| value < self.start) {
            return Err(KnowledgeAgendaDateError::EndBeforeStart);
        }
        self.end = end;
        Ok(self)
    }
}

/// Deterministic raw agenda date conversion error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeAgendaDateError {
    /// One raw date field was malformed or impossible.
    InvalidDate {
        /// Raw field name.
        field: &'static str,
        /// Calendar validation error.
        source: crate::caldate::CalendarDateError,
    },
    /// Inclusive end date was earlier than the start date.
    EndBeforeStart,
}

impl std::fmt::Display for KnowledgeAgendaDateError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidDate { field, source } => {
                write!(formatter, "invalid agenda {field}: {source}")
            }
            Self::EndBeforeStart => {
                formatter.write_str("agenda end date must not precede start date")
            }
        }
    }
}

impl std::error::Error for KnowledgeAgendaDateError {}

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
    pub document_id: DocumentId,
    /// Searchable title or snippet.
    pub text: String,
}

impl KnowledgeSearchRecord {
    /// Creates a search record.
    #[must_use]
    pub fn new(document_id: impl Into<DocumentId>, text: impl Into<String>) -> Self {
        Self {
            document_id: document_id.into(),
            text: text.into(),
        }
    }
}

/// Graph edge between knowledge records.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KnowledgeGraphEdge {
    /// Source document ID.
    pub source_id: DocumentId,
    /// Target document ID.
    pub target_id: DocumentId,
}

impl KnowledgeGraphEdge {
    /// Creates a graph edge.
    #[must_use]
    pub fn new(source_id: impl Into<DocumentId>, target_id: impl Into<DocumentId>) -> Self {
        Self {
            source_id: source_id.into(),
            target_id: target_id.into(),
        }
    }
}

/// Display node in a read-only knowledge graph projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeGraphNode {
    /// Application-supplied document identity.
    pub id: DocumentId,
    /// Display label supplied with the current snapshot.
    pub label: String,
}

impl KnowledgeGraphNode {
    /// Creates one graph node without acquiring or translating its identity.
    #[must_use]
    pub fn new(id: impl Into<DocumentId>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// Normalized, deterministic model consumed by knowledge graph renderers.
///
/// Nodes are ordered by application identity. Duplicate nodes and edges are
/// collapsed, and edges with an absent endpoint are omitted. The workflow
/// build still reports those malformed source records as diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KnowledgeGraphModel {
    nodes: Vec<KnowledgeGraphNode>,
    edges: Vec<KnowledgeGraphEdge>,
}

impl KnowledgeGraphModel {
    /// Normalizes caller-supplied nodes and edges into renderer-safe topology.
    #[must_use]
    pub fn new(nodes: Vec<KnowledgeGraphNode>, edges: Vec<KnowledgeGraphEdge>) -> Self {
        let mut nodes_by_id = std::collections::BTreeMap::new();
        for node in nodes {
            nodes_by_id.entry(node.id.clone()).or_insert(node);
        }
        let nodes = nodes_by_id.into_values().collect::<Vec<_>>();
        let known_ids = nodes
            .iter()
            .map(|node| node.id.clone())
            .collect::<std::collections::BTreeSet<_>>();
        let mut edges = edges
            .into_iter()
            .filter(|edge| {
                known_ids.contains(&edge.source_id) && known_ids.contains(&edge.target_id)
            })
            .collect::<Vec<_>>();
        edges.sort();
        edges.dedup();
        Self { nodes, edges }
    }

    /// Builds a graph projection from one fresh application workspace snapshot.
    #[must_use]
    pub fn from_workspace(input: &KnowledgeWorkspaceInput) -> Self {
        Self::new(
            input
                .documents
                .iter()
                .map(|document| {
                    KnowledgeGraphNode::new(document.id.clone(), document.title.clone())
                })
                .collect(),
            input.graph.clone(),
        )
    }

    /// Returns normalized graph nodes in stable identity order.
    #[must_use]
    pub fn nodes(&self) -> &[KnowledgeGraphNode] {
        &self.nodes
    }

    /// Returns normalized directed edges in stable endpoint order.
    #[must_use]
    pub fn edges(&self) -> &[KnowledgeGraphEdge] {
        &self.edges
    }

    /// Looks up one graph node by application-supplied identity.
    #[must_use]
    pub fn node(&self, id: &DocumentId) -> Option<&KnowledgeGraphNode> {
        self.nodes.iter().find(|node| &node.id == id)
    }

    /// Returns stable outgoing neighbor identities.
    pub fn outgoing<'a>(
        &'a self,
        source: &'a DocumentId,
    ) -> impl Iterator<Item = &'a DocumentId> + 'a {
        self.edges
            .iter()
            .filter(move |edge| &edge.source_id == source)
            .map(|edge| &edge.target_id)
    }

    /// Returns stable incoming neighbor identities.
    pub fn incoming<'a>(
        &'a self,
        target: &'a DocumentId,
    ) -> impl Iterator<Item = &'a DocumentId> + 'a {
        self.edges
            .iter()
            .filter(move |edge| &edge.target_id == target)
            .map(|edge| &edge.source_id)
    }
}

/// Logical navigation request shared by graph renderer adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeGraphNavigation {
    /// Move to the following node in stable identity order.
    Next,
    /// Move to the preceding node in stable identity order.
    Previous,
    /// Move to the first node.
    First,
    /// Move to the last node.
    Last,
    /// Follow the first outgoing edge in stable endpoint order.
    Outgoing,
    /// Follow the first incoming edge in stable endpoint order.
    Incoming,
}

/// Renderer-neutral input accepted by a read-only knowledge graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeGraphInput {
    /// Apply logical graph navigation.
    Navigate(KnowledgeGraphNavigation),
    /// Request selection of the supplied current-snapshot identity.
    Select(DocumentId),
    /// Request activation of the currently selected identity.
    Activate,
}

/// Typed output emitted by a knowledge graph renderer.
///
/// The application remains the final validator and decides whether selection
/// or activation affects externally authoritative state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeGraphIntent {
    /// Propose a new selected document.
    SelectDocument {
        /// Application-supplied document identity.
        document_id: DocumentId,
    },
    /// Request opening or otherwise activating a document.
    ActivateDocument {
        /// Application-supplied document identity.
        document_id: DocumentId,
    },
}

/// Resolves a logical graph input against one immutable snapshot.
///
/// Unknown identities and navigation without a destination produce no intent;
/// no application document or edge is mutated.
#[must_use]
pub fn resolve_knowledge_graph_input(
    model: &KnowledgeGraphModel,
    selected: Option<&DocumentId>,
    input: KnowledgeGraphInput,
) -> Option<KnowledgeGraphIntent> {
    match input {
        KnowledgeGraphInput::Navigate(navigation) => {
            knowledge_graph_destination(model, selected, navigation)
                .map(|document_id| KnowledgeGraphIntent::SelectDocument { document_id })
        }
        KnowledgeGraphInput::Select(document_id) => model
            .node(&document_id)
            .map(|_| KnowledgeGraphIntent::SelectDocument { document_id }),
        KnowledgeGraphInput::Activate => selected
            .filter(|document_id| model.node(document_id).is_some())
            .cloned()
            .map(|document_id| KnowledgeGraphIntent::ActivateDocument { document_id }),
    }
}

/// Finds the destination for logical graph navigation.
#[must_use]
pub fn knowledge_graph_destination(
    model: &KnowledgeGraphModel,
    selected: Option<&DocumentId>,
    navigation: KnowledgeGraphNavigation,
) -> Option<DocumentId> {
    let nodes = model.nodes();
    match navigation {
        KnowledgeGraphNavigation::First => nodes.first().map(|node| node.id.clone()),
        KnowledgeGraphNavigation::Last => nodes.last().map(|node| node.id.clone()),
        KnowledgeGraphNavigation::Next => ordered_destination(nodes, selected, true),
        KnowledgeGraphNavigation::Previous => ordered_destination(nodes, selected, false),
        KnowledgeGraphNavigation::Outgoing => selected
            .and_then(|document_id| model.outgoing(document_id).next())
            .cloned(),
        KnowledgeGraphNavigation::Incoming => selected
            .and_then(|document_id| model.incoming(document_id).next())
            .cloned(),
    }
}

fn ordered_destination(
    nodes: &[KnowledgeGraphNode],
    selected: Option<&DocumentId>,
    forward: bool,
) -> Option<DocumentId> {
    if nodes.is_empty() {
        return None;
    }
    let selected_index =
        selected.and_then(|document_id| nodes.iter().position(|node| &node.id == document_id));
    let index = match (selected_index, forward) {
        (Some(index), true) => (index + 1) % nodes.len(),
        (Some(0), false) | (None, false) => nodes.len() - 1,
        (Some(index), false) => index - 1,
        (None, true) => 0,
    };
    Some(nodes[index].id.clone())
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
    /// A backlink references a missing document.
    MissingLinkTarget,
    /// A graph edge references a missing document.
    MissingGraphNode,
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

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
