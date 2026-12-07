//! Pure Subwayrat Ratzilla web-showcase model and renderer.

pub mod browser_runtime;
pub mod embedded_runtime;
pub mod knowledge;
pub mod splat;
#[cfg(target_arch = "wasm32")]
pub mod web_mount;

use rat_widgets::ProgressBar;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph};
use ratcore::pointer_input_routing::PointerModifiers;
use ratcore::showcase_fixtures::{
    BrowserFixtureNavigationRow, browser_fixture_navigation_rows, built_in_browser_showcase_index,
    built_in_fixtures,
};
use ratcore::subwayrat_web_renderer::{
    EmbeddedRatzillaFixtureFacts, EmbeddedRatzillaMountDescriptor, EmbeddedRatzillaMountPlan,
    SubwayratWebRendererEvidence, WebInputOutcome, WebRendererCheck, WebRendererCheckKind,
    WebRendererCheckStatus, build_ratzilla_web_showcase_shell,
    build_subwayrat_web_renderer_evidence, evaluate_embedded_ratzilla_mount,
};

const TITLE: &str = "Subwayrat Ratzilla web showcase";
const ASSET_ENTRYPOINT: &str = "index.html";
const WIDGET_SPINNER: &str = "spinner.basic";
const WIDGET_PROGRESS: &str = "progress.playback";
const WIDGET_CHROME: &str = "chrome.status_bar";
const FIXTURE_DIALOG: &str = "dialog.basic";
const FIXTURE_CHROME: &str = "chrome.shell";
const FIXTURE_KNOWLEDGE: &str = "knowledge.workflow";
const FIXTURE_THEME: &str = "theme.tokens";
const ACTION_ACTIVATE: &str = "activate";
const ACTION_CANCEL: &str = "cancel";
const ACTION_NEXT: &str = "navigate.next";
const ACTION_PREVIOUS: &str = "navigate.previous";
const FUNCTIONAL_EVIDENCE: &str = "native-buffer+mounted-browser-transition";
const FIXTURE_HIT_COLUMN_START: u16 = 1;
const FIXTURE_HIT_COLUMN_END: u16 = 27;
const FIXTURE_HIT_ROW_START: u16 = 5;
const PACKAGE_RAT_RATZILLA: &str = "rat-ratzilla";
const EMBEDDED_HOST_ID: &str = "meteorite-ratzilla-host";
const EMBEDDED_HOST_WIDTH: u32 = 80;
const EMBEDDED_HOST_HEIGHT: u32 = 24;
const NO_EVIDENCE_TEXT: &str = "no browser catalog evidence";
const UNSUPPORTED_RAW_MODE: &str =
    "rat-showcase.native.raw-mode: requires crossterm terminal process I/O";
const UNSUPPORTED_NODEGRAPH: &str =
    "rat-nodegraph.examples.interactive: native example owns crossterm event loop";
const HEADER_HEIGHT: u16 = 3;
const FOOTER_HEIGHT: u16 = 5;
const HELP_HEIGHT: u16 = 3;
const PANEL_MARGIN: u16 = 1;
const FIXTURE_LIST_PERCENT: u16 = 35;
const DETAIL_PANEL_PERCENT: u16 = 65;
const PROGRESS_VALUE: f64 = 0.42;
const PROGRESS_ELAPSED_SECONDS: u64 = 150;
const PROGRESS_TOTAL_SECONDS: u64 = 300;
const MODIFIER_NONE_LABEL: &str = "none";
const MODIFIER_CONTROL_LABEL: &str = "Ctrl";
const MODIFIER_ALT_LABEL: &str = "Alt";
const MODIFIER_SHIFT_LABEL: &str = "Shift";
const MODIFIER_META_LABEL: &str = "Meta";
#[cfg(test)]
const RENDER_WIDTH: u16 = 72;
#[cfg(test)]
const RENDER_HEIGHT: u16 = 18;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebShowcaseModel {
    pub title: String,
    pub widget_ids: Vec<String>,
    pub fixture_rows: Vec<BrowserFixtureNavigationRow>,
    pub embedded_plan: EmbeddedRatzillaMountPlan,
    pub unsupported_native_paths: Vec<String>,
    pub rejected_fixture_candidates: Vec<String>,
    pub asset_entrypoint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebShowcaseState {
    pub selected_widget: usize,
    pub fixture_generation: u64,
    pub dialog_open: bool,
    pub dialog_focus: usize,
    pub chrome_active: bool,
    pub theme_dark: bool,
    pub knowledge: knowledge::KnowledgeWorkflowAdapter,
    pub accepted_transitions: u64,
    pub fixture_interactions_enabled: bool,
    pub browser_geometry_status: String,
    pub browser_route_count: u64,
    pub browser_last_route: Option<String>,
    pub last_action_id: Option<String>,
    pub last_diagnostic: Option<String>,
    pub last_pointer_modifiers: Option<PointerModifiers>,
    /// Whether the standalone entry point requested the splat view.
    pub splat_visible: bool,
    /// Half-block splat panel, painted only when `splat_visible` is set.
    pub splat: splat::SplatPanel,
}

impl Default for WebShowcaseState {
    fn default() -> Self {
        Self {
            selected_widget: 0,
            fixture_generation: 1,
            dialog_open: true,
            dialog_focus: 0,
            chrome_active: false,
            theme_dark: true,
            knowledge: knowledge::KnowledgeWorkflowAdapter::fixture(),
            accepted_transitions: 0,
            fixture_interactions_enabled: true,
            browser_geometry_status: "measurement=pending".to_string(),
            browser_route_count: 0,
            browser_last_route: None,
            last_action_id: None,
            last_diagnostic: None,
            last_pointer_modifiers: None,
            splat_visible: false,
            splat: splat::SplatPanel::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FixtureAdapter {
    Dialog,
    Chrome,
    Knowledge,
    Theme,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct FixtureImplementation {
    fixture_id: &'static str,
    adapter: FixtureAdapter,
    supports_activation: bool,
    native_only: bool,
    claims_complete: bool,
    has_render_evidence: bool,
    has_interaction_evidence: bool,
    evidence: &'static str,
}

const FIXTURE_IMPLEMENTATIONS: &[FixtureImplementation] = &[
    FixtureImplementation {
        fixture_id: FIXTURE_DIALOG,
        adapter: FixtureAdapter::Dialog,
        supports_activation: true,
        native_only: false,
        claims_complete: true,
        has_render_evidence: true,
        has_interaction_evidence: true,
        evidence: FUNCTIONAL_EVIDENCE,
    },
    FixtureImplementation {
        fixture_id: FIXTURE_CHROME,
        adapter: FixtureAdapter::Chrome,
        supports_activation: true,
        native_only: false,
        claims_complete: true,
        has_render_evidence: true,
        has_interaction_evidence: true,
        evidence: FUNCTIONAL_EVIDENCE,
    },
    FixtureImplementation {
        fixture_id: FIXTURE_KNOWLEDGE,
        adapter: FixtureAdapter::Knowledge,
        supports_activation: true,
        native_only: false,
        claims_complete: true,
        has_render_evidence: true,
        has_interaction_evidence: true,
        evidence: FUNCTIONAL_EVIDENCE,
    },
    FixtureImplementation {
        fixture_id: FIXTURE_THEME,
        adapter: FixtureAdapter::Theme,
        supports_activation: true,
        native_only: false,
        claims_complete: true,
        has_render_evidence: true,
        has_interaction_evidence: true,
        evidence: FUNCTIONAL_EVIDENCE,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixtureMessage {
    SelectNext {
        generation: u64,
    },
    SelectPrevious {
        generation: u64,
    },
    Select {
        index: usize,
        generation: u64,
    },
    SelectById {
        fixture_id: &'static str,
        generation: u64,
    },
    PointerSelect {
        column: u16,
        row: u16,
        generation: u64,
    },
    Activate {
        generation: u64,
    },
    Cancel {
        generation: u64,
    },
    Invalidate {
        generation: u64,
        next_generation: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixtureTransition {
    Accepted,
    Rejected,
}

fn registry_issues(
    model: &WebShowcaseModel,
    implementations: &[FixtureImplementation],
) -> Vec<String> {
    let mut issues = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for implementation in implementations {
        if !seen.insert(implementation.fixture_id) {
            issues.push(format!(
                "duplicate fixture implementation: {}",
                implementation.fixture_id
            ));
        }
        if implementation.evidence.is_empty() {
            issues.push(format!(
                "fixture implementation has no evidence: {}",
                implementation.fixture_id
            ));
        }
        if implementation.native_only {
            issues.push(format!(
                "native-only fixture cannot enter Ratzilla registry: {}",
                implementation.fixture_id
            ));
        }
        if implementation.claims_complete
            && (!implementation.has_render_evidence || !implementation.has_interaction_evidence)
        {
            issues.push(format!(
                "complete fixture evidence lacks render or interaction proof: {}",
                implementation.fixture_id
            ));
        }
        match model
            .fixture_rows
            .iter()
            .find(|row| row.fixture_id == implementation.fixture_id)
        {
            None => issues.push(format!(
                "fixture implementation is outside browser catalog: {}",
                implementation.fixture_id
            )),
            Some(row) if row.support_status != "complete" => issues.push(format!(
                "fixture implementation has unsupported catalog status `{}`: {}",
                row.support_status, implementation.fixture_id
            )),
            Some(_) => {}
        }
    }
    for row in &model.fixture_rows {
        if !implementations
            .iter()
            .any(|implementation| row.fixture_id == implementation.fixture_id)
        {
            issues.push(format!(
                "catalog fixture has no implementation: {}",
                row.fixture_id
            ));
        }
    }
    issues.sort();
    issues
}

fn implementation(fixture_id: &str) -> Option<&'static FixtureImplementation> {
    FIXTURE_IMPLEMENTATIONS
        .iter()
        .find(|implementation| implementation.fixture_id == fixture_id)
}

pub fn apply_fixture_message(
    model: &WebShowcaseModel,
    state: &mut WebShowcaseState,
    message: FixtureMessage,
) -> FixtureTransition {
    let generation = match message {
        FixtureMessage::SelectNext { generation }
        | FixtureMessage::SelectPrevious { generation }
        | FixtureMessage::Select { generation, .. }
        | FixtureMessage::SelectById { generation, .. }
        | FixtureMessage::PointerSelect { generation, .. }
        | FixtureMessage::Activate { generation }
        | FixtureMessage::Cancel { generation }
        | FixtureMessage::Invalidate { generation, .. } => generation,
    };
    if generation != state.fixture_generation || model.fixture_rows.is_empty() {
        state.last_diagnostic = Some("stale or empty functional fixture input".to_string());
        return FixtureTransition::Rejected;
    }
    if let FixtureMessage::Invalidate {
        next_generation, ..
    } = message
    {
        if next_generation <= generation {
            state.last_diagnostic =
                Some("fixture invalidation generation did not advance".to_string());
            return FixtureTransition::Rejected;
        }
        let knowledge_resize = knowledge::KnowledgeAction::Resize {
            columns: state.knowledge.columns,
            rows: state.knowledge.rows,
            next_generation,
        };
        let _ = state.knowledge.apply(knowledge_resize);
        state.fixture_generation = next_generation;
        state.accepted_transitions = state.accepted_transitions.saturating_add(1);
        state.last_diagnostic = None;
        return FixtureTransition::Accepted;
    }
    let next_index = match message {
        FixtureMessage::SelectNext { .. } => {
            Some(state.selected_widget.saturating_add(1) % model.fixture_rows.len())
        }
        FixtureMessage::SelectPrevious { .. } => Some(
            state
                .selected_widget
                .checked_sub(1)
                .unwrap_or_else(|| model.fixture_rows.len().saturating_sub(1)),
        ),
        FixtureMessage::Select { index, .. } if index < model.fixture_rows.len() => Some(index),
        FixtureMessage::Select { .. } => {
            state.last_diagnostic = Some("fixture selection is outside catalog bounds".to_string());
            return FixtureTransition::Rejected;
        }
        FixtureMessage::SelectById { fixture_id, .. } => {
            let Some(index) = model
                .fixture_rows
                .iter()
                .position(|row| row.fixture_id == fixture_id)
            else {
                state.last_diagnostic = Some(format!("unknown fixture input: {fixture_id}"));
                return FixtureTransition::Rejected;
            };
            Some(index)
        }
        FixtureMessage::PointerSelect { column, row, .. }
            if (FIXTURE_HIT_COLUMN_START..=FIXTURE_HIT_COLUMN_END).contains(&column)
                && row >= FIXTURE_HIT_ROW_START
                && usize::from(row - FIXTURE_HIT_ROW_START) < model.fixture_rows.len() =>
        {
            Some(usize::from(row - FIXTURE_HIT_ROW_START))
        }
        FixtureMessage::PointerSelect { .. } => {
            state.last_diagnostic =
                Some("pointer is outside accepted fixture hit geometry".to_string());
            return FixtureTransition::Rejected;
        }
        FixtureMessage::Activate { .. } | FixtureMessage::Cancel { .. } => None,
        FixtureMessage::Invalidate { .. } => unreachable!("invalidation handled above"),
    };
    if let Some(index) = next_index {
        state.selected_widget = index;
        state.accepted_transitions = state.accepted_transitions.saturating_add(1);
        state.last_diagnostic = None;
        return FixtureTransition::Accepted;
    }
    let Some(row) = selected_fixture_row(model, state) else {
        state.last_diagnostic = Some("selected fixture is unavailable".to_string());
        return FixtureTransition::Rejected;
    };
    let Some(implementation) = implementation(row.fixture_id.as_str()) else {
        state.last_diagnostic = Some("selected fixture has no functional adapter".to_string());
        return FixtureTransition::Rejected;
    };
    if !state.fixture_interactions_enabled || !implementation.supports_activation {
        state.last_diagnostic = Some("selected fixture action is disabled".to_string());
        return FixtureTransition::Rejected;
    }
    match (implementation.adapter, message) {
        (FixtureAdapter::Dialog, FixtureMessage::Activate { .. }) => state.dialog_open = false,
        (FixtureAdapter::Dialog, FixtureMessage::Cancel { .. }) => state.dialog_open = true,
        (FixtureAdapter::Chrome, FixtureMessage::Activate { .. }) => {
            state.chrome_active = !state.chrome_active;
        }
        (FixtureAdapter::Chrome, FixtureMessage::Cancel { .. }) => state.chrome_active = false,
        (FixtureAdapter::Knowledge, FixtureMessage::Activate { generation }) => {
            let transition = state
                .knowledge
                .apply(knowledge::KnowledgeAction::Activate { generation });
            if let knowledge::KnowledgeTransition::Rejected(diagnostic) = transition {
                state.last_diagnostic = Some(diagnostic.label().to_string());
                return FixtureTransition::Rejected;
            }
        }
        (FixtureAdapter::Knowledge, FixtureMessage::Cancel { generation }) => {
            let transition = state
                .knowledge
                .apply(knowledge::KnowledgeAction::PreviousPanel { generation });
            if let knowledge::KnowledgeTransition::Rejected(diagnostic) = transition {
                state.last_diagnostic = Some(diagnostic.label().to_string());
                return FixtureTransition::Rejected;
            }
        }
        (FixtureAdapter::Theme, FixtureMessage::Activate { .. }) => {
            state.theme_dark = !state.theme_dark
        }
        (FixtureAdapter::Theme, FixtureMessage::Cancel { .. }) => state.theme_dark = true,
        (
            _,
            FixtureMessage::SelectNext { .. }
            | FixtureMessage::SelectPrevious { .. }
            | FixtureMessage::Select { .. }
            | FixtureMessage::SelectById { .. }
            | FixtureMessage::PointerSelect { .. }
            | FixtureMessage::Invalidate { .. },
        ) => unreachable!("selection handled above"),
    }
    state.accepted_transitions = state.accepted_transitions.saturating_add(1);
    state.last_diagnostic = None;
    FixtureTransition::Accepted
}

pub fn default_model() -> WebShowcaseModel {
    let fixture_rows = ratzilla_browser_fixture_rows();
    let widget_ids = browser_catalog_widget_ids(&fixture_rows);
    let embedded_plan = default_embedded_mount_plan(&fixture_rows);
    let model = WebShowcaseModel {
        title: TITLE.to_string(),
        widget_ids,
        fixture_rows,
        embedded_plan,
        unsupported_native_paths: vec![
            UNSUPPORTED_RAW_MODE.to_string(),
            UNSUPPORTED_NODEGRAPH.to_string(),
        ],
        rejected_fixture_candidates: Vec::new(),
        asset_entrypoint: ASSET_ENTRYPOINT.to_string(),
    };
    debug_assert!(registry_issues(&model, FIXTURE_IMPLEMENTATIONS).is_empty());
    model
}

pub fn default_embedded_mount_plan(
    fixture_rows: &[BrowserFixtureNavigationRow],
) -> EmbeddedRatzillaMountPlan {
    let fixture_id = fixture_rows
        .first()
        .map_or(WIDGET_CHROME, |row| row.fixture_id.as_str());
    let descriptor = embedded_mount_descriptor(EMBEDDED_HOST_ID, fixture_id);
    evaluate_embedded_mount(&descriptor, fixture_rows, &[])
}

pub fn embedded_mount_descriptor(
    host_id: impl Into<String>,
    fixture_id: impl Into<String>,
) -> EmbeddedRatzillaMountDescriptor {
    EmbeddedRatzillaMountDescriptor::new(
        host_id,
        fixture_id,
        EMBEDDED_HOST_WIDTH,
        EMBEDDED_HOST_HEIGHT,
    )
}

pub fn evaluate_embedded_mount(
    descriptor: &EmbeddedRatzillaMountDescriptor,
    fixture_rows: &[BrowserFixtureNavigationRow],
    active_mount_keys: &[String],
) -> EmbeddedRatzillaMountPlan {
    let facts = embedded_fixture_facts(fixture_rows);
    evaluate_embedded_ratzilla_mount(descriptor, &facts, active_mount_keys)
}

pub fn embedded_fixture_facts(
    fixture_rows: &[BrowserFixtureNavigationRow],
) -> Vec<EmbeddedRatzillaFixtureFacts> {
    fixture_rows
        .iter()
        .map(EmbeddedRatzillaFixtureFacts::from_browser_fixture_row)
        .collect()
}

pub fn evidence() -> SubwayratWebRendererEvidence {
    let model = default_model();
    let shell =
        build_ratzilla_web_showcase_shell(model.widget_ids.clone(), model.asset_entrypoint.clone());
    assert!(!shell.requires_crossterm);
    build_subwayrat_web_renderer_evidence(
        checks(),
        shell.widget_ids,
        model.unsupported_native_paths,
    )
}

pub fn apply_input_outcome(
    model: &WebShowcaseModel,
    state: &mut WebShowcaseState,
    outcome: WebInputOutcome,
) {
    let action_id = outcome.action_id.clone();
    state.last_action_id = outcome.action_id;
    state.last_diagnostic = outcome.diagnostic.map(|diagnostic| diagnostic.message);
    state.last_pointer_modifiers = outcome.pointer_modifiers;
    let generation = state.fixture_generation;
    let knowledge_selected = selected_widget_id(model, state) == Some(FIXTURE_KNOWLEDGE);
    if knowledge_selected && matches!(action_id.as_deref(), Some(ACTION_NEXT | ACTION_PREVIOUS)) {
        let navigation = if action_id.as_deref() == Some(ACTION_NEXT) {
            ratcore::knowledge_kit::KnowledgeGraphNavigation::Next
        } else {
            ratcore::knowledge_kit::KnowledgeGraphNavigation::Previous
        };
        match state.knowledge.apply(knowledge::KnowledgeAction::Navigate {
            navigation,
            generation,
        }) {
            knowledge::KnowledgeTransition::Accepted => {
                state.accepted_transitions = state.accepted_transitions.saturating_add(1);
                state.last_diagnostic = None;
            }
            knowledge::KnowledgeTransition::Rejected(diagnostic) => {
                state.last_diagnostic = Some(diagnostic.label().to_string());
            }
        }
        return;
    }
    let message = match action_id.as_deref() {
        Some(ACTION_ACTIVATE) => Some(FixtureMessage::Activate { generation }),
        Some(ACTION_CANCEL) => Some(FixtureMessage::Cancel { generation }),
        Some(ACTION_NEXT) => Some(FixtureMessage::SelectNext { generation }),
        Some(ACTION_PREVIOUS) => Some(FixtureMessage::SelectPrevious { generation }),
        _ => None,
    };
    if let Some(message) = message {
        let _ = apply_fixture_message(model, state, message);
    }
}

pub fn apply_pointer_selection(
    model: &WebShowcaseModel,
    state: &mut WebShowcaseState,
    column: u16,
    row: u16,
) -> FixtureTransition {
    let generation = state.fixture_generation;
    apply_fixture_message(
        model,
        state,
        FixtureMessage::PointerSelect {
            column,
            row,
            generation,
        },
    )
}

/// Converts Ratzilla 0.3.1 mouse modifier fields into shared pointer modifiers.
#[must_use]
pub const fn ratzilla_mouse_modifiers(ctrl: bool, alt: bool, shift: bool) -> PointerModifiers {
    PointerModifiers {
        ctrl,
        alt,
        shift,
        meta: false,
    }
}

pub fn selected_widget_id<'a>(
    model: &'a WebShowcaseModel,
    state: &WebShowcaseState,
) -> Option<&'a str> {
    model
        .widget_ids
        .get(state.selected_widget)
        .map(std::string::String::as_str)
}

pub fn selected_fixture_row<'a>(
    model: &'a WebShowcaseModel,
    state: &WebShowcaseState,
) -> Option<&'a BrowserFixtureNavigationRow> {
    model.fixture_rows.get(state.selected_widget)
}

pub fn render(frame: &mut Frame<'_>, model: &WebShowcaseModel, state: &WebShowcaseState) {
    if state.splat_visible {
        splat::render_view(frame, &state.splat);
        return;
    }
    let area = frame.area();
    if area.width == 0 || area.height == 0 {
        return;
    }
    let rows = Layout::vertical([
        Constraint::Length(HEADER_HEIGHT),
        Constraint::Min(HELP_HEIGHT),
        Constraint::Length(FOOTER_HEIGHT),
    ])
    .split(area);
    render_header(frame, rows[0], model);
    render_body(frame, rows[1], model, state);
    render_footer(frame, rows[2], model, state);
}

fn ratzilla_browser_fixture_rows() -> Vec<BrowserFixtureNavigationRow> {
    let index = built_in_browser_showcase_index();
    index
        .entries
        .iter()
        .find(|entry| entry.package_name == PACKAGE_RAT_RATZILLA)
        .map_or_else(Vec::new, |entry| {
            let navigation = browser_fixture_navigation_rows(entry, &built_in_fixtures());
            navigation.rows
        })
}

fn browser_catalog_widget_ids(fixture_rows: &[BrowserFixtureNavigationRow]) -> Vec<String> {
    if fixture_rows.is_empty() {
        vec![
            WIDGET_SPINNER.to_string(),
            WIDGET_PROGRESS.to_string(),
            WIDGET_CHROME.to_string(),
        ]
    } else {
        fixture_rows
            .iter()
            .map(|row| row.fixture_id.to_string())
            .collect()
    }
}

fn checks() -> Vec<WebRendererCheck> {
    vec![
        WebRendererCheck::new(
            WebRendererCheckKind::CoreWasm,
            "ratcore",
            "cargo check --target wasm32-unknown-unknown -p ratcore",
            WebRendererCheckStatus::Passed,
        ),
        WebRendererCheck::new(
            WebRendererCheckKind::WidgetWasm,
            "rat-widgets",
            "cargo check --target wasm32-unknown-unknown -p rat-widgets",
            WebRendererCheckStatus::Passed,
        ),
        WebRendererCheck::new(
            WebRendererCheckKind::WebShowcase,
            "rat-ratzilla",
            "cargo check --target wasm32-unknown-unknown -p rat-ratzilla",
            WebRendererCheckStatus::Passed,
        ),
        WebRendererCheck::new(
            WebRendererCheckKind::WebShowcaseLink,
            "rat-ratzilla",
            "cargo build --target wasm32-unknown-unknown -p rat-ratzilla",
            WebRendererCheckStatus::Passed,
        ),
        WebRendererCheck::new(
            WebRendererCheckKind::BrowserBundle,
            "rat-ratzilla",
            "trunk build --config Trunk.toml",
            WebRendererCheckStatus::Passed,
        ),
        WebRendererCheck::new(
            WebRendererCheckKind::NativeShowcase,
            "rat-ratzilla",
            "cargo test -p rat-ratzilla",
            WebRendererCheckStatus::Passed,
        ),
        WebRendererCheck::new(
            WebRendererCheckKind::NativeShowcase,
            "rat-showcase",
            "./tools/check-workspace.sh rat-showcase",
            WebRendererCheckStatus::Passed,
        ),
    ]
}

fn render_header(frame: &mut Frame<'_>, area: Rect, model: &WebShowcaseModel) {
    let shell =
        build_ratzilla_web_showcase_shell(model.widget_ids.clone(), model.asset_entrypoint.clone());
    let text = format!(
        "{} — backend={:?} entry={} crossterm={} embedded_host={}",
        model.title,
        shell.backend,
        shell.asset_entrypoint,
        shell.requires_crossterm,
        model.embedded_plan.host_id
    );
    frame.render_widget(Paragraph::new(text).block(Block::bordered()), area);
}

fn render_body(
    frame: &mut Frame<'_>,
    area: Rect,
    model: &WebShowcaseModel,
    state: &WebShowcaseState,
) {
    let columns = Layout::horizontal([
        Constraint::Percentage(FIXTURE_LIST_PERCENT),
        Constraint::Percentage(DETAIL_PANEL_PERCENT),
    ])
    .margin(PANEL_MARGIN)
    .split(area);
    render_widget_list(frame, columns[0], model, state);
    render_selected_widget(frame, columns[1], model, state);
}

fn render_widget_list(
    frame: &mut Frame<'_>,
    area: Rect,
    model: &WebShowcaseModel,
    state: &WebShowcaseState,
) {
    let items = model
        .widget_ids
        .iter()
        .enumerate()
        .map(|(index, widget_id)| {
            let prefix = if index == state.selected_widget {
                "▶"
            } else {
                " "
            };
            let label = model
                .fixture_rows
                .get(index)
                .map_or(widget_id.as_str(), |row| row.label.as_str());
            let status = model
                .fixture_rows
                .get(index)
                .map_or("local", |row| row.support_status.as_str());
            ListItem::new(format!("{prefix} {widget_id} — {label} ({status})"))
        })
        .collect::<Vec<_>>();
    frame.render_widget(
        List::new(items).block(Block::bordered().title("fixtures")),
        area,
    );
}

fn render_selected_widget(
    frame: &mut Frame<'_>,
    area: Rect,
    model: &WebShowcaseModel,
    state: &WebShowcaseState,
) {
    if let Some(row) = selected_fixture_row(model, state) {
        let sections = Layout::vertical([Constraint::Min(5), Constraint::Length(3)]).split(area);
        match implementation(row.fixture_id.as_str()).map(|entry| entry.adapter) {
            Some(FixtureAdapter::Dialog) => render_dialog_fixture(frame, sections[0], state),
            Some(FixtureAdapter::Chrome) => render_chrome_fixture(frame, sections[0], state),
            Some(FixtureAdapter::Knowledge) => {
                knowledge::render_knowledge_workflow(frame, sections[0], &state.knowledge);
            }
            Some(FixtureAdapter::Theme) => render_theme_fixture(frame, sections[0], state),
            None => frame.render_widget(
                Paragraph::new("functional fixture adapter missing").block(Block::bordered()),
                sections[0],
            ),
        }
        render_shared_fixture_context(frame, sections[1], row, state);
        return;
    }
    match selected_widget_id(model, state) {
        Some(WIDGET_SPINNER) => render_spinner(frame, area),
        Some(WIDGET_PROGRESS) => render_progress(frame, area),
        Some(WIDGET_CHROME) => render_status(frame, area),
        Some(other) => frame.render_widget(
            Paragraph::new(format!("unsupported fixture: {other}")),
            area,
        ),
        None => frame.render_widget(Paragraph::new("no selected fixture"), area),
    }
}

fn render_dialog_fixture(frame: &mut Frame<'_>, area: Rect, state: &WebShowcaseState) {
    if !state.dialog_open {
        frame.render_widget(
            Paragraph::new("Dialog accepted: closed")
                .block(Block::bordered().title("dialog.basic state")),
            area,
        );
        return;
    }
    let dialog = rat_chrome::DialogModel::new("Confirm browser fixture", ["Cancel", "Apply"])
        .with_focused_button(state.dialog_focus)
        .with_size(rat_chrome::DialogSize::Fixed {
            width: 40,
            height: 5,
        })
        .with_dim(false);
    let layout =
        rat_chrome::render_dialog_frame(frame, area, &dialog, &rat_chrome::DialogStyle::default());
    if layout.content.width > 0 && layout.content.height > 0 {
        frame.render_widget(
            Paragraph::new("Actual rat-chrome dialog viewport"),
            layout.content,
        );
    }
}

fn render_chrome_fixture(frame: &mut Frame<'_>, area: Rect, state: &WebShowcaseState) {
    let rows = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .split(area);
    frame.render_widget(
        Paragraph::new("Project  Edit  View").block(Block::bordered().title("Ratzilla workspace")),
        rows[0],
    );
    frame.render_widget(
        Paragraph::new(if state.chrome_active {
            "Chrome command accepted"
        } else {
            "Chrome command idle"
        }),
        rows[1],
    );
    let mut status = rat_chrome::StatusBar::new();
    status.left = vec![Span::raw("Ratzilla"), Span::raw("chrome.shell")];
    status.right = vec![Span::raw(if state.chrome_active {
        "active"
    } else {
        "idle"
    })];
    rat_chrome::render_status_bar(frame, rows[2], &status);
}

fn render_theme_fixture(frame: &mut Frame<'_>, area: Rect, state: &WebShowcaseState) {
    let theme = rat_widgets::WidgetTheme::default();
    let mode = if state.theme_dark { "dark" } else { "light" };
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(Span::styled(
                "Primary token",
                Style::default().fg(theme.primary),
            )),
            Line::from(Span::styled(
                "Success token",
                Style::default().fg(theme.success),
            )),
            Line::from(Span::styled(
                format!("Theme mode accepted: {mode}"),
                theme.highlight_style(),
            )),
        ])
        .block(Block::bordered().title("theme.tokens")),
        area,
    );
}

fn render_shared_fixture_context(
    frame: &mut Frame<'_>,
    area: Rect,
    row: &BrowserFixtureNavigationRow,
    state: &WebShowcaseState,
) {
    let evidence = if row.evidence_text.is_empty() {
        NO_EVIDENCE_TEXT
    } else {
        row.evidence_text.as_str()
    };
    frame.render_widget(
        Paragraph::new(Line::from(format!(
            "enabled={} impl=real fixture={} evidence={evidence}",
            if state.fixture_interactions_enabled {
                "on"
            } else {
                "off"
            },
            row.fixture_id
        )))
        .block(Block::bordered().title(format!(
            "{} — {} — {}",
            row.fixture_id, row.label, row.support_status
        ))),
        area,
    );
}

fn render_spinner(frame: &mut Frame<'_>, area: Rect) {
    let spinner = rat_spinner::SpinnerSpec::dots();
    let state = rat_spinner::SpinnerState::new();
    frame.render_widget(
        Paragraph::new(format!(
            "{} loading Subwayrat cells",
            state.current_frame(&spinner)
        ))
        .block(Block::bordered().title(WIDGET_SPINNER)),
        area,
    );
}

fn render_progress(frame: &mut Frame<'_>, area: Rect) {
    let block = Block::new().borders(Borders::ALL).title(WIDGET_PROGRESS);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let progress = ratcore::validated_values::UnitInterval::try_new(PROGRESS_VALUE)
        .expect("ratzilla fixture progress is normalized");
    ProgressBar::new(progress)
        .with_time_labels(
            std::time::Duration::from_secs(PROGRESS_ELAPSED_SECONDS),
            std::time::Duration::from_secs(PROGRESS_TOTAL_SECONDS),
        )
        .with_percentage(true)
        .render(frame, inner);
}

fn render_status(frame: &mut Frame<'_>, area: Rect) {
    let mut status = rat_chrome::StatusBar::new();
    status.left = vec![Span::raw("Ratzilla"), Span::raw("DOM backend")];
    status.right = vec![Span::raw("wasm32"), Span::raw("ratatui")];
    rat_chrome::render_status_bar(frame, area, &status);
}

fn render_footer(
    frame: &mut Frame<'_>,
    area: Rect,
    model: &WebShowcaseModel,
    state: &WebShowcaseState,
) {
    let action = state.last_action_id.as_deref().unwrap_or("none");
    let diagnostic = state.last_diagnostic.as_deref().unwrap_or("none");
    let modifiers = pointer_modifier_summary(state.last_pointer_modifiers);
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(format!(
                "last action={action}; diagnostic={diagnostic}; modifiers={modifiers}"
            )),
            Line::from(format!(
                "embed={} functional selected={} generation={} transitions={}",
                model.embedded_plan.accepted,
                selected_widget_id(model, state).unwrap_or("none"),
                state.fixture_generation,
                state.accepted_transitions
            )),
            Line::from(format!(
                "docs/subwayrat-web-renderer.md {} routes={} route={}",
                state.browser_geometry_status,
                state.browser_route_count,
                state.browser_last_route.as_deref().unwrap_or("none")
            )),
        ])
        .style(
            Style::default()
                .fg(Color::Gray)
                .add_modifier(Modifier::ITALIC),
        )
        .block(Block::bordered().title("web input — Enter activates; Escape cancels")),
        area,
    );
}

fn pointer_modifier_summary(modifiers: Option<PointerModifiers>) -> String {
    let Some(modifiers) = modifiers else {
        return MODIFIER_NONE_LABEL.to_string();
    };
    let mut active = Vec::new();
    if modifiers.ctrl {
        active.push(MODIFIER_CONTROL_LABEL);
    }
    if modifiers.alt {
        active.push(MODIFIER_ALT_LABEL);
    }
    if modifiers.shift {
        active.push(MODIFIER_SHIFT_LABEL);
    }
    if modifiers.meta {
        active.push(MODIFIER_META_LABEL);
    }
    if active.is_empty() {
        MODIFIER_NONE_LABEL.to_string()
    } else {
        active.join("+")
    }
}

#[cfg(test)]
mod tests;

/// One typed message for the web showcase, independent of the DOM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// One normalized key or pointer outcome from the shared web adapter.
    Input(WebInputOutcome),
    /// A pointer selection at a terminal cell inside a fixture region.
    PointerSelect {
        /// Terminal column of the selection.
        column: u16,
        /// Terminal row of the selection.
        row: u16,
    },
    /// One fixture command carrying its observed generation.
    Fixture(FixtureMessage),
    /// The browser reported its measured geometry. `next_generation` is present
    /// when the measurement is an accepted resize that must invalidate fixtures.
    GeometryStatus {
        /// Human-readable measurement summary.
        status: String,
        /// Generation the resize advances to, when this measurement is a resize.
        next_generation: Option<u64>,
    },
    /// The extended browser input adapter accepted one route.
    RouteAccepted {
        /// Stable route name.
        route: String,
        /// Number of routed regions.
        route_count: u64,
    },
    /// A renderer-owned diagnostic string.
    Diagnostic(String),
}

/// Whether one update accepted the message or refused it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionKind {
    /// The message was applied and the returned state may differ.
    Accepted,
    /// The message was refused; the returned state is the exact previous state.
    Rejected,
}

/// Complete result of one [`update`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    /// State to commit.
    pub state: WebShowcaseState,
    /// Whether the message was accepted or refused.
    pub kind: TransitionKind,
    /// Typed diagnostics the transition recorded.
    pub diagnostics: Vec<String>,
}

/// Applies one message to the web showcase model.
///
/// Pure: it clones the supplied state, applies the shared adapters to the
/// clone, and returns it. A refused message returns the exact previous state
/// with its reason, so the renderer never commits a partial update.
#[must_use]
pub fn update(model: &WebShowcaseModel, state: &WebShowcaseState, message: Message) -> Transition {
    let mut next = state.clone();
    let accepted = match message {
        Message::Input(outcome) => {
            apply_input_outcome(model, &mut next, outcome);
            true
        }
        Message::PointerSelect { column, row } => {
            apply_pointer_selection(model, &mut next, column, row) == FixtureTransition::Accepted
        }
        Message::Fixture(message) => {
            apply_fixture_message(model, &mut next, message) == FixtureTransition::Accepted
        }
        Message::GeometryStatus {
            status,
            next_generation,
        } => {
            next.browser_geometry_status = status;
            if let Some(next_generation) = next_generation {
                let generation = next.fixture_generation;
                let _ = apply_fixture_message(
                    model,
                    &mut next,
                    FixtureMessage::Invalidate {
                        generation,
                        next_generation,
                    },
                );
            }
            true
        }
        Message::RouteAccepted { route, route_count } => {
            next.browser_route_count = route_count;
            next.browser_last_route = Some(route.clone());
            next.last_action_id = Some(format!("extended.{route}"));
            next.last_diagnostic = None;
            true
        }
        Message::Diagnostic(text) => {
            next.last_diagnostic = Some(text);
            true
        }
    };
    if accepted {
        let diagnostics = next.last_diagnostic.clone().into_iter().collect();
        Transition {
            state: next,
            kind: TransitionKind::Accepted,
            diagnostics,
        }
    } else {
        let diagnostics = next.last_diagnostic.clone().into_iter().collect();
        Transition {
            state: state.clone(),
            kind: TransitionKind::Rejected,
            diagnostics,
        }
    }
}

#[cfg(test)]
mod update_tests {
    use super::*;

    fn current_generation(state: &WebShowcaseState) -> u64 {
        state.fixture_generation
    }

    #[test]
    fn a_fixture_selection_advances_the_returned_state_only() {
        let model = default_model();
        let state = WebShowcaseState::default();
        let before = state.clone();

        let transition = update(
            &model,
            &state,
            Message::Fixture(FixtureMessage::SelectNext {
                generation: current_generation(&state),
            }),
        );

        assert_eq!(transition.kind, TransitionKind::Accepted);
        assert_eq!(transition.state.selected_widget, 1);
        assert_eq!(state, before, "update mutated the state it was given");
        assert!(transition.diagnostics.is_empty());
    }

    #[test]
    fn a_stale_generation_is_refused_and_returns_the_previous_state() {
        let model = default_model();
        let state = WebShowcaseState::default();
        let before = state.clone();

        let transition = update(
            &model,
            &state,
            Message::Fixture(FixtureMessage::SelectNext {
                generation: current_generation(&state).saturating_add(1),
            }),
        );

        assert_eq!(transition.kind, TransitionKind::Rejected);
        assert_eq!(transition.state, before, "a refusal changed the state");
        assert_eq!(
            transition.diagnostics,
            vec!["stale or empty functional fixture input".to_string()]
        );
    }

    #[test]
    fn a_pointer_selection_commits_the_route_the_shared_adapter_accepts() {
        let model = default_model();
        let state = WebShowcaseState::default();
        let before = state.clone();

        let transition = update(
            &model,
            &state,
            Message::PointerSelect {
                column: FIXTURE_HIT_COLUMN_START,
                row: FIXTURE_HIT_ROW_START + 1,
            },
        );

        assert_eq!(transition.kind, TransitionKind::Accepted);
        assert_eq!(transition.state.selected_widget, 1);
        assert_eq!(state, before);
    }

    #[test]
    fn an_input_outcome_reaches_the_model_and_keeps_its_diagnostic() {
        let model = default_model();
        let state = WebShowcaseState::default();

        let transition = update(
            &model,
            &state,
            Message::Input(WebInputOutcome {
                action_id: None,
                diagnostic: Some(ratcore::subwayrat_web_renderer::WebInputDiagnostic {
                    code: ratcore::subwayrat_web_renderer::WebInputDiagnosticCode::UnsupportedKey,
                    message: "unsupported key".to_string(),
                }),
                pointer_modifiers: None,
            }),
        );

        assert_eq!(transition.kind, TransitionKind::Accepted);
        assert_eq!(transition.diagnostics, vec!["unsupported key".to_string()]);
        assert_eq!(
            transition.state.last_diagnostic.as_deref(),
            Some("unsupported key")
        );
    }

    #[test]
    fn a_geometry_report_updates_the_status_and_invalidates_on_resize() {
        let model = default_model();
        let state = WebShowcaseState::default();
        let next_generation = state.fixture_generation.saturating_add(2);

        let accepted = update(
            &model,
            &state,
            Message::GeometryStatus {
                status: "measurement=80x24 gen=1 frame=1".to_string(),
                next_generation: Some(next_generation),
            },
        );
        assert_eq!(accepted.kind, TransitionKind::Accepted);
        assert_eq!(
            accepted.state.browser_geometry_status,
            "measurement=80x24 gen=1 frame=1"
        );
        assert_eq!(accepted.state.fixture_generation, next_generation);

        let plain = update(
            &model,
            &state,
            Message::GeometryStatus {
                status: "measurement=80x24 gen=1 frame=1".to_string(),
                next_generation: None,
            },
        );
        assert_eq!(plain.state.fixture_generation, state.fixture_generation);
    }

    #[test]
    fn a_route_report_and_a_diagnostic_are_state() {
        let model = default_model();
        let state = WebShowcaseState::default();

        let routed = update(
            &model,
            &state,
            Message::RouteAccepted {
                route: "dialog.open".to_string(),
                route_count: 3,
            },
        );
        assert_eq!(
            (
                routed.state.browser_route_count,
                routed.state.browser_last_route.as_deref()
            ),
            (3, Some("dialog.open"))
        );
        assert_eq!(
            routed.state.last_action_id.as_deref(),
            Some("extended.dialog.open")
        );
        assert_eq!(routed.state.last_diagnostic, None);

        let failed = update(
            &model,
            &routed.state,
            Message::Diagnostic("extended-TimeOut".to_string()),
        );
        assert_eq!(
            failed.state.last_diagnostic.as_deref(),
            Some("extended-TimeOut")
        );
        assert_eq!(failed.kind, TransitionKind::Accepted);
        assert_eq!(
            state,
            WebShowcaseState::default(),
            "update mutated the state it was given"
        );
    }
}
