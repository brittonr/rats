use super::*;

#[test]
fn duplicate_persisted_and_stale_live_ids_are_rejected() {
    let duplicate_pane = WorkspaceShellPane::new(
        PANE_LOG_LIVE,
        PANE_EDITOR_PERSISTED,
        "duplicate",
        WorkspaceTaskStatus::Idle,
    );
    let model = WorkspaceShellModel::new(vec![WorkspaceShellWorkspace::new(
        WORKSPACE_LIVE,
        WORKSPACE_PERSISTED,
        "workspace",
        vec![WorkspaceShellTab::new(
            TAB_LIVE,
            TAB_PERSISTED,
            "main",
            vec![editor_pane(), duplicate_pane],
        )],
    )])
    .with_focus(WorkspaceShellFocus::new(
        WORKSPACE_LIVE,
        TAB_LIVE,
        PANE_TASK_LIVE,
    ))
    .with_retired_live_id(WorkspacePaneId::new(PANE_TASK_LIVE));

    let diagnostics = validate_workspace_shell(&model);

    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic.code == WorkspaceShellDiagnosticCode::DuplicatePersistedId
    }));
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == WorkspaceShellDiagnosticCode::StaleLiveId)
    );
}

#[test]
fn restore_rejects_duplicate_persisted_ids_without_mutating_state() {
    let model = sample_model();
    let invalid_restore = WorkspaceShellModel::new(vec![WorkspaceShellWorkspace::new(
        WORKSPACE_LIVE,
        WORKSPACE_PERSISTED,
        "workspace",
        vec![WorkspaceShellTab::new(
            TAB_LIVE,
            TAB_PERSISTED,
            "main",
            vec![editor_pane(), editor_pane()],
        )],
    )]);
    let command = WorkspaceShellCommand::RestoreLayout {
        model: invalid_restore,
    };

    let output = reduce_workspace_shell_command(&model, &command);

    assert_eq!(output.model, model);
    assert!(output.effects.is_empty());
    assert_diagnostic(
        &output.diagnostics,
        WorkspaceShellDiagnosticCode::UnsupportedRestoreShape,
    );
}

#[test]
fn empty_ids_from_application_records_are_diagnosed_not_asserted() {
    // Role-only IDs accept empty text so the owning validator can diagnose it.
    let blank_tab_focus = sample_model().with_focus(WorkspaceShellFocus::new(
        WORKSPACE_LIVE,
        "",
        PANE_EDITOR_LIVE,
    ));
    let diagnostics = validate_workspace_shell(&blank_tab_focus);
    assert_diagnostic(&diagnostics, WorkspaceShellDiagnosticCode::UnknownLiveId);

    let restore = WorkspaceShellCommand::RestoreLayout {
        model: blank_tab_focus,
    };
    let output = reduce_workspace_shell_command(&sample_model(), &restore);
    assert_diagnostic(
        &output.diagnostics,
        WorkspaceShellDiagnosticCode::UnsupportedRestoreShape,
    );

    let focus_blank_pane = WorkspaceShellCommand::FocusPane {
        workspace: WorkspaceId::new(WORKSPACE_LIVE),
        tab: WorkspaceTabId::new(TAB_LIVE),
        pane: WorkspacePaneId::new(""),
    };
    let output = reduce_workspace_shell_command(&sample_model(), &focus_blank_pane);
    assert_diagnostic(
        &output.diagnostics,
        WorkspaceShellDiagnosticCode::UnknownLiveId,
    );

    let focus_blank_tab = WorkspaceShellCommand::FocusPane {
        workspace: WorkspaceId::new(""),
        tab: WorkspaceTabId::new(""),
        pane: WorkspacePaneId::new(PANE_EDITOR_LIVE),
    };
    let output = reduce_workspace_shell_command(&sample_model(), &focus_blank_tab);
    assert_diagnostic(
        &output.diagnostics,
        WorkspaceShellDiagnosticCode::UnknownLiveId,
    );

    let blank_action = project_workspace_shell_actions(
        vec![WorkspaceShellActionDescriptor::new(
            "",
            "",
            WorkspaceFocusPolicy::Preserve,
        )],
        crate::action_registry::BindingCatalogBuilder::application_defaults(1),
        1,
        &crate::action_registry::RendererKeyCapabilities::subwayrat(),
    );
    assert!(blank_action.palette.is_empty());
}
