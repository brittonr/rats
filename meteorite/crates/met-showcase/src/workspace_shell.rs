const WORKSPACE_LIVE: &str = "workspace:main";
const WORKSPACE_PERSISTED: &str = "workspace:main:persisted";
const TAB_MAIN_LIVE: &str = "tab:main";
const TAB_MAIN_PERSISTED: &str = "tab:main:persisted";
const PANE_EDITOR_LIVE: &str = "pane:editor";
const PANE_EDITOR_PERSISTED: &str = "pane:editor:persisted";
const PANE_LOG_LIVE: &str = "pane:log";
const PANE_LOG_PERSISTED: &str = "pane:log:persisted";
const PANE_TASK_LIVE: &str = "pane:task";
const PANE_TASK_PERSISTED: &str = "pane:task:persisted";
const PANE_DONE_LIVE: &str = "pane:done";
const PANE_DONE_PERSISTED: &str = "pane:done:persisted";
const PANE_UNKNOWN_LIVE: &str = "pane:unknown";
const PANE_UNKNOWN_PERSISTED: &str = "pane:unknown:persisted";
const ACTION_SPLIT: &str = "workspace.split.background";
const ACTION_CLOSE: &str = "workspace.close.disabled";
const MISSING_ADAPTER_REASON: &str = "missing adapter";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Projection {
    pub(super) view: ratcore::terminal_ide_kit::WorkspaceShellViewModel,
    pub(super) action_labels: Vec<String>,
    pub(super) diagnostic_labels: Vec<String>,
    pub(super) evidence_rows: Vec<EvidenceRow>,
    pub(super) renderer_snapshots: Vec<RendererSnapshotRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct EvidenceRow {
    pub(super) fixture_id: String,
    pub(super) scenario: String,
    pub(super) state_hash: String,
    pub(super) snapshot_hash: String,
    pub(super) diagnostics: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RendererSnapshotRow {
    pub(super) fixture_id: String,
    pub(super) renderer: String,
    pub(super) artifact_path: String,
    pub(super) generator: String,
    pub(super) blake3: String,
}

pub(super) fn projection() -> Projection {
    let model = workspace_model();
    let actions = workspace_actions();
    let view = ratcore::terminal_ide_kit::build_workspace_shell_view_model(&model, &actions);
    Projection {
        action_labels: met_widgets::workspace_action_labels(&view),
        diagnostic_labels: met_widgets::workspace_diagnostic_labels(&view),
        evidence_rows: replay_evidence_rows(),
        renderer_snapshots: renderer_snapshot_rows(),
        view,
    }
}

fn workspace_model() -> ratcore::terminal_ide_kit::WorkspaceShellModel {
    ratcore::terminal_ide_kit::WorkspaceShellModel::new(vec![ratcore::terminal_ide_kit::WorkspaceShellWorkspace::new(
        WORKSPACE_LIVE,
        WORKSPACE_PERSISTED,
        "Workspace Shell",
        vec![ratcore::terminal_ide_kit::WorkspaceShellTab::new(
            TAB_MAIN_LIVE,
            TAB_MAIN_PERSISTED,
            "Main",
            vec![
                pane(
                    PANE_EDITOR_LIVE,
                    PANE_EDITOR_PERSISTED,
                    "Editor",
                    ratcore::terminal_ide_kit::WorkspaceTaskStatus::Working,
                ),
                pane(
                    PANE_LOG_LIVE,
                    PANE_LOG_PERSISTED,
                    "Logs",
                    ratcore::terminal_ide_kit::WorkspaceTaskStatus::Blocked,
                ),
                pane(PANE_TASK_LIVE, PANE_TASK_PERSISTED, "Task", ratcore::terminal_ide_kit::WorkspaceTaskStatus::Idle),
                pane(PANE_DONE_LIVE, PANE_DONE_PERSISTED, "Done", ratcore::terminal_ide_kit::WorkspaceTaskStatus::Done),
                pane(
                    PANE_UNKNOWN_LIVE,
                    PANE_UNKNOWN_PERSISTED,
                    "Unknown",
                    ratcore::terminal_ide_kit::WorkspaceTaskStatus::Unknown,
                )
                .with_diagnostic(ratcore::terminal_ide_kit::WorkspaceShellDiagnostic::new(
                    ratcore::terminal_ide_kit::WorkspaceShellDiagnosticCode::MissingStatusAdapter,
                    PANE_UNKNOWN_LIVE,
                    MISSING_ADAPTER_REASON,
                )),
            ],
        )],
    )])
}

fn pane(
    live_id: &str,
    persisted_id: &str,
    title: &str,
    status: ratcore::terminal_ide_kit::WorkspaceTaskStatus,
) -> ratcore::terminal_ide_kit::WorkspaceShellPane {
    ratcore::terminal_ide_kit::WorkspaceShellPane::new(live_id, persisted_id, title, status)
        .with_content_summary(format!("{title} summary"))
}

fn workspace_actions() -> ratcore::terminal_ide_kit::WorkspaceShellActionSurfaces {
    ratcore::terminal_ide_kit::project_workspace_shell_actions(
        vec![
            ratcore::terminal_ide_kit::WorkspaceShellActionDescriptor::new(
                ACTION_SPLIT,
                "Split background pane",
                ratcore::terminal_ide_kit::WorkspaceFocusPolicy::Preserve,
            ),
            ratcore::terminal_ide_kit::WorkspaceShellActionDescriptor::new(
                ACTION_CLOSE,
                "Close locked pane",
                ratcore::terminal_ide_kit::WorkspaceFocusPolicy::Transfer,
            )
            .disabled(MISSING_ADAPTER_REASON),
        ],
        ratcore::action_registry::BindingCatalogBuilder::application_defaults(1)
            .bind(
                ratcore::action_registry::APPLICATION_DEFAULT_LAYER_ID,
                ACTION_SPLIT,
                "Ctrl+\\",
            )
            .expect("split binding"),
        1,
        &ratcore::action_registry::RendererKeyCapabilities::meteorite(),
    )
}

fn replay_evidence_rows() -> Vec<EvidenceRow> {
    rats_verify::interaction_replay::workspace_shell_replay_evidence()
        .rows
        .into_iter()
        .map(|row| EvidenceRow {
            fixture_id: row.fixture_id,
            scenario: row.scenario,
            state_hash: row.state_hash,
            snapshot_hash: row.snapshot_hash,
            diagnostics: row.diagnostics,
        })
        .collect()
}

fn renderer_snapshot_rows() -> Vec<RendererSnapshotRow> {
    rats_verify::interaction_replay::workspace_shell_renderer_snapshots()
        .into_iter()
        .map(|artifact| RendererSnapshotRow {
            fixture_id: artifact.fixture_id,
            renderer: artifact.renderer,
            artifact_path: artifact.artifact_path,
            generator: artifact.generator,
            blake3: artifact.blake3,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_exposes_normal_and_edge_workspace_state() {
        let projection = projection();

        assert!(projection.view.workspaces[0].tabs[0].panes.iter().any(|pane| pane.status == "working"));
        assert!(projection.view.workspaces[0].tabs[0].panes.iter().any(|pane| pane.status == "unknown"));
        assert!(
            projection.view.workspaces[0].tabs[0]
                .panes
                .iter()
                .flat_map(|pane| &pane.diagnostics)
                .any(|diagnostic| diagnostic.subject == PANE_UNKNOWN_LIVE)
        );
    }

    #[test]
    fn projection_keeps_disabled_actions_visible() {
        let projection = projection();

        assert!(projection.action_labels.iter().any(|label| label == "Close locked pane:disabled"));
    }

    #[test]
    fn projection_includes_replay_evidence_rows() {
        let projection = projection();

        assert!(projection.evidence_rows.iter().any(|row| row.fixture_id == "workspace-shell.positive"));
        assert!(
            projection
                .evidence_rows
                .iter()
                .any(|row| row.fixture_id == "workspace-shell.negative" && row.diagnostics.contains("DisabledAction"))
        );
    }

    #[test]
    fn projection_includes_renderer_snapshot_artifact_rows() {
        let projection = projection();

        assert!(projection.renderer_snapshots.iter().any(|row| {
            row.fixture_id == "workspace-shell.positive"
                && row.renderer == "meteorite-dom"
                && row.artifact_path.ends_with("workspace-shell-positive.meteorite.html")
                && !row.blake3.is_empty()
        }));
        assert!(projection.renderer_snapshots.iter().any(|row| {
            row.fixture_id == "workspace-shell.negative"
                && row.renderer == "subwayrat-tui"
                && row.generator == "workspace-shell-replay-snapshots-v1"
        }));
    }
}
