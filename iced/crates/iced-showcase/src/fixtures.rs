//! Bounded fixture, chrome, theme, and workspace projection slice.

use std::collections::BTreeSet;

use ratcore::chrome_primitives::{
    ChromeDiagnostic, ChromeItem, ChromeSurfaceKind, MeteoriteChromeModel,
    MeteoriteChromeProjection, validate_meteorite_chrome_model,
};
use ratcore::showcase_fixtures::built_in_fixtures;

use crate::replay::{IcedReplayArtifact, iced_workspace_replay_artifacts};
use crate::theme::{IcedThemeInput, IcedThemeProjection, project_iced_theme};

const SUPPORTED_FIXTURES: &[&str] = &[
    "theme.tokens",
    "chrome.shell",
    "workspace-shell.positive",
    "workspace-shell.negative",
];

/// Iced pilot fixture support status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcedFixtureStatus {
    /// Shared fixture has an implemented Iced adapter and evidence.
    Supported,
    /// Fixture is intentionally outside the bounded pilot.
    Unsupported,
    /// Selected fixture is expected but evidence is missing.
    Missing,
}

/// One visible Iced pilot fixture coverage row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedFixtureCoverage {
    /// Shared fixture or replay identity.
    pub fixture_id: String,
    /// Pilot support status.
    pub status: IcedFixtureStatus,
    /// Iced evidence paths.
    pub evidence: Vec<String>,
    /// Unsupported reason.
    pub reason: Option<String>,
    /// Required next action for incomplete rows.
    pub next_action: Option<String>,
}

impl IcedFixtureCoverage {
    fn supported(fixture_id: impl Into<String>, evidence: impl Into<String>) -> Self {
        Self {
            fixture_id: fixture_id.into(),
            status: IcedFixtureStatus::Supported,
            evidence: vec![evidence.into()],
            reason: None,
            next_action: None,
        }
    }

    fn unsupported(
        fixture_id: impl Into<String>,
        reason: impl Into<String>,
        next_action: impl Into<String>,
    ) -> Self {
        Self {
            fixture_id: fixture_id.into(),
            status: IcedFixtureStatus::Unsupported,
            evidence: Vec::new(),
            reason: Some(reason.into()),
            next_action: Some(next_action.into()),
        }
    }
}

/// Stable fixture coverage issue code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcedFixtureIssueCode {
    /// Fixture row is duplicated.
    DuplicateFixture,
    /// Shared or replay fixture row is absent.
    MissingFixture,
    /// Unsupported fixture was incorrectly marked supported.
    UnsupportedClaim,
    /// Supported fixture lacks adapter evidence.
    MissingEvidence,
    /// Incomplete fixture lacks reason or next action.
    MissingGapMetadata,
}

/// Deterministic fixture coverage issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedFixtureIssue {
    /// Stable issue code.
    pub code: IcedFixtureIssueCode,
    /// Fixture identity.
    pub fixture_id: String,
    /// Human-readable explanation.
    pub message: String,
}

/// Builds the complete visible coverage inventory for the bounded pilot.
#[must_use]
pub fn iced_fixture_coverage() -> Vec<IcedFixtureCoverage> {
    let mut rows = built_in_fixtures()
        .into_iter()
        .map(|fixture| match fixture.id.as_str() {
            "theme.tokens" => IcedFixtureCoverage::supported(
                fixture.id.to_string(),
                "iced-showcase::theme::project_iced_theme",
            ),
            "chrome.shell" => IcedFixtureCoverage::supported(
                fixture.id.to_string(),
                "iced-showcase::fixtures::iced_chrome_fixture",
            ),
            "dialog.basic" => IcedFixtureCoverage::unsupported(
                fixture.id.to_string(),
                "dialog lifecycle, focus trap, and native accessibility are outside the pilot",
                "open a focused Iced dialog Cairn only if a maintained consumer needs it",
            ),
            _ => IcedFixtureCoverage::unsupported(
                fixture.id.to_string(),
                "knowledge workflow widgets are outside the bounded Iced fixture slice",
                "add a maintained application consumer before adapting this fixture",
            ),
        })
        .collect::<Vec<_>>();
    rows.extend([
        IcedFixtureCoverage::supported(
            "workspace-shell.positive",
            "docs/generated/iced/workspace-shell-positive.iced-semantic.txt",
        ),
        IcedFixtureCoverage::supported(
            "workspace-shell.negative",
            "docs/generated/iced/workspace-shell-negative.iced-semantic.txt",
        ),
    ]);
    rows.sort_by(|left, right| left.fixture_id.cmp(&right.fixture_id));
    rows
}

/// Validates Iced fixture coverage without changing maintained default scopes.
#[must_use]
pub fn validate_iced_fixture_coverage(rows: &[IcedFixtureCoverage]) -> Vec<IcedFixtureIssue> {
    let expected = built_in_fixtures()
        .into_iter()
        .map(|fixture| fixture.id.to_string())
        .chain([
            "workspace-shell.positive".to_string(),
            "workspace-shell.negative".to_string(),
        ])
        .collect::<BTreeSet<_>>();
    let supported = SUPPORTED_FIXTURES.iter().copied().collect::<BTreeSet<_>>();
    let mut seen = BTreeSet::new();
    let mut issues = Vec::new();
    for row in rows {
        if !seen.insert(row.fixture_id.clone()) {
            issues.push(fixture_issue(
                IcedFixtureIssueCode::DuplicateFixture,
                &row.fixture_id,
                "Iced fixture coverage row is duplicated",
            ));
        }
        if row.status == IcedFixtureStatus::Supported
            && !supported.contains(row.fixture_id.as_str())
        {
            issues.push(fixture_issue(
                IcedFixtureIssueCode::UnsupportedClaim,
                &row.fixture_id,
                "fixture is outside the bounded Iced pilot slice",
            ));
        }
        if row.status == IcedFixtureStatus::Supported
            && row
                .evidence
                .iter()
                .all(|evidence| evidence.trim().is_empty())
        {
            issues.push(fixture_issue(
                IcedFixtureIssueCode::MissingEvidence,
                &row.fixture_id,
                "supported Iced fixture requires adapter evidence",
            ));
        }
        if row.status != IcedFixtureStatus::Supported
            && (row.reason.as_deref().unwrap_or_default().trim().is_empty()
                || row
                    .next_action
                    .as_deref()
                    .unwrap_or_default()
                    .trim()
                    .is_empty())
        {
            issues.push(fixture_issue(
                IcedFixtureIssueCode::MissingGapMetadata,
                &row.fixture_id,
                "incomplete Iced fixture requires a reason and next action",
            ));
        }
    }
    for fixture_id in expected {
        if !seen.contains(&fixture_id) {
            issues.push(fixture_issue(
                IcedFixtureIssueCode::MissingFixture,
                fixture_id,
                "shared fixture is missing from Iced coverage",
            ));
        }
    }
    issues.sort_by(|left, right| {
        format!("{:?}:{}", left.code, left.fixture_id)
            .cmp(&format!("{:?}:{}", right.code, right.fixture_id))
    });
    issues
}

/// Shared theme-token preview projected into Iced-owned values.
#[derive(Debug, Clone, PartialEq)]
pub struct IcedThemeFixture {
    /// Shared fixture identity.
    pub fixture_id: String,
    /// Light and dark Iced projections.
    pub themes: Vec<IcedThemeProjection>,
    /// Shared state labels rendered by the pilot.
    pub state_labels: Vec<String>,
}

/// Builds the `theme.tokens` fixture from shared checked-in presets.
///
/// # Errors
///
/// Returns checked theme diagnostics if any preset is malformed or stale.
pub fn iced_theme_fixture() -> Result<IcedThemeFixture, Vec<crate::theme::IcedThemeIssue>> {
    let mut themes = Vec::new();
    let mut issues = Vec::new();
    for preset in ratcore::generated_theme_tokens::GENERATED_THEME_PRESETS {
        match project_iced_theme(IcedThemeInput::built_in(preset)) {
            Ok(projected) => themes.push(projected),
            Err(mut preset_issues) => issues.append(&mut preset_issues),
        }
    }
    if !issues.is_empty() {
        return Err(issues);
    }
    Ok(IcedThemeFixture {
        fixture_id: "theme.tokens".to_string(),
        themes,
        state_labels: [
            "semantic-colors",
            "emphasis",
            "variants",
            "focused",
            "disabled",
            "danger-warning-success",
        ]
        .into_iter()
        .map(str::to_string)
        .collect(),
    })
}

/// Shared chrome fixture projected for Iced-owned layout and widgets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedChromeFixture {
    /// Shared fixture identity.
    pub fixture_id: String,
    /// Shared safe chrome surfaces used by the Iced view.
    pub surfaces: Vec<MeteoriteChromeProjection>,
    /// Caller-owned content slot identity.
    pub content_slot_id: String,
    /// Stable diagnostics from normal or narrow layout.
    pub diagnostics: Vec<ChromeDiagnostic>,
}

/// Builds title, menu, and status chrome projections at a caller-supplied width.
#[must_use]
pub fn iced_chrome_fixture(width: u16) -> IcedChromeFixture {
    let models = vec![
        MeteoriteChromeModel::new(
            "iced.chrome.title",
            ChromeSurfaceKind::TitleBar,
            "Rats Workspace",
            width,
        )
        .with_content_slot("editor.content")
        .with_items(vec![
            ChromeItem::label("workspace", "Rats Workspace"),
            ChromeItem::control("palette", "Open Command…", "action.palette"),
        ]),
        MeteoriteChromeModel::new(
            "iced.chrome.menu",
            ChromeSurfaceKind::MenuBar,
            "Workspace menu",
            width,
        )
        .with_content_slot("editor.content")
        .with_items(vec![
            ChromeItem::control("file", "File", "action.menu.file"),
            ChromeItem::control("edit", "Edit", "action.menu.edit"),
            ChromeItem::control("view", "View", "action.menu.view"),
            ChromeItem::control("help", "Help", "action.menu.help").with_enabled(false),
        ]),
        MeteoriteChromeModel::new(
            "iced.chrome.status",
            ChromeSurfaceKind::StatusBar,
            "Workspace status",
            width,
        )
        .with_content_slot("editor.content")
        .with_items(vec![
            ChromeItem::label("ready", "Ready"),
            ChromeItem::label("branch", "branch main"),
            ChromeItem::label("sync", "synced"),
        ]),
    ];
    let surfaces = models
        .iter()
        .map(validate_meteorite_chrome_model)
        .collect::<Vec<_>>();
    let diagnostics = surfaces
        .iter()
        .flat_map(|surface| surface.diagnostics.iter().cloned())
        .collect();
    IcedChromeFixture {
        fixture_id: "chrome.shell".to_string(),
        surfaces,
        content_slot_id: "editor.content".to_string(),
        diagnostics,
    }
}

/// Returns the positive and negative shared workspace states for Iced cards.
#[must_use]
pub fn iced_workspace_fixture() -> Vec<IcedReplayArtifact> {
    iced_workspace_replay_artifacts()
}

fn fixture_issue(
    code: IcedFixtureIssueCode,
    fixture_id: impl Into<String>,
    message: impl Into<String>,
) -> IcedFixtureIssue {
    IcedFixtureIssue {
        code,
        fixture_id: fixture_id.into(),
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratcore::chrome_primitives::ChromeDiagnosticCode;

    #[test]
    fn bounded_coverage_keeps_supported_and_unsupported_rows_visible() {
        let rows = iced_fixture_coverage();
        assert!(validate_iced_fixture_coverage(&rows).is_empty());
        assert_eq!(
            rows.iter()
                .filter(|row| row.status == IcedFixtureStatus::Supported)
                .count(),
            4
        );
        assert!(rows.iter().any(|row| {
            row.fixture_id == "dialog.basic"
                && row.status == IcedFixtureStatus::Unsupported
                && row.reason.is_some()
        }));
    }

    #[test]
    fn malformed_coverage_rejects_duplicate_claim_gap_and_missing_rows() {
        let row = IcedFixtureCoverage {
            fixture_id: "knowledge.workflow".to_string(),
            status: IcedFixtureStatus::Supported,
            evidence: Vec::new(),
            reason: None,
            next_action: None,
        };
        let issues = validate_iced_fixture_coverage(&[row.clone(), row]);
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == IcedFixtureIssueCode::DuplicateFixture)
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == IcedFixtureIssueCode::UnsupportedClaim)
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == IcedFixtureIssueCode::MissingEvidence)
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == IcedFixtureIssueCode::MissingFixture)
        );
    }

    #[test]
    fn theme_chrome_and_workspace_projections_preserve_shared_semantics() {
        let theme = iced_theme_fixture().expect("built-in theme fixture");
        assert_eq!(theme.fixture_id, "theme.tokens");
        assert_eq!(theme.themes.len(), 2);
        assert!(theme.state_labels.contains(&"disabled".to_string()));

        let normal = iced_chrome_fixture(120);
        assert_eq!(normal.content_slot_id, "editor.content");
        assert!(
            normal
                .surfaces
                .iter()
                .flat_map(|surface| &surface.items)
                .any(|item| item
                    .action_id
                    .as_ref()
                    .is_some_and(|id| id.as_str() == "action.palette"))
        );
        assert!(
            normal
                .surfaces
                .iter()
                .flat_map(|surface| &surface.items)
                .any(|item| item.id.as_str() == "help" && !item.enabled)
        );

        let narrow = iced_chrome_fixture(8);
        assert!(
            narrow
                .diagnostics
                .iter()
                .any(|diagnostic| { diagnostic.code == ChromeDiagnosticCode::Overflow })
        );
        assert!(
            narrow
                .surfaces
                .iter()
                .flat_map(|surface| &surface.items)
                .any(|item| item.truncated)
        );

        let workspace = iced_workspace_fixture();
        assert_eq!(workspace.len(), 2);
        assert!(
            workspace
                .iter()
                .any(|row| row.fixture_id == "workspace-shell.negative"
                    && !row.diagnostics.is_empty())
        );
    }
}
