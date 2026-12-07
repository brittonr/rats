//! Bounded fixture, chrome, theme, and workspace projection slice.

use std::collections::BTreeSet;

use ratcore::chrome_primitives::{
    ChromeDiagnostic, ChromeItem, ChromeSurfaceKind, MeteoriteChromeModel,
    MeteoriteChromeProjection, validate_meteorite_chrome_model,
};
use ratcore::headless_components::{
    DialogActionId, DialogCatalog, DialogControlDescriptor, DialogControlId, DialogControlKind,
    DialogPolicy, OverlayDiagnostic, OverlayDisposition, OverlayGeneration, OverlayIntent,
};
use ratcore::showcase_fixtures::built_in_fixtures;

use crate::replay::{IcedReplayArtifact, iced_workspace_replay_artifacts};
use iced_widgets::dialog::{IcedDialogAdapter, IcedDialogEvent};
use iced_widgets::theme::{IcedThemeProjection, built_in_iced_themes};

const SUPPORTED_FIXTURES: &[&str] = &[
    "theme.tokens",
    "chrome.shell",
    "dialog.basic",
    "workspace-shell.positive",
    "workspace-shell.negative",
];

/// Title of the shared `dialog.basic` snapshot. A test pins it to the shared artifact.
pub const DIALOG_BASIC_TITLE: &str = "Delete note?";
/// Body copy of the shared `dialog.basic` snapshot. A test pins it to the shared artifact.
pub const DIALOG_BASIC_BODY: &str = "This action keeps the deterministic fixture body visible.";

/// Whether `fixture_id` names a shared fixture this crate projects, draws, and captures.
#[must_use]
pub fn is_supported_fixture(fixture_id: &str) -> bool {
    SUPPORTED_FIXTURES.contains(&fixture_id)
}

/// Iced fixture support status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcedFixtureStatus {
    /// Shared fixture has an implemented Iced adapter and evidence.
    Supported,
    /// Fixture is outside the supported Iced fixture set.
    Unsupported,
    /// Selected fixture is expected but evidence is missing.
    Missing,
}

/// One visible Iced fixture coverage row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedFixtureCoverage {
    /// Shared fixture or replay identity.
    pub fixture_id: String,
    /// Support status.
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

/// Builds the complete visible coverage inventory.
#[must_use]
pub fn iced_fixture_coverage() -> Vec<IcedFixtureCoverage> {
    let mut rows = built_in_fixtures()
        .into_iter()
        .map(|fixture| match fixture.id.as_str() {
            "theme.tokens" => IcedFixtureCoverage::supported(
                fixture.id.to_string(),
                "iced-widgets::theme::project_iced_theme",
            ),
            "chrome.shell" => IcedFixtureCoverage::supported(
                fixture.id.to_string(),
                "iced-showcase::fixtures::iced_chrome_fixture",
            ),
            "dialog.basic" => IcedFixtureCoverage::supported(
                fixture.id.to_string(),
                "iced-showcase::fixtures::iced_dialog_fixture",
            ),
            _ => IcedFixtureCoverage::unsupported(
                fixture.id.to_string(),
                "knowledge workflow widgets have no Iced adapter",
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
    for row in &mut rows {
        if row.status == IcedFixtureStatus::Supported {
            row.evidence
                .push(crate::visual::artifact_path(&row.fixture_id));
        }
    }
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
                "fixture is outside the supported Iced fixture set",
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
    /// Shared state labels rendered by the Iced shell.
    pub state_labels: Vec<String>,
}

/// Builds the `theme.tokens` fixture from shared checked-in presets.
///
/// # Errors
///
/// Returns checked theme diagnostics if any preset is malformed or stale.
pub fn iced_theme_fixture() -> Result<IcedThemeFixture, Vec<iced_widgets::theme::IcedThemeIssue>> {
    let themes = built_in_iced_themes()?;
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
    let models = [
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

/// The shared `dialog.basic` fixture projected into the Iced dialog adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedDialogFixture {
    /// Shared fixture identity.
    pub fixture_id: String,
    /// Caller-owned body copy drawn between the title and the controls.
    pub body: String,
    /// Open modal dialog whose focus starts on the primary action.
    pub adapter: IcedDialogAdapter,
}

/// Builds `dialog.basic`: an open modal with a primary Delete and a Cancel.
///
/// # Errors
///
/// Returns the shared overlay diagnostic if the built-in catalog is rejected.
pub fn iced_dialog_fixture() -> Result<IcedDialogFixture, OverlayDiagnostic> {
    let catalog = DialogCatalog {
        generation: OverlayGeneration::new(1),
        title: DIALOG_BASIC_TITLE.to_string(),
        controls: vec![
            dialog_control(
                "delete",
                1,
                "Delete",
                DialogControlKind::Accept(DialogActionId::new("dialog.basic.delete")),
            ),
            dialog_control(
                "cancel",
                2,
                "Cancel",
                DialogControlKind::Cancel(Some(DialogActionId::new("dialog.basic.cancel"))),
            ),
        ],
    };
    let mut adapter = IcedDialogAdapter::new(catalog, DialogPolicy::default())?;
    let _ = adapter.sync_open(true, None);
    Ok(IcedDialogFixture {
        fixture_id: "dialog.basic".to_string(),
        body: DIALOG_BASIC_BODY.to_string(),
        adapter,
    })
}

fn dialog_control(
    id: &str,
    order: u16,
    label: &str,
    kind: DialogControlKind,
) -> DialogControlDescriptor {
    DialogControlDescriptor {
        id: DialogControlId::new(id),
        order,
        label: label.to_string(),
        kind,
        enabled: true,
    }
}

/// What one dialog event did, for the shell to show or record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedDialogOutcome {
    /// Intents the shared dialog model proposed.
    pub intents: Vec<OverlayIntent>,
    /// Stable diagnostics, empty unless the shared model rejected the event.
    pub diagnostics: Vec<String>,
}

impl IcedDialogOutcome {
    /// Short stable label: the proposed action, the dismissal reason, or `none`.
    #[must_use]
    pub fn label(&self) -> String {
        self.intents
            .iter()
            .find_map(|intent| match intent {
                OverlayIntent::DialogActivation { action, .. } => {
                    Some(format!("activated:{}", action.as_str()))
                }
                OverlayIntent::Dismissed(reason) => Some(format!("dismissed:{reason:?}")),
                _ => None,
            })
            .unwrap_or_else(|| "none".to_string())
    }
}

impl IcedDialogFixture {
    /// Applies one adapter event and keeps the fixture on screen.
    ///
    /// A showcase fixture is always visible, so an accepted or dismissed dialog opens again
    /// with its initial focus. The returned outcome still reports what the event did.
    pub fn apply(&mut self, event: IcedDialogEvent) -> IcedDialogOutcome {
        let transition = self.adapter.handle_event(event);
        let diagnostics = if transition.disposition == OverlayDisposition::Rejected {
            transition
                .diagnostics
                .iter()
                .map(|diagnostic| format!("dialog:{diagnostic:?}"))
                .collect()
        } else {
            Vec::new()
        };
        let _ = self.adapter.sync_open(true, None);
        IcedDialogOutcome {
            intents: transition.intents,
            diagnostics,
        }
    }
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
            5
        );
        assert!(rows.iter().any(|row| {
            row.fixture_id == "knowledge.workflow"
                && row.status == IcedFixtureStatus::Unsupported
                && row.reason.is_some()
                && row.next_action.is_some()
        }));
    }

    #[test]
    fn every_supported_row_carries_its_adapter_and_its_visual_capture_as_evidence() {
        for row in iced_fixture_coverage()
            .into_iter()
            .filter(|row| row.status == IcedFixtureStatus::Supported)
        {
            assert!(
                row.evidence
                    .contains(&crate::visual::artifact_path(&row.fixture_id)),
                "{} names its visual capture",
                row.fixture_id
            );
            assert!(
                row.evidence.len() >= 2,
                "{} names an adapter or artifact besides the capture",
                row.fixture_id
            );
        }
    }

    #[test]
    fn the_shared_catalog_and_the_iced_coverage_agree_on_what_iced_supports() {
        let iced = rats_verify::renderer_target_policy::FAMILY_ICED;
        let coverage = iced_fixture_coverage();
        let parity_rows = ratcore::showcase_fixtures::built_in_fixture_parity_rows();
        let fixtures = built_in_fixtures();
        assert!(!fixtures.is_empty());
        for fixture in fixtures {
            let id = fixture.id.as_str();
            let cell = fixture
                .renderer_cells
                .iter()
                .find(|cell| cell.family.as_str() == iced)
                .unwrap_or_else(|| panic!("{id} has an Iced catalog cell"));
            let row = coverage
                .iter()
                .find(|row| row.fixture_id == id)
                .unwrap_or_else(|| panic!("{id} has an Iced coverage row"));
            let parity = parity_rows
                .iter()
                .find(|row| row.fixture_id.as_str() == id)
                .unwrap_or_else(|| panic!("{id} has a parity row"))
                .renderer_cells
                .iter()
                .find(|cell| cell.family.as_str() == iced)
                .unwrap_or_else(|| panic!("{id} has an Iced parity cell"));

            let supported = row.status == IcedFixtureStatus::Supported;
            assert_eq!(cell.supported, supported, "{id}: catalog cell vs coverage");
            assert_eq!(parity.supported, supported, "{id}: parity cell vs coverage");
            let expected_evidence = if supported {
                ratcore::showcase_fixtures::FixtureParityEvidenceStatus::Complete
            } else {
                ratcore::showcase_fixtures::FixtureParityEvidenceStatus::Unsupported
            };
            assert_eq!(parity.evidence, expected_evidence, "{id}: parity evidence");
            if !supported {
                assert!(
                    cell.reason
                        .as_deref()
                        .is_some_and(|reason| reason.contains("next action:")),
                    "{id}: the catalog reason names the next action: {:?}",
                    cell.reason
                );
                assert!(row.reason.is_some() && row.next_action.is_some(), "{id}");
            }
        }
    }

    #[test]
    fn the_dialog_fixture_is_exactly_the_shared_dialog_basic_snapshot_content() {
        let fixture = iced_dialog_fixture().expect("built-in dialog fixture");
        let projection = fixture.adapter.projection();
        assert!(projection.open, "the shared snapshot shows an open dialog");

        let mut expected = vec![
            format!(
                "    <h1 id=\"dialog-basic-title\">{}</h1>",
                projection.title
            ),
            format!("    <p>{}</p>", fixture.body),
        ];
        expected.extend(projection.controls.iter().map(|control| {
            if control.focused {
                format!("    <button data-focus=\"true\">{}</button>", control.label)
            } else {
                format!("    <button>{}</button>", control.label)
            }
        }));
        let block = expected.join("\n");

        let artifact = rats_verify::snapshot_docs::built_in_snapshot_artifacts()
            .into_iter()
            .find(|artifact| {
                artifact.path == "docs/generated/snapshots/dialog-basic.meteorite.html"
            })
            .expect("shared dialog.basic Meteorite artifact");
        let text = String::from_utf8(artifact.bytes.clone()).expect("artifact is UTF-8 text");
        assert!(
            text.contains(&block),
            "the Iced dialog must project the shared snapshot content in order:\n{block}\n--- shared artifact ---\n{text}"
        );
    }

    #[test]
    fn the_dialog_fixture_opens_with_the_primary_action_focused_and_both_actions_enabled() {
        let fixture = iced_dialog_fixture().expect("built-in dialog fixture");
        assert_eq!(fixture.fixture_id, "dialog.basic");
        let projection = fixture.adapter.projection();
        let controls = projection
            .controls
            .iter()
            .map(|control| (control.id.as_str(), control.focused, control.enabled))
            .collect::<Vec<_>>();
        assert_eq!(
            controls,
            vec![("delete", true, true), ("cancel", false, true)]
        );
    }

    #[test]
    fn the_dialog_fixture_keeps_the_shared_controls_enter_accepts_and_escape_closes() {
        use ratcore::action_registry::{LogicalKey, LogicalKeystroke};
        use ratcore::headless_components::{DismissalReason, OverlayIntent};

        let stroke =
            |key| LogicalKeystroke::try_new(key, Vec::new()).expect("unmodified keystroke");

        let mut accepting = iced_dialog_fixture()
            .expect("built-in dialog fixture")
            .adapter;
        let accepted = accepting
            .handle_keystroke(&stroke(LogicalKey::Enter))
            .expect("Enter is a dialog key");
        assert!(
            accepted.intents.contains(&OverlayIntent::DialogActivation {
                generation: OverlayGeneration::new(1),
                control: DialogControlId::new("delete"),
                action: DialogActionId::new("dialog.basic.delete"),
            }),
            "Enter activates the focused primary action: {:?}",
            accepted.intents
        );

        let mut closing = iced_dialog_fixture()
            .expect("built-in dialog fixture")
            .adapter;
        let escaped = closing
            .handle_keystroke(&stroke(LogicalKey::Escape))
            .expect("Escape is a dialog key");
        assert!(
            escaped
                .intents
                .contains(&OverlayIntent::Dismissed(DismissalReason::Escape)),
            "Escape dismisses: {:?}",
            escaped.intents
        );
        assert!(!closing.projection().open, "Escape closes the dialog");
    }

    #[test]
    fn a_pressed_control_reports_its_action_and_the_fixture_stays_open_with_initial_focus() {
        let mut fixture = iced_dialog_fixture().expect("built-in dialog fixture");
        let initial = fixture.adapter.projection();
        let press = |id: &str| IcedDialogEvent::ControlPressed(DialogControlId::new(id));

        let accepted = fixture.apply(press("delete"));
        assert_eq!(accepted.label(), "activated:dialog.basic.delete");
        assert!(accepted.diagnostics.is_empty());
        assert_eq!(
            fixture.adapter.projection(),
            initial,
            "open again as at the start"
        );

        let cancelled = fixture.apply(press("cancel"));
        assert_eq!(cancelled.label(), "activated:dialog.basic.cancel");
        assert_eq!(
            fixture.adapter.projection(),
            initial,
            "pointer focus on Cancel does not outlive the reopen"
        );

        let closed = fixture.apply(IcedDialogEvent::ClosePressed);
        assert_eq!(closed.label(), "dismissed:CloseButton");
        assert_eq!(fixture.adapter.projection(), initial);
    }

    #[test]
    fn an_event_the_shared_model_rejects_becomes_a_stable_diagnostic_and_changes_nothing() {
        let mut fixture = iced_dialog_fixture().expect("built-in dialog fixture");
        let initial = fixture.adapter.projection();

        let rejected = fixture.apply(IcedDialogEvent::ControlPressed(DialogControlId::new(
            "missing",
        )));
        assert_eq!(rejected.label(), "none");
        assert!(
            !rejected.diagnostics.is_empty()
                && rejected
                    .diagnostics
                    .iter()
                    .all(|diagnostic| diagnostic.starts_with("dialog:")),
            "rejection is reported: {:?}",
            rejected.diagnostics
        );
        assert_eq!(fixture.adapter.projection(), initial);

        let ignored = fixture.apply(IcedDialogEvent::Backdrop);
        assert_eq!(ignored.label(), "none");
        assert!(
            ignored.diagnostics.is_empty(),
            "an ignored event is not a rejection"
        );
        assert_eq!(fixture.adapter.projection(), initial);
    }

    #[test]
    fn the_dialog_fixture_wires_its_default_accept_and_cancel_controls() {
        let mut fixture = iced_dialog_fixture().expect("built-in dialog fixture");
        let accepted = fixture.adapter.accept();
        assert!(
            accepted.intents.iter().any(|intent| matches!(
                intent,
                OverlayIntent::DialogActivation { control, .. } if control.as_str() == "delete"
            )),
            "accept activates Delete: {:?}",
            accepted.intents
        );

        let mut fixture = iced_dialog_fixture().expect("built-in dialog fixture");
        let cancelled = fixture.adapter.cancel();
        assert!(
            cancelled.intents.iter().any(|intent| matches!(
                intent,
                OverlayIntent::DialogActivation { control, .. } if control.as_str() == "cancel"
            )),
            "cancel activates Cancel: {:?}",
            cancelled.intents
        );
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
