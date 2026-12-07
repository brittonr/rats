use super::*;

#[path = "tests/routing.rs"]
mod contextual_routing;
#[path = "tests/validation.rs"]
mod validation;

const WORKSPACE_LIVE: &str = "workspace:1";
const WORKSPACE_PERSISTED: &str = "workspace:persisted";
const TAB_LIVE: &str = "tab:1";
const TAB_PERSISTED: &str = "tab:persisted";
const PANE_EDITOR_LIVE: &str = "pane:editor";
const PANE_EDITOR_PERSISTED: &str = "pane:editor:persisted";
const PANE_LOG_LIVE: &str = "pane:log";
const PANE_LOG_PERSISTED: &str = "pane:log:persisted";
const PANE_TASK_LIVE: &str = "pane:task";
const PANE_TASK_PERSISTED: &str = "pane:task:persisted";
const ACTION_SPLIT: &str = "workspace.split.background";
const ACTION_DISABLED: &str = "workspace.close.disabled";
const DISABLED_REASON: &str = "pane is locked";

#[test]
fn model_constructs_focus_and_status_rollups() {
    let model = sample_model();

    let rollup = workspace_status_rollup(&model.workspaces[0]);

    assert_eq!(
        model.focus.as_ref().map(|focus| focus.pane.as_str()),
        Some(PANE_EDITOR_LIVE)
    );
    assert_eq!(rollup.working, 1);
    assert_eq!(rollup.blocked, 1);
    assert_eq!(rollup.done, 1);
    assert_eq!(rollup.idle, 1);
    assert_eq!(rollup.unknown, 1);
    assert_eq!(rollup.overall, WorkspaceTaskStatus::Blocked);
}

#[test]
fn reducer_splits_background_pane_without_stealing_focus() {
    let model = sample_model();
    let command = WorkspaceShellCommand::SplitPane {
        workspace: WorkspaceId::new(WORKSPACE_LIVE),
        tab: WorkspaceTabId::new(TAB_LIVE),
        target_pane: WorkspacePaneId::new(PANE_EDITOR_LIVE),
        pane: task_pane(),
        axis: WorkspaceSplitAxis::Horizontal,
        focus_policy: WorkspaceFocusPolicy::Preserve,
    };

    let output = reduce_workspace_shell_command(&model, &command);

    assert!(output.diagnostics.is_empty());
    assert_eq!(output.effects.len(), 1);
    assert_eq!(
        output.model.focus.as_ref().map(|focus| focus.pane.as_str()),
        Some(PANE_EDITOR_LIVE)
    );
    assert!(
        output.model.workspaces[0].tabs[0]
            .panes
            .iter()
            .any(|pane| pane.live_id == PANE_TASK_LIVE)
    );
}

#[test]
fn invalid_command_preserves_state_and_emits_no_effects() {
    let model = sample_model().with_retired_live_id(WorkspacePaneId::new(PANE_TASK_LIVE));
    let command = WorkspaceShellCommand::FocusPane {
        workspace: WorkspaceId::new(WORKSPACE_LIVE),
        tab: WorkspaceTabId::new(TAB_LIVE),
        pane: WorkspacePaneId::new(PANE_TASK_LIVE),
    };

    let output = reduce_workspace_shell_command(&model, &command);

    assert_eq!(output.model, model);
    assert!(output.effects.is_empty());
    assert_diagnostic(
        &output.diagnostics,
        WorkspaceShellDiagnosticCode::StaleLiveId,
    );
}

#[test]
fn closing_a_pane_in_a_background_tab_repairs_that_tabs_active_pane() {
    let log = WorkspaceShellPane::new(
        PANE_LOG_LIVE,
        PANE_LOG_PERSISTED,
        "logs",
        WorkspaceTaskStatus::Idle,
    );
    let model = WorkspaceShellModel::new(vec![WorkspaceShellWorkspace::new(
        WORKSPACE_LIVE,
        WORKSPACE_PERSISTED,
        "workspace",
        vec![
            WorkspaceShellTab::new(TAB_LIVE, TAB_PERSISTED, "main", vec![editor_pane(), log]),
            WorkspaceShellTab::new("tab:2", "tab:2:persisted", "other", vec![task_pane()]),
        ],
    )]);
    let focus_other_tab = WorkspaceShellCommand::FocusPane {
        workspace: WorkspaceId::new(WORKSPACE_LIVE),
        tab: WorkspaceTabId::new("tab:2"),
        pane: WorkspacePaneId::new(PANE_TASK_LIVE),
    };
    let model = reduce_workspace_shell_command(&model, &focus_other_tab).model;
    let close_editor = WorkspaceShellCommand::ClosePane {
        workspace: WorkspaceId::new(WORKSPACE_LIVE),
        tab: WorkspaceTabId::new(TAB_LIVE),
        pane: WorkspacePaneId::new(PANE_EDITOR_LIVE),
    };

    let output = reduce_workspace_shell_command(&model, &close_editor);

    assert!(output.diagnostics.is_empty());
    assert_eq!(
        output.model.workspaces[0].tabs[0].active_pane,
        Some(WorkspacePaneId::new(PANE_LOG_LIVE))
    );
    assert_eq!(
        output.model.focus.as_ref().map(|focus| focus.pane.as_str()),
        Some(PANE_TASK_LIVE)
    );
}

#[test]
fn create_tab_rejects_panes_that_reuse_existing_ids() {
    let model = sample_model();
    let create = |tab: WorkspaceShellTab| WorkspaceShellCommand::CreateTab {
        workspace: WorkspaceId::new(WORKSPACE_LIVE),
        tab,
        focus_policy: WorkspaceFocusPolicy::Transfer,
    };
    let live_copy = WorkspaceShellTab::new(
        "tab:2",
        "tab:2:persisted",
        "copy",
        vec![WorkspaceShellPane::new(
            PANE_EDITOR_LIVE,
            "pane:editor:copy",
            "copy",
            WorkspaceTaskStatus::Idle,
        )],
    );
    let persisted_copy = WorkspaceShellTab::new(
        "tab:3",
        "tab:3:persisted",
        "copy",
        vec![WorkspaceShellPane::new(
            "pane:fresh",
            PANE_EDITOR_PERSISTED,
            "copy",
            WorkspaceTaskStatus::Idle,
        )],
    );
    let twin_panes = WorkspaceShellTab::new(
        "tab:4",
        "tab:4:persisted",
        "twins",
        vec![task_pane(), task_pane()],
    );

    let live = reduce_workspace_shell_command(&model, &create(live_copy));
    let persisted = reduce_workspace_shell_command(&model, &create(persisted_copy));
    let twins = reduce_workspace_shell_command(&model, &create(twin_panes));

    for output in [&live, &persisted, &twins] {
        assert_eq!(output.model, model);
        assert!(output.effects.is_empty());
    }
    assert_diagnostic(
        &live.diagnostics,
        WorkspaceShellDiagnosticCode::DuplicateLiveId,
    );
    assert_diagnostic(
        &persisted.diagnostics,
        WorkspaceShellDiagnosticCode::DuplicatePersistedId,
    );
    assert_diagnostic(
        &twins.diagnostics,
        WorkspaceShellDiagnosticCode::DuplicateLiveId,
    );
}

#[test]
fn a_retired_pane_id_cannot_be_reused_by_a_new_pane() {
    let close_log = WorkspaceShellCommand::ClosePane {
        workspace: WorkspaceId::new(WORKSPACE_LIVE),
        tab: WorkspaceTabId::new(TAB_LIVE),
        pane: WorkspacePaneId::new(PANE_LOG_LIVE),
    };
    let closed = reduce_workspace_shell_command(&sample_model(), &close_log).model;
    let reuse = WorkspaceShellCommand::SplitPane {
        workspace: WorkspaceId::new(WORKSPACE_LIVE),
        tab: WorkspaceTabId::new(TAB_LIVE),
        target_pane: WorkspacePaneId::new(PANE_EDITOR_LIVE),
        pane: WorkspaceShellPane::new(
            PANE_LOG_LIVE,
            "pane:log:v2",
            "logs again",
            WorkspaceTaskStatus::Idle,
        ),
        axis: WorkspaceSplitAxis::Horizontal,
        focus_policy: WorkspaceFocusPolicy::Preserve,
    };

    let output = reduce_workspace_shell_command(&closed, &reuse);

    assert_eq!(output.model, closed);
    assert_diagnostic(
        &output.diagnostics,
        WorkspaceShellDiagnosticCode::StaleLiveId,
    );
}

#[test]
fn workspace_actions_project_consistent_metadata_across_surfaces() {
    let surfaces = sample_action_surfaces();

    let workspace_projection = surfaces
        .workspace
        .iter()
        .find(|action| action.action_id == ACTION_SPLIT)
        .expect("split action is projected");

    assert!(
        surfaces
            .keymap
            .iter()
            .any(|item| item.action_id == ACTION_SPLIT)
    );
    assert!(
        surfaces
            .menu
            .iter()
            .any(|item| item.action_id == ACTION_SPLIT)
    );
    assert!(
        surfaces
            .palette
            .iter()
            .any(|item| item.action_id == ACTION_SPLIT)
    );
    let help_entry = surfaces
        .help
        .iter()
        .flat_map(|section| section.entries.iter())
        .find(|entry| entry.action_id == ACTION_SPLIT)
        .expect("split help entry");
    assert_eq!(help_entry.bindings[0].sequence_label, "Ctrl+\\");
    assert_eq!(
        workspace_projection.focus_policy,
        WorkspaceFocusPolicy::Preserve
    );
}

#[test]
fn disabled_workspace_action_fails_closed_in_all_projections() {
    let surfaces = sample_action_surfaces();
    let disabled = surfaces
        .workspace
        .iter()
        .find(|action| action.action_id == ACTION_DISABLED)
        .expect("disabled action is projected");

    assert!(!disabled.enabled);
    assert_eq!(disabled.disabled_reason.as_deref(), Some(DISABLED_REASON));
    assert!(disabled.diagnostic.is_some());
    assert!(
        surfaces
            .palette
            .iter()
            .any(|item| item.action_id == ACTION_DISABLED && !item.enabled)
    );
}

#[test]
fn view_model_contains_renderable_state_and_visible_diagnostics() {
    let model = sample_model().with_diagnostic(WorkspaceShellDiagnostic::new(
        WorkspaceShellDiagnosticCode::MissingStatusAdapter,
        PANE_LOG_LIVE,
        "status adapter missing",
    ));
    let actions = sample_action_surfaces();

    let view = build_workspace_shell_view_model(&model, &actions);

    assert_eq!(
        view.workspaces[0].tabs[0].panes[0].status,
        WorkspaceTaskStatus::Working.label()
    );
    assert!(view.workspaces[0].tabs[0].panes[0].focused);
    assert!(
        view.actions
            .iter()
            .any(|action| action.action_id == ACTION_SPLIT)
    );
    assert!(
        view.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.subject == PANE_LOG_LIVE)
    );
}

fn sample_model() -> WorkspaceShellModel {
    WorkspaceShellModel::new(vec![WorkspaceShellWorkspace::new(
        WORKSPACE_LIVE,
        WORKSPACE_PERSISTED,
        "workspace",
        vec![WorkspaceShellTab::new(
            TAB_LIVE,
            TAB_PERSISTED,
            "main",
            vec![
                editor_pane(),
                WorkspaceShellPane::new(
                    PANE_LOG_LIVE,
                    PANE_LOG_PERSISTED,
                    "logs",
                    WorkspaceTaskStatus::Blocked,
                )
                .with_diagnostic(WorkspaceShellDiagnostic::new(
                    WorkspaceShellDiagnosticCode::UnsupportedStatusProvider,
                    PANE_LOG_LIVE,
                    "unsupported provider",
                )),
                WorkspaceShellPane::new(
                    "pane:done",
                    "pane:done:persisted",
                    "done",
                    WorkspaceTaskStatus::Done,
                ),
                WorkspaceShellPane::new(
                    "pane:idle",
                    "pane:idle:persisted",
                    "idle",
                    WorkspaceTaskStatus::Idle,
                ),
                WorkspaceShellPane::new(
                    "pane:unknown",
                    "pane:unknown:persisted",
                    "unknown",
                    WorkspaceTaskStatus::Unknown,
                ),
            ],
        )],
    )])
}

fn editor_pane() -> WorkspaceShellPane {
    WorkspaceShellPane::new(
        PANE_EDITOR_LIVE,
        PANE_EDITOR_PERSISTED,
        "editor",
        WorkspaceTaskStatus::Working,
    )
    .with_content_summary("src/lib.rs")
}

fn task_pane() -> WorkspaceShellPane {
    WorkspaceShellPane::new(
        PANE_TASK_LIVE,
        PANE_TASK_PERSISTED,
        "task",
        WorkspaceTaskStatus::Idle,
    )
}

fn sample_action_surfaces() -> WorkspaceShellActionSurfaces {
    project_workspace_shell_actions(
        vec![
            WorkspaceShellActionDescriptor::new(
                ACTION_SPLIT,
                "Split Background Pane",
                WorkspaceFocusPolicy::Preserve,
            ),
            WorkspaceShellActionDescriptor::new(
                ACTION_DISABLED,
                "Close Locked Pane",
                WorkspaceFocusPolicy::Transfer,
            )
            .disabled(DISABLED_REASON),
        ],
        crate::action_registry::BindingCatalogBuilder::application_defaults(1)
            .bind(
                crate::action_registry::APPLICATION_DEFAULT_LAYER_ID,
                ACTION_SPLIT,
                "Ctrl+\\",
            )
            .expect("split shortcut"),
        1,
        &crate::action_registry::RendererKeyCapabilities::subwayrat(),
    )
}

fn contextual_invocation(
    action: WorkspaceContextualAction,
    generation: u64,
) -> crate::action_registry::ActionInvocation {
    crate::action_registry::ActionInvocation::new(
        action.action_id(),
        generation,
        crate::action_registry::ActionActivationSurface::CommandPalette,
        crate::action_registry::ActionRendererAdapter::Meteorite,
    )
}

fn assert_diagnostic(diagnostics: &[WorkspaceShellDiagnostic], code: WorkspaceShellDiagnosticCode) {
    assert!(diagnostics.iter().any(|diagnostic| diagnostic.code == code));
}
