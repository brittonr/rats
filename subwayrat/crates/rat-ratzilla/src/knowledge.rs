//! Read-only Subwayrat adapter for the shared knowledge-workflow projection.
//!
//! Ratcore owns identities, topology, validation, search facts, and typed
//! intents. This module owns terminal layout, local focus, viewport, hit rows,
//! Ratatui rendering, and bounded browser-fixture state.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Paragraph};
use ratcore::knowledge_kit::{
    DocumentId, KnowledgeGraphInput, KnowledgeGraphIntent, KnowledgeGraphNavigation,
    KnowledgePanels, KnowledgeWorkspaceInput, build_knowledge_workflow,
    resolve_knowledge_graph_input,
};

const MIN_COLUMNS: u16 = 40;
const MIN_ROWS: u16 = 12;
const MIN_RENDER_ROWS: u16 = 7;
const PANEL_COUNT: usize = 8;
const GRAPH_HIT_ROW_START: u16 = 2;
const SEARCH_QUERY: &str = "doc";

/// Renderer-owned focus target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeFocus {
    Panels,
    Graph,
}

/// Logical input accepted by the read-only adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KnowledgeAction {
    NextPanel {
        generation: u64,
    },
    PreviousPanel {
        generation: u64,
    },
    FocusGraph {
        generation: u64,
    },
    Navigate {
        navigation: KnowledgeGraphNavigation,
        generation: u64,
    },
    Activate {
        generation: u64,
    },
    Select {
        document_id: DocumentId,
        generation: u64,
    },
    Pointer {
        column: u16,
        row: u16,
        generation: u64,
    },
    Resize {
        columns: u16,
        rows: u16,
        next_generation: u64,
    },
}

/// Stable adapter diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeDiagnostic {
    EmptyOrMalformedFixture,
    DuplicateOrMalformedFixture,
    NarrowGeometry,
    StaleGeneration,
    DisabledInteraction,
    MissingTarget,
    PointerOutOfBounds,
}

impl KnowledgeDiagnostic {
    /// Stable user-facing label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::EmptyOrMalformedFixture => "knowledge fixture is empty or malformed",
            Self::DuplicateOrMalformedFixture => {
                "knowledge fixture has duplicate or malformed facts"
            }
            Self::NarrowGeometry => "knowledge viewport is narrower than the bounded minimum",
            Self::StaleGeneration => "knowledge input used a stale measurement generation",
            Self::DisabledInteraction => "knowledge target is disabled",
            Self::MissingTarget => "knowledge target is absent from the current snapshot",
            Self::PointerOutOfBounds => "knowledge pointer is outside current hit rows",
        }
    }
}

/// Accepted or rejected local transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnowledgeTransition {
    Accepted,
    Rejected(KnowledgeDiagnostic),
}

/// Evidence that existing Subwayrat component contracts were used where their
/// inputs match the shared projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeComponentFacts {
    pub outline_heading_count: usize,
    pub formatted_tags: String,
    pub backlink_count: usize,
    pub fuzzy_match_count: usize,
}

/// Read-only renderer adapter. It never stores an effect callback or writer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnowledgeWorkflowAdapter {
    input: KnowledgeWorkspaceInput,
    pub panels: KnowledgePanels,
    pub component_facts: KnowledgeComponentFacts,
    pub selected_document: Option<DocumentId>,
    pub selected_panel: usize,
    pub focus: KnowledgeFocus,
    pub viewport_offset: usize,
    pub columns: u16,
    pub rows: u16,
    pub measurement_generation: u64,
    pub interactions_enabled: bool,
    pub last_intent: Option<KnowledgeGraphIntent>,
    pub last_diagnostic: Option<KnowledgeDiagnostic>,
    pub authorized_effects: u64,
}

impl KnowledgeWorkflowAdapter {
    /// Build from one immutable application-supplied snapshot.
    pub fn try_new(
        input: KnowledgeWorkspaceInput,
        columns: u16,
        rows: u16,
        measurement_generation: u64,
    ) -> Result<Self, KnowledgeDiagnostic> {
        if columns < MIN_COLUMNS || rows < MIN_ROWS || measurement_generation == 0 {
            return Err(KnowledgeDiagnostic::NarrowGeometry);
        }
        let build = build_knowledge_workflow(&input);
        if !build.is_valid() {
            let duplicate = build
                .issues
                .iter()
                .any(|issue| format!("{:?}", issue.code).contains("Duplicate"));
            return Err(if duplicate {
                KnowledgeDiagnostic::DuplicateOrMalformedFixture
            } else {
                KnowledgeDiagnostic::EmptyOrMalformedFixture
            });
        }
        let selected_document = build
            .panels
            .graph_model
            .nodes()
            .first()
            .map(|node| node.id.clone());
        let component_facts = component_facts(&input, &build.panels, selected_document.as_ref());
        Ok(Self {
            input,
            panels: build.panels,
            component_facts,
            selected_document,
            selected_panel: 0,
            focus: KnowledgeFocus::Panels,
            viewport_offset: 0,
            columns,
            rows,
            measurement_generation,
            interactions_enabled: true,
            last_intent: None,
            last_diagnostic: None,
            authorized_effects: 0,
        })
    }

    /// Build the checked synthetic showcase fixture.
    #[must_use]
    pub fn fixture() -> Self {
        Self::try_new(
            ratcore::showcase_fixtures::built_in_knowledge_workspace(),
            80,
            24,
            1,
        )
        .expect("built-in knowledge fixture must remain valid")
    }

    /// Enable or disable local interaction without changing document state.
    pub fn set_interactions_enabled(&mut self, enabled: bool) {
        self.interactions_enabled = enabled;
    }

    /// Apply one logical action atomically.
    pub fn apply(&mut self, action: KnowledgeAction) -> KnowledgeTransition {
        let generation = action_generation(&action);
        // A resize adopts a newer measurement generation, which may skip some (the fixture
        // shares its generation with this model); every other action must name the current one.
        let is_current = match &action {
            KnowledgeAction::Resize {
                next_generation, ..
            } => *next_generation > self.measurement_generation,
            _ => generation == self.measurement_generation,
        };
        if !is_current {
            return self.reject(KnowledgeDiagnostic::StaleGeneration);
        }
        if !self.interactions_enabled && !matches!(action, KnowledgeAction::Resize { .. }) {
            return self.reject(KnowledgeDiagnostic::DisabledInteraction);
        }
        match action {
            KnowledgeAction::NextPanel { .. } => {
                self.selected_panel = (self.selected_panel + 1) % PANEL_COUNT;
                self.focus = KnowledgeFocus::Panels;
                self.accept(None)
            }
            KnowledgeAction::PreviousPanel { .. } => {
                self.selected_panel = self
                    .selected_panel
                    .checked_sub(1)
                    .unwrap_or(PANEL_COUNT - 1);
                self.focus = KnowledgeFocus::Panels;
                self.accept(None)
            }
            KnowledgeAction::FocusGraph { .. } => {
                self.focus = KnowledgeFocus::Graph;
                self.accept(None)
            }
            KnowledgeAction::Navigate { navigation, .. } => {
                self.resolve(KnowledgeGraphInput::Navigate(navigation))
            }
            KnowledgeAction::Activate { .. } => self.resolve(KnowledgeGraphInput::Activate),
            KnowledgeAction::Select { document_id, .. } => {
                self.resolve(KnowledgeGraphInput::Select(document_id))
            }
            KnowledgeAction::Pointer { column, row, .. } => self.apply_pointer(column, row),
            KnowledgeAction::Resize {
                columns,
                rows,
                next_generation,
            } => {
                if columns < MIN_COLUMNS || rows < MIN_ROWS {
                    return self.reject(KnowledgeDiagnostic::NarrowGeometry);
                }
                self.columns = columns;
                self.rows = rows;
                self.measurement_generation = next_generation;
                self.viewport_offset = self.viewport_offset.min(PANEL_COUNT - 1);
                self.accept(None)
            }
        }
    }

    fn resolve(&mut self, input: KnowledgeGraphInput) -> KnowledgeTransition {
        let Some(intent) = resolve_knowledge_graph_input(
            &self.panels.graph_model,
            self.selected_document.as_ref(),
            input,
        ) else {
            return self.reject(KnowledgeDiagnostic::MissingTarget);
        };
        if let KnowledgeGraphIntent::SelectDocument { document_id } = &intent {
            self.selected_document = Some(document_id.clone());
        }
        self.focus = KnowledgeFocus::Graph;
        self.accept(Some(intent))
    }

    fn apply_pointer(&mut self, column: u16, row: u16) -> KnowledgeTransition {
        if column >= self.columns || row >= self.rows || row < GRAPH_HIT_ROW_START {
            return self.reject(KnowledgeDiagnostic::PointerOutOfBounds);
        }
        let index = usize::from(row - GRAPH_HIT_ROW_START);
        let Some(node) = self.panels.graph_model.nodes().get(index) else {
            return self.reject(KnowledgeDiagnostic::PointerOutOfBounds);
        };
        self.resolve(KnowledgeGraphInput::Select(node.id.clone()))
    }

    fn accept(&mut self, intent: Option<KnowledgeGraphIntent>) -> KnowledgeTransition {
        self.last_intent = intent;
        self.last_diagnostic = None;
        debug_assert_eq!(self.authorized_effects, 0);
        KnowledgeTransition::Accepted
    }

    fn reject(&mut self, diagnostic: KnowledgeDiagnostic) -> KnowledgeTransition {
        self.last_intent = None;
        self.last_diagnostic = Some(diagnostic);
        debug_assert_eq!(self.authorized_effects, 0);
        KnowledgeTransition::Rejected(diagnostic)
    }

    /// Stable browser marker for the last typed intent.
    #[must_use]
    pub fn intent_marker(&self) -> String {
        match &self.last_intent {
            Some(KnowledgeGraphIntent::SelectDocument { document_id }) => {
                format!("select:{document_id}")
            }
            Some(KnowledgeGraphIntent::ActivateDocument { document_id }) => {
                format!("activate:{document_id}")
            }
            None => "none".to_string(),
        }
    }

    /// Returns the selected application-owned document without mutating it.
    #[must_use]
    pub fn selected_document(&self) -> Option<&ratcore::knowledge_kit::KnowledgeDocument> {
        let selected = self.selected_document.as_ref()?;
        self.input
            .documents
            .iter()
            .find(|document| &document.id == selected)
    }
}

fn action_generation(action: &KnowledgeAction) -> u64 {
    match action {
        KnowledgeAction::NextPanel { generation }
        | KnowledgeAction::PreviousPanel { generation }
        | KnowledgeAction::FocusGraph { generation }
        | KnowledgeAction::Navigate { generation, .. }
        | KnowledgeAction::Activate { generation }
        | KnowledgeAction::Select { generation, .. }
        | KnowledgeAction::Pointer { generation, .. } => *generation,
        KnowledgeAction::Resize {
            next_generation, ..
        } => next_generation.saturating_sub(1),
    }
}

fn component_facts(
    input: &KnowledgeWorkspaceInput,
    panels: &KnowledgePanels,
    selected: Option<&DocumentId>,
) -> KnowledgeComponentFacts {
    let mut outline = rat_outline::OutlineState::with_syntax(rat_outline::HeadingSyntax::Markdown);
    let body = selected
        .and_then(|id| input.documents.iter().find(|document| &document.id == id))
        .map_or("", |document| document.body.as_str());
    outline.load_text(body);

    let tags = panels.tags.keys().cloned().collect::<Vec<_>>();
    let formatted_tags = rat_tags::format_tags(&tags);

    let backlinks = selected
        .and_then(|id| panels.backlinks.get(id))
        .map_or_else(Vec::new, |sources| {
            sources
                .iter()
                .map(|source| rat_backlinks::Backlink {
                    source_file: source.to_string(),
                    source_heading: None,
                    source_line: 1,
                    context_before: String::new(),
                    context_line: "shared backlink".to_string(),
                    context_after: String::new(),
                    link_text: "knowledge".to_string(),
                })
                .collect::<Vec<_>>()
        });
    let mut backlink_state = rat_backlinks::BacklinksState::new();
    if let Some(id) = selected {
        backlink_state.set_target(id.as_ref(), "selected", &backlinks);
    }

    let fuzzy_match_count = panels
        .search
        .values()
        .filter(|text| {
            rat_fuzzy::fuzzy_score(rat_fuzzy::FuzzyScoreInput {
                text,
                query: SEARCH_QUERY,
            })
            .is_some()
        })
        .count();

    KnowledgeComponentFacts {
        outline_heading_count: outline.headings.len(),
        formatted_tags,
        backlink_count: backlink_state.total_count(),
        fuzzy_match_count,
    }
}

/// Render implementation content with terminal-local geometry.
pub fn render_knowledge_workflow(
    frame: &mut Frame<'_>,
    area: Rect,
    adapter: &KnowledgeWorkflowAdapter,
) {
    if area.width < MIN_COLUMNS || area.height < MIN_RENDER_ROWS {
        frame.render_widget(
            Paragraph::new("knowledge.workflow bounded narrow fallback")
                .block(Block::bordered().title("knowledge diagnostic")),
            area,
        );
        return;
    }
    if area.height < MIN_ROWS {
        let selected = adapter
            .selected_document()
            .map_or("none", |document| document.title.as_str());
        let body = adapter
            .selected_document()
            .map_or("none", |document| document.body.as_str())
            .replace('\n', " / ");
        frame.render_widget(
            Paragraph::new(vec![
                Line::from(format!(
                    "selected={selected} panel={} intent={}",
                    KnowledgePanels::panel_ids()[adapter.selected_panel],
                    adapter.intent_marker()
                )),
                Line::from(format!(
                    "capture={} outline={} tags={}",
                    adapter.panels.capture_targets.join(","),
                    adapter.component_facts.outline_heading_count,
                    adapter.component_facts.formatted_tags
                )),
                Line::from(format!(
                    "backlinks={} agenda={}",
                    adapter.component_facts.backlink_count,
                    adapter.panels.agenda.join(",")
                )),
                Line::from(format!("markdown={body}")),
                Line::from(format!(
                    "graph-nodes={} intent={} authorized-effects=0",
                    adapter.panels.graph_model.nodes().len(),
                    adapter.intent_marker()
                )),
            ])
            .block(Block::bordered().title("knowledge.workflow")),
            area,
        );
        return;
    }
    let rows = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(6),
        Constraint::Length(3),
    ])
    .split(area);
    let selected = adapter
        .selected_document()
        .map_or("none", |document| document.title.as_str());
    frame.render_widget(
        Paragraph::new(format!(
            "selected={selected} panel={} focus={:?} generation={} effects={}",
            KnowledgePanels::panel_ids()[adapter.selected_panel],
            adapter.focus,
            adapter.measurement_generation,
            adapter.authorized_effects
        ))
        .block(Block::bordered().title("knowledge.workflow")),
        rows[0],
    );

    let columns =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).split(rows[1]);
    let left = vec![
        Line::from(format!(
            "capture: {}",
            adapter.panels.capture_targets.join(", ")
        )),
        Line::from(format!(
            "outline: {}",
            adapter
                .panels
                .outline
                .iter()
                .map(|(document, heading, level)| format!("{document}>{heading}@{level}"))
                .collect::<Vec<_>>()
                .join(", ")
        )),
        Line::from(format!("tags: {}", adapter.component_facts.formatted_tags)),
        Line::from(format!(
            "backlinks: {}",
            adapter.component_facts.backlink_count
        )),
        Line::from(format!("agenda: {}", adapter.panels.agenda.join(", "))),
    ];
    frame.render_widget(
        Paragraph::new(left).block(Block::bordered().title("Subwayrat panels")),
        columns[0],
    );

    let body = adapter
        .selected_document()
        .map_or("none", |document| document.body.as_str());
    let graph = adapter
        .panels
        .graph_model
        .nodes()
        .iter()
        .map(|node| node.label.as_str())
        .collect::<Vec<_>>()
        .join(" -> ");
    let right = vec![
        Line::from(format!("markdown: {}", body.replace('\n', " / "))),
        Line::from(format!(
            "search: {} fuzzy matches",
            adapter.component_facts.fuzzy_match_count
        )),
        Line::from(format!(
            "graph: {graph} edges={}",
            adapter.panels.graph_model.edges().len()
        )),
        Line::from(format!("intent: {}", adapter.intent_marker())),
    ];
    frame.render_widget(
        Paragraph::new(right).block(Block::bordered().title("Preview and graph")),
        columns[1],
    );

    let diagnostic = adapter.last_diagnostic.map_or_else(
        || "diagnostic=none".to_string(),
        |diagnostic| format!("diagnostic={}", diagnostic.label()),
    );
    frame.render_widget(
        Paragraph::new(format!(
            "{diagnostic} authorized-document/filesystem/network/clipboard/uri-effects=0"
        ))
        .style(Style::default().fg(Color::Yellow))
        .block(Block::bordered()),
        rows[2],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    #[test]
    fn fixture_exposes_all_shared_panels_and_component_facts() {
        let adapter = KnowledgeWorkflowAdapter::fixture();
        assert_eq!(KnowledgePanels::panel_ids().len(), PANEL_COUNT);
        assert_eq!(adapter.panels.capture_targets, ["Inbox"]);
        assert!(adapter.component_facts.outline_heading_count > 0);
        assert_eq!(adapter.component_facts.formatted_tags, ":#tag:");
        assert_eq!(adapter.component_facts.backlink_count, 1);
        assert!(adapter.component_facts.fuzzy_match_count > 0);
    }

    #[test]
    fn empty_duplicate_and_malformed_fixtures_fail_closed() {
        assert_eq!(
            KnowledgeWorkflowAdapter::try_new(KnowledgeWorkspaceInput::default(), 80, 24, 1),
            Err(KnowledgeDiagnostic::EmptyOrMalformedFixture)
        );
        let mut duplicate = ratcore::showcase_fixtures::built_in_knowledge_workspace();
        duplicate.documents.push(duplicate.documents[0].clone());
        assert_eq!(
            KnowledgeWorkflowAdapter::try_new(duplicate, 80, 24, 1),
            Err(KnowledgeDiagnostic::DuplicateOrMalformedFixture)
        );
    }

    #[test]
    fn navigation_and_activation_emit_intents_only() {
        let mut adapter = KnowledgeWorkflowAdapter::fixture();
        assert_eq!(
            adapter.apply(KnowledgeAction::Navigate {
                navigation: KnowledgeGraphNavigation::Next,
                generation: 1,
            }),
            KnowledgeTransition::Accepted
        );
        assert_eq!(adapter.intent_marker(), "select:other");
        assert_eq!(
            adapter.apply(KnowledgeAction::Activate { generation: 1 }),
            KnowledgeTransition::Accepted
        );
        assert_eq!(adapter.intent_marker(), "activate:other");
        assert_eq!(adapter.authorized_effects, 0);
        assert_eq!(adapter.input.documents[0].body, "# Heading\nBody");
    }

    #[test]
    fn pointer_selects_current_hit_row_and_rejects_out_of_bounds() {
        let mut adapter = KnowledgeWorkflowAdapter::fixture();
        assert_eq!(
            adapter.apply(KnowledgeAction::Pointer {
                column: 1,
                row: 3,
                generation: 1,
            }),
            KnowledgeTransition::Accepted
        );
        assert_eq!(adapter.intent_marker(), "select:other");
        let accepted = adapter.clone();
        assert_eq!(
            adapter.apply(KnowledgeAction::Pointer {
                column: 90,
                row: 3,
                generation: 1,
            }),
            KnowledgeTransition::Rejected(KnowledgeDiagnostic::PointerOutOfBounds)
        );
        assert_eq!(adapter.selected_document, accepted.selected_document);
    }

    #[test]
    fn stale_disabled_missing_and_narrow_inputs_preserve_state() {
        let mut adapter = KnowledgeWorkflowAdapter::fixture();
        let accepted = adapter.clone();
        assert_eq!(
            adapter.apply(KnowledgeAction::Activate { generation: 0 }),
            KnowledgeTransition::Rejected(KnowledgeDiagnostic::StaleGeneration)
        );
        assert_eq!(adapter.selected_document, accepted.selected_document);
        adapter.set_interactions_enabled(false);
        assert_eq!(
            adapter.apply(KnowledgeAction::Activate { generation: 1 }),
            KnowledgeTransition::Rejected(KnowledgeDiagnostic::DisabledInteraction)
        );
        adapter.set_interactions_enabled(true);
        assert_eq!(
            adapter.apply(KnowledgeAction::Select {
                document_id: DocumentId::new("missing"),
                generation: 1,
            }),
            KnowledgeTransition::Rejected(KnowledgeDiagnostic::MissingTarget)
        );
        assert_eq!(
            adapter.apply(KnowledgeAction::Resize {
                columns: 20,
                rows: 5,
                next_generation: 2,
            }),
            KnowledgeTransition::Rejected(KnowledgeDiagnostic::NarrowGeometry)
        );
        assert_eq!(adapter.columns, 80);
        assert_eq!(adapter.measurement_generation, 1);
    }

    #[test]
    fn resize_advances_measurement_generation() {
        let mut adapter = KnowledgeWorkflowAdapter::fixture();
        assert_eq!(
            adapter.apply(KnowledgeAction::Resize {
                columns: 100,
                rows: 30,
                next_generation: 2,
            }),
            KnowledgeTransition::Accepted
        );
        assert_eq!((adapter.columns, adapter.rows), (100, 30));
        assert_eq!(adapter.measurement_generation, 2);
    }

    #[test]
    fn normal_buffer_contains_real_workflow_data_and_zero_effects() {
        let adapter = KnowledgeWorkflowAdapter::fixture();
        let backend = TestBackend::new(100, 30);
        let mut terminal = Terminal::new(backend).expect("backend");
        terminal
            .draw(|frame| render_knowledge_workflow(frame, frame.area(), &adapter))
            .expect("render");
        let text = buffer_text(terminal.backend().buffer());
        for expected in [
            "knowledge.workflow",
            "capture: Inbox",
            "outline: Document>Heading@1",
            "tags: :#tag:",
            "agenda: 2026-06-11 Review",
            "markdown: # Heading / Body",
            "graph: Document -> Other",
            "authorized-document/filesystem/network/clipboard/uri-effects=0",
        ] {
            assert!(text.contains(expected), "missing {expected}: {text}");
        }
    }

    #[test]
    fn narrow_buffer_uses_explicit_fallback() {
        let adapter = KnowledgeWorkflowAdapter::fixture();
        let backend = TestBackend::new(30, 8);
        let mut terminal = Terminal::new(backend).expect("backend");
        terminal
            .draw(|frame| render_knowledge_workflow(frame, frame.area(), &adapter))
            .expect("render");
        assert!(buffer_text(terminal.backend().buffer()).contains("knowledge.workflow bounded"));
    }

    fn buffer_text(buffer: &ratatui::buffer::Buffer) -> String {
        buffer
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<Vec<_>>()
            .join("")
    }
}
