use super::DocumentId;
use super::KnowledgeWorkspaceInput;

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
