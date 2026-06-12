//! Renderer-neutral showcase fixture schema and validation.
//!
//! Fixtures describe component examples without embedding ratatui or web code.
//! Renderer-specific showcases can project the same fixture data into their own
//! presentation shells and report unsupported capabilities explicitly.

const SUPPORTED_FAMILIES: &[&str] = &[
    "action-registry",
    "chrome",
    "dialog",
    "fixture",
    "knowledge",
    "theme",
    "tree",
];

/// Renderer label supported by shared showcase fixtures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ShowcaseRenderer {
    /// Subwayrat terminal renderer.
    Subwayrat,
    /// Meteorite web renderer.
    Meteorite,
}

impl ShowcaseRenderer {
    /// Stable renderer label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Subwayrat => "subwayrat",
            Self::Meteorite => "meteorite",
        }
    }
}

/// Input data or prop key/value for a fixture state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureDatum {
    /// Stable data key.
    pub key: String,
    /// Display or serialized data value.
    pub value: String,
}

impl FixtureDatum {
    /// Creates fixture data.
    #[must_use]
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }
}

/// Interaction control declared by a fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureControl {
    /// Stable control ID.
    pub id: String,
    /// Human-readable label.
    pub label: String,
}

impl FixtureControl {
    /// Creates a fixture control.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// Visual or interaction state for a fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureState {
    /// Stable state ID.
    pub id: String,
    /// Human-readable label.
    pub label: String,
    /// Input data for this state.
    pub data: Vec<FixtureDatum>,
}

impl FixtureState {
    /// Creates a fixture state.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            data: Vec::new(),
        }
    }

    /// Adds state data.
    #[must_use]
    pub fn with_data(mut self, data: FixtureDatum) -> Self {
        self.data.push(data);
        self
    }
}

/// Renderer support metadata for one fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererSupport {
    /// Renderer label.
    pub renderer: ShowcaseRenderer,
    /// Whether the renderer supports this fixture.
    pub supported: bool,
    /// Optional reason when unsupported.
    pub reason: Option<String>,
}

impl RendererSupport {
    /// Marks a renderer as supported.
    #[must_use]
    pub fn supported(renderer: ShowcaseRenderer) -> Self {
        Self {
            renderer,
            supported: true,
            reason: None,
        }
    }

    /// Marks a renderer as unsupported with a reason.
    #[must_use]
    pub fn unsupported(renderer: ShowcaseRenderer, reason: impl Into<String>) -> Self {
        Self {
            renderer,
            supported: false,
            reason: Some(reason.into()),
        }
    }
}

/// Renderer-neutral showcase fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowcaseFixture {
    /// Stable fixture ID.
    pub id: String,
    /// Component family label.
    pub family: String,
    /// Human-readable title.
    pub title: String,
    /// State matrix for this fixture.
    pub states: Vec<FixtureState>,
    /// Interaction controls.
    pub controls: Vec<FixtureControl>,
    /// Renderer support metadata.
    pub renderers: Vec<RendererSupport>,
}

impl ShowcaseFixture {
    /// Creates a fixture.
    #[must_use]
    pub fn new(id: impl Into<String>, family: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            family: family.into(),
            title: title.into(),
            states: Vec::new(),
            controls: Vec::new(),
            renderers: Vec::new(),
        }
    }

    /// Adds a state.
    #[must_use]
    pub fn with_state(mut self, state: FixtureState) -> Self {
        self.states.push(state);
        self
    }

    /// Adds a control.
    #[must_use]
    pub fn with_control(mut self, control: FixtureControl) -> Self {
        self.controls.push(control);
        self
    }

    /// Adds renderer support metadata.
    #[must_use]
    pub fn with_renderer(mut self, support: RendererSupport) -> Self {
        self.renderers.push(support);
        self
    }
}

/// Stable fixture validation issue code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FixtureIssueCode {
    /// Fixture ID is duplicated.
    DuplicateFixtureId,
    /// Fixture ID or title is empty.
    MalformedFixture,
    /// Fixture component family is unsupported.
    UnsupportedFamily,
    /// Fixture has no states.
    MissingState,
    /// State data is malformed.
    InvalidStateData,
    /// Renderer metadata is missing or duplicated.
    UnsupportedRenderer,
}

/// Deterministic fixture validation issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureIssue {
    /// Stable issue code.
    pub code: FixtureIssueCode,
    /// Fixture ID or field associated with the issue.
    pub subject: String,
    /// Human-readable message.
    pub message: String,
}

impl FixtureIssue {
    fn new(code: FixtureIssueCode, subject: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code,
            subject: subject.into(),
            message: message.into(),
        }
    }
}

/// Fixture coverage bucket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FixtureCoverageKind {
    /// Supported by both Subwayrat and Meteorite.
    Shared,
    /// Supported by Subwayrat only.
    TuiOnly,
    /// Supported by Meteorite only.
    MeteoriteOnly,
    /// Unsupported by both renderers.
    Unsupported,
}

/// Coverage entry for one fixture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureCoverageEntry {
    /// Fixture ID.
    pub fixture_id: String,
    /// Coverage bucket.
    pub kind: FixtureCoverageKind,
    /// Missing renderer labels or unsupported reasons.
    pub gaps: Vec<String>,
}

/// Validation and coverage result for a fixture set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureSetReport {
    /// Deterministic validation issues.
    pub issues: Vec<FixtureIssue>,
    /// Coverage entries sorted by fixture ID.
    pub coverage: Vec<FixtureCoverageEntry>,
}

impl FixtureSetReport {
    /// Returns true when no validation issues were found.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }
}

/// Validates fixtures and computes renderer coverage.
#[must_use]
pub fn validate_showcase_fixtures(fixtures: &[ShowcaseFixture]) -> FixtureSetReport {
    let issues = fixture_issues(fixtures);
    let mut coverage = fixtures.iter().map(coverage_entry).collect::<Vec<_>>();
    coverage.sort_by(|left, right| left.fixture_id.cmp(&right.fixture_id));
    FixtureSetReport { issues, coverage }
}

/// Returns fixtures supported by a renderer without silently omitting validation.
#[must_use]
pub fn fixtures_for_renderer(
    fixtures: &[ShowcaseFixture],
    renderer: ShowcaseRenderer,
) -> (Vec<ShowcaseFixture>, Vec<FixtureIssue>) {
    let outcome = validate_showcase_fixtures(fixtures);
    let matching_fixtures = fixtures
        .iter()
        .filter(|fixture| {
            fixture
                .renderers
                .iter()
                .any(|entry| entry.renderer == renderer && entry.supported)
        })
        .cloned()
        .collect();
    (matching_fixtures, outcome.issues)
}

fn fixture_issues(fixtures: &[ShowcaseFixture]) -> Vec<FixtureIssue> {
    let mut issues = Vec::with_capacity(fixtures.len());
    let mut ids = std::collections::BTreeSet::new();
    for fixture in fixtures {
        if !ids.insert(fixture.id.clone()) {
            issues.push(FixtureIssue::new(
                FixtureIssueCode::DuplicateFixtureId,
                fixture.id.clone(),
                "duplicate fixture ID",
            ));
        }
        issues.extend(single_fixture_issues(fixture));
    }
    issues
}

fn single_fixture_issues(fixture: &ShowcaseFixture) -> Vec<FixtureIssue> {
    let issue_bound = fixture
        .states
        .len()
        .saturating_add(fixture.renderers.len())
        .saturating_add(1);
    let mut issues = Vec::with_capacity(issue_bound);
    debug_assert!(issues.capacity() >= issue_bound);
    debug_assert!(fixture.id.trim().len() <= fixture.id.len());
    if fixture.id.trim().is_empty() || fixture.title.trim().is_empty() {
        issues.push(FixtureIssue::new(
            FixtureIssueCode::MalformedFixture,
            fixture.id.clone(),
            "fixture ID and title are required",
        ));
    }
    if !SUPPORTED_FAMILIES.contains(&fixture.family.as_str()) {
        issues.push(FixtureIssue::new(
            FixtureIssueCode::UnsupportedFamily,
            fixture.id.clone(),
            format!("unsupported family `{}`", fixture.family),
        ));
    }
    if fixture.states.is_empty() {
        issues.push(FixtureIssue::new(
            FixtureIssueCode::MissingState,
            fixture.id.clone(),
            "at least one fixture state is required",
        ));
    }
    for state in &fixture.states {
        if state.id.trim().is_empty()
            || state.label.trim().is_empty()
            || state.data.iter().any(|datum| datum.key.trim().is_empty())
        {
            issues.push(FixtureIssue::new(
                FixtureIssueCode::InvalidStateData,
                fixture.id.clone(),
                "state IDs, labels, and data keys must be present",
            ));
        }
    }
    issues.extend(renderer_issues(fixture));
    issues
}

fn renderer_issues(fixture: &ShowcaseFixture) -> Vec<FixtureIssue> {
    let issue_bound = fixture.renderers.len().saturating_add(1);
    let mut issues = Vec::with_capacity(issue_bound);
    debug_assert!(issues.capacity() >= issue_bound);
    debug_assert!(fixture.renderers.len() <= issue_bound);
    if fixture.renderers.is_empty() {
        issues.push(FixtureIssue::new(
            FixtureIssueCode::UnsupportedRenderer,
            fixture.id.clone(),
            "fixture must declare renderer support",
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    for support in &fixture.renderers {
        if !seen.insert(support.renderer) {
            issues.push(FixtureIssue::new(
                FixtureIssueCode::UnsupportedRenderer,
                fixture.id.clone(),
                format!("duplicate renderer `{}`", support.renderer.label()),
            ));
        }
        if !support.supported
            && support
                .reason
                .as_deref()
                .unwrap_or_default()
                .trim()
                .is_empty()
        {
            issues.push(FixtureIssue::new(
                FixtureIssueCode::UnsupportedRenderer,
                fixture.id.clone(),
                "unsupported renderer declarations require a reason",
            ));
        }
    }
    issues
}

fn coverage_entry(fixture: &ShowcaseFixture) -> FixtureCoverageEntry {
    let renderer_entries = fixture
        .renderers
        .iter()
        .map(|entry| (entry.renderer, entry))
        .collect::<std::collections::BTreeMap<_, _>>();
    let has_tui_renderer = renderer_entries
        .get(&ShowcaseRenderer::Subwayrat)
        .is_some_and(|entry| entry.supported);
    let has_meteorite_renderer = renderer_entries
        .get(&ShowcaseRenderer::Meteorite)
        .is_some_and(|entry| entry.supported);
    let kind = match (has_tui_renderer, has_meteorite_renderer) {
        (true, true) => FixtureCoverageKind::Shared,
        (true, false) => FixtureCoverageKind::TuiOnly,
        (false, true) => FixtureCoverageKind::MeteoriteOnly,
        (false, false) => FixtureCoverageKind::Unsupported,
    };
    debug_assert!(renderer_entries.len() <= fixture.renderers.len());
    debug_assert!(fixture.id.trim().len() <= fixture.id.len());
    FixtureCoverageEntry {
        fixture_id: fixture.id.clone(),
        kind,
        gaps: coverage_gaps(&renderer_entries),
    }
}

fn coverage_gaps(
    support: &std::collections::BTreeMap<ShowcaseRenderer, &RendererSupport>,
) -> Vec<String> {
    [ShowcaseRenderer::Subwayrat, ShowcaseRenderer::Meteorite]
        .into_iter()
        .filter_map(|renderer| match support.get(&renderer) {
            Some(entry) if entry.supported => None,
            Some(entry) => Some(format!(
                "{}: {}",
                renderer.label(),
                entry
                    .reason
                    .clone()
                    .unwrap_or_else(|| "unsupported".to_string())
            )),
            None => Some(format!("{}: missing", renderer.label())),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE_ID: &str = "dialog.basic";

    #[test]
    fn valid_shared_fixture_reports_shared_coverage() {
        let fixtures = vec![valid_fixture()];

        let outcome = validate_showcase_fixtures(&fixtures);

        assert!(outcome.is_valid());
        assert_eq!(outcome.coverage[0].kind, FixtureCoverageKind::Shared);
        assert!(outcome.coverage[0].gaps.is_empty());
    }

    #[test]
    fn renderer_projection_returns_supported_fixtures_and_issues() {
        let fixtures = vec![valid_fixture()];

        let (supported, issues) = fixtures_for_renderer(&fixtures, ShowcaseRenderer::Subwayrat);

        assert_eq!(supported.len(), 1);
        assert!(issues.is_empty());
    }

    #[test]
    fn invalid_fixture_reports_duplicate_malformed_and_unsupported() {
        let fixtures = vec![
            valid_fixture(),
            ShowcaseFixture::new(FIXTURE_ID, "unknown", "")
                .with_state(FixtureState::new("", "bad"))
                .with_renderer(RendererSupport::unsupported(
                    ShowcaseRenderer::Meteorite,
                    "",
                )),
        ];

        let outcome = validate_showcase_fixtures(&fixtures);

        assert_issue(&outcome, FixtureIssueCode::DuplicateFixtureId);
        assert_issue(&outcome, FixtureIssueCode::MalformedFixture);
        assert_issue(&outcome, FixtureIssueCode::UnsupportedFamily);
        assert_issue(&outcome, FixtureIssueCode::InvalidStateData);
        assert_issue(&outcome, FixtureIssueCode::UnsupportedRenderer);
    }

    #[test]
    fn unsupported_fixture_is_reported_in_coverage() {
        let fixture = ShowcaseFixture::new("web.only", "chrome", "Web only")
            .with_state(FixtureState::new("default", "Default"))
            .with_renderer(RendererSupport::unsupported(
                ShowcaseRenderer::Subwayrat,
                "requires browser layout",
            ))
            .with_renderer(RendererSupport::supported(ShowcaseRenderer::Meteorite));

        let outcome = validate_showcase_fixtures(&[fixture]);

        assert_eq!(outcome.coverage[0].kind, FixtureCoverageKind::MeteoriteOnly);
        assert_eq!(outcome.coverage[0].gaps.len(), 1);
    }

    fn valid_fixture() -> ShowcaseFixture {
        ShowcaseFixture::new(FIXTURE_ID, "dialog", "Basic dialog")
            .with_state(
                FixtureState::new("default", "Default")
                    .with_data(FixtureDatum::new("message", "Hello")),
            )
            .with_control(FixtureControl::new("toggle", "Toggle"))
            .with_renderer(RendererSupport::supported(ShowcaseRenderer::Subwayrat))
            .with_renderer(RendererSupport::supported(ShowcaseRenderer::Meteorite))
    }

    fn assert_issue(report: &FixtureSetReport, code: FixtureIssueCode) {
        assert!(report.issues.iter().any(|issue| issue.code == code));
    }
}
