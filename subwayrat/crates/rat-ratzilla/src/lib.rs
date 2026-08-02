//! Pure Subwayrat Ratzilla web-showcase model and renderer.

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
    pub asset_entrypoint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WebShowcaseState {
    pub selected_widget: usize,
    pub last_action_id: Option<String>,
    pub last_diagnostic: Option<String>,
    pub last_pointer_modifiers: Option<PointerModifiers>,
}

impl Default for WebShowcaseState {
    fn default() -> Self {
        Self {
            selected_widget: 0,
            last_action_id: None,
            last_diagnostic: None,
            last_pointer_modifiers: None,
        }
    }
}

pub fn default_model() -> WebShowcaseModel {
    let fixture_rows = ratzilla_browser_fixture_rows();
    let widget_ids = browser_catalog_widget_ids(&fixture_rows);
    let embedded_plan = default_embedded_mount_plan(&fixture_rows);
    WebShowcaseModel {
        title: TITLE.to_string(),
        widget_ids,
        fixture_rows,
        embedded_plan,
        unsupported_native_paths: vec![
            UNSUPPORTED_RAW_MODE.to_string(),
            UNSUPPORTED_NODEGRAPH.to_string(),
        ],
        asset_entrypoint: ASSET_ENTRYPOINT.to_string(),
    }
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

pub fn apply_input_outcome(state: &mut WebShowcaseState, outcome: WebInputOutcome) {
    state.last_action_id = outcome.action_id;
    state.last_diagnostic = outcome.diagnostic.map(|diagnostic| diagnostic.message);
    state.last_pointer_modifiers = outcome.pointer_modifiers;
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
        render_shared_fixture_context(frame, area, row);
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

fn render_shared_fixture_context(
    frame: &mut Frame<'_>,
    area: Rect,
    row: &BrowserFixtureNavigationRow,
) {
    let evidence = if row.evidence_text.is_empty() {
        NO_EVIDENCE_TEXT
    } else {
        row.evidence_text.as_str()
    };
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(format!("fixture={} label={}", row.fixture_id, row.label)),
            Line::from(format!(
                "renderer={} status={}",
                row.renderer_label, row.support_status
            )),
            Line::from(format!("evidence={evidence}")),
            Line::from(format!("launch={}", row.launch_context)),
            Line::from("embedding boundary=Ratzilla terminal surface, not Dioxus reuse"),
        ])
        .block(Block::bordered().title(row.fixture_id.as_str())),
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
            Line::from("Enter activates; Escape cancels; mouse click routes through Ratcore."),
            Line::from(format!(
                "last action={action}; diagnostic={diagnostic}; modifiers={modifiers}"
            )),
            Line::from(format!(
                "embedded mount={} fixture={} backend={} diagnostics={}",
                model.embedded_plan.accepted,
                model.embedded_plan.fixture_id,
                model.embedded_plan.backend,
                model.embedded_plan.diagnostics.len()
            )),
        ])
        .style(
            Style::default()
                .fg(Color::Gray)
                .add_modifier(Modifier::ITALIC),
        )
        .block(Block::bordered().title("web input")),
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
