use dioxus::prelude::*;
use ratcore::terminal_ide_kit::WorkspaceId;
use ratcore::terminal_ide_kit::WorkspacePaneId;
use ratcore::terminal_ide_kit::WorkspaceShellActionProjection;
use ratcore::terminal_ide_kit::WorkspaceShellDiagnosticView;
use ratcore::terminal_ide_kit::WorkspaceShellIntent;
use ratcore::terminal_ide_kit::WorkspaceShellPaneView;
use ratcore::terminal_ide_kit::WorkspaceShellTabView;
use ratcore::terminal_ide_kit::WorkspaceShellViewModel;
use ratcore::terminal_ide_kit::WorkspaceShellWorkspaceView;
use ratcore::terminal_ide_kit::WorkspaceSplitAxis;
use ratcore::terminal_ide_kit::WorkspaceTabId;

const SIDEBAR_BASE_CLASS: &str = "met-workspace-shell";
const WORKSPACE_CLASS: &str = "met-workspace-shell-workspace";
const ACTIVE_WORKSPACE_CLASS: &str = "met-workspace-shell-workspace-active";
const TAB_CLASS: &str = "met-workspace-shell-tab";
const ACTIVE_TAB_CLASS: &str = "met-workspace-shell-tab-active";
const PANE_CLASS: &str = "met-workspace-shell-pane";
const FOCUSED_PANE_CLASS: &str = "met-workspace-shell-pane-focused";
const STATUS_CLASS_PREFIX: &str = "met-workspace-status";
const DIAGNOSTIC_CLASS: &str = "met-workspace-shell-diagnostic";
const DISABLED_ACTION_CLASS: &str = "met-workspace-shell-action-disabled";
const STATUS_WORKING: &str = "working";
const STATUS_BLOCKED: &str = "blocked";
const STATUS_DONE: &str = "done";
const STATUS_IDLE: &str = "idle";
const STATUS_UNKNOWN: &str = "unknown";
const EMPTY_MARKER: &str = "-";

#[derive(Props, Clone, PartialEq)]
pub struct WorkspaceShellSidebarProps {
    pub view: WorkspaceShellViewModel,
    #[props(default)]
    pub on_intent: Option<EventHandler<WorkspaceShellIntent>>,
    #[props(default)]
    pub class: String,
}

#[component]
pub fn WorkspaceShellSidebar(props: WorkspaceShellSidebarProps) -> Element {
    let class = join_classes(&[SIDEBAR_BASE_CLASS, &props.class]);
    let workspaces = props.view.workspaces.clone();
    let diagnostics = props.view.diagnostics.clone();
    let actions = props.view.actions.clone();
    let on_intent = props.on_intent.clone();

    rsx! {
        aside { class: "{class}",
            for workspace in workspaces {
                WorkspaceShellWorkspaceSummary {
                    workspace: workspace,
                    on_intent: on_intent.clone(),
                }
            }
            WorkspaceShellActionList {
                actions: actions,
                on_intent: on_intent.clone(),
            }
            for diagnostic in diagnostics {
                WorkspaceShellDiagnosticCallout { diagnostic: diagnostic }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct WorkspaceShellWorkspaceSummaryProps {
    pub workspace: WorkspaceShellWorkspaceView,
    #[props(default)]
    pub on_intent: Option<EventHandler<WorkspaceShellIntent>>,
}

#[component]
pub fn WorkspaceShellWorkspaceSummary(props: WorkspaceShellWorkspaceSummaryProps) -> Element {
    let class = workspace_classes(props.workspace.active);
    let tabs = props.workspace.tabs.clone();

    rsx! {
        section { class: "{class}",
            header {
                strong { "{props.workspace.title}" }
                WorkspaceTaskStatusBadge { status: props.workspace.status_rollup.overall.label().to_string() }
                span { class: "met-workspace-shell-counts",
                    "working={props.workspace.status_rollup.working} blocked={props.workspace.status_rollup.blocked} done={props.workspace.status_rollup.done} idle={props.workspace.status_rollup.idle} unknown={props.workspace.status_rollup.unknown}"
                }
            }
            for tab in tabs {
                WorkspaceShellTabRow {
                    workspace_id: props.workspace.live_id.clone(),
                    tab: tab,
                    on_intent: props.on_intent.clone(),
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct WorkspaceShellTabRowProps {
    pub workspace_id: WorkspaceId,
    pub tab: WorkspaceShellTabView,
    #[props(default)]
    pub on_intent: Option<EventHandler<WorkspaceShellIntent>>,
}

#[component]
pub fn WorkspaceShellTabRow(props: WorkspaceShellTabRowProps) -> Element {
    let class = tab_classes(props.tab.active);
    let panes = props.tab.panes.clone();
    let select_intent = WorkspaceShellIntent::SelectTab {
        workspace: props.workspace_id.clone(),
        tab: props.tab.live_id.clone(),
    };
    let select_handler = props.on_intent.clone();

    rsx! {
        div { class: "{class}",
            button {
                class: "met-workspace-shell-tab-button",
                onclick: move |_| emit_intent(&select_handler, select_intent.clone()),
                "{props.tab.title}"
            }
            WorkspaceTaskStatusBadge { status: props.tab.status_rollup.overall.label().to_string() }
            for pane in panes {
                WorkspaceShellPaneCard {
                    workspace_id: props.workspace_id.clone(),
                    tab_id: props.tab.live_id.clone(),
                    pane: pane,
                    on_intent: props.on_intent.clone(),
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct WorkspaceShellPaneCardProps {
    pub workspace_id: WorkspaceId,
    pub tab_id: WorkspaceTabId,
    pub pane: WorkspaceShellPaneView,
    #[props(default)]
    pub on_intent: Option<EventHandler<WorkspaceShellIntent>>,
}

#[component]
pub fn WorkspaceShellPaneCard(props: WorkspaceShellPaneCardProps) -> Element {
    let class = pane_classes(props.pane.focused);
    let focus_intent = workspace_pane_focus_intent(&props.workspace_id, &props.tab_id, &props.pane.live_id);
    let context_intent = WorkspaceShellIntent::OpenContextMenu {
        pane: props.pane.live_id.clone(),
    };
    let split_intent = workspace_split_intent(&props.pane.live_id, WorkspaceSplitAxis::Horizontal);
    let focus_handler = props.on_intent.clone();
    let context_handler = props.on_intent.clone();
    let split_handler = props.on_intent.clone();
    let diagnostics = props.pane.diagnostics.clone();

    rsx! {
        article { class: "{class}",
            button {
                class: "met-workspace-shell-pane-focus",
                onclick: move |_| emit_intent(&focus_handler, focus_intent.clone()),
                "{props.pane.title}"
            }
            WorkspaceTaskStatusBadge { status: props.pane.status.clone() }
            span { class: "met-workspace-shell-pane-content", "{props.pane.content_summary}" }
            button {
                class: "met-workspace-shell-pane-context",
                onclick: move |_| emit_intent(&context_handler, context_intent.clone()),
                "Context"
            }
            button {
                class: "met-workspace-shell-pane-split",
                onclick: move |_| emit_intent(&split_handler, split_intent.clone()),
                "Split"
            }
            for diagnostic in diagnostics {
                WorkspaceShellDiagnosticCallout { diagnostic: diagnostic }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct WorkspaceTaskStatusBadgeProps {
    pub status: String,
}

#[component]
pub fn WorkspaceTaskStatusBadge(props: WorkspaceTaskStatusBadgeProps) -> Element {
    let class = workspace_status_class(&props.status);

    rsx! {
        span { class: "{class}", "{props.status}" }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct WorkspaceShellDiagnosticCalloutProps {
    pub diagnostic: WorkspaceShellDiagnosticView,
}

#[component]
pub fn WorkspaceShellDiagnosticCallout(props: WorkspaceShellDiagnosticCalloutProps) -> Element {
    rsx! {
        div { class: DIAGNOSTIC_CLASS,
            strong { "{props.diagnostic.code}" }
            span { "{props.diagnostic.subject}: {props.diagnostic.message}" }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct WorkspaceShellActionListProps {
    pub actions: Vec<WorkspaceShellActionProjection>,
    #[props(default)]
    pub on_intent: Option<EventHandler<WorkspaceShellIntent>>,
}

#[component]
pub fn WorkspaceShellActionList(props: WorkspaceShellActionListProps) -> Element {
    let actions = props.actions.clone();

    rsx! {
        nav { class: "met-workspace-shell-actions",
            for action in actions {
                WorkspaceShellActionButton {
                    action: action,
                    on_intent: props.on_intent.clone(),
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct WorkspaceShellActionButtonProps {
    pub action: WorkspaceShellActionProjection,
    #[props(default)]
    pub on_intent: Option<EventHandler<WorkspaceShellIntent>>,
}

#[component]
pub fn WorkspaceShellActionButton(props: WorkspaceShellActionButtonProps) -> Element {
    let class = action_classes(props.action.enabled);
    let intent = WorkspaceShellIntent::InvokeAction {
        action_id: props.action.action_id.clone(),
    };
    let action_handler = props.on_intent.clone();
    let disabled_reason = props.action.disabled_reason.clone().unwrap_or_else(|| EMPTY_MARKER.to_string());
    let shortcut_label = action_shortcut_label(&props.action);

    rsx! {
        button {
            class: "{class}",
            disabled: !props.action.enabled,
            onclick: move |_| emit_intent(&action_handler, intent.clone()),
            span { "{props.action.label}" }
            span { class: "met-workspace-shell-action-shortcut", "{shortcut_label}" }
            span { class: "met-workspace-shell-action-focus", "{props.action.focus_policy:?}" }
            if !props.action.enabled {
                span { class: "met-workspace-shell-action-reason", "{disabled_reason}" }
            }
        }
    }
}

fn action_shortcut_label(action: &WorkspaceShellActionProjection) -> String {
    let labels = action
        .bindings
        .iter()
        .filter(|binding| {
            binding.state == ratcore::action_registry::BindingInspectionState::Winner
        })
        .map(|binding| binding.sequence_label.clone())
        .collect::<Vec<_>>();
    if labels.is_empty() {
        EMPTY_MARKER.to_string()
    } else {
        labels.join(", ")
    }
}

#[must_use]
pub fn workspace_status_class(status: &str) -> String {
    let suffix = match status {
        STATUS_WORKING => STATUS_WORKING,
        STATUS_BLOCKED => STATUS_BLOCKED,
        STATUS_DONE => STATUS_DONE,
        STATUS_IDLE => STATUS_IDLE,
        STATUS_UNKNOWN => STATUS_UNKNOWN,
        _ => STATUS_UNKNOWN,
    };
    format!("{STATUS_CLASS_PREFIX} {STATUS_CLASS_PREFIX}-{suffix}")
}

#[must_use]
pub fn workspace_diagnostic_labels(view: &WorkspaceShellViewModel) -> Vec<String> {
    view.diagnostics
        .iter()
        .chain(
            view.workspaces
                .iter()
                .flat_map(|workspace| &workspace.tabs)
                .flat_map(|tab| &tab.panes)
                .flat_map(|pane| &pane.diagnostics),
        )
        .map(|diagnostic| format!("{}:{}", diagnostic.code, diagnostic.subject))
        .collect()
}

#[must_use]
pub fn workspace_action_labels(view: &WorkspaceShellViewModel) -> Vec<String> {
    view.actions
        .iter()
        .map(|action| {
            let state = if action.enabled { "enabled" } else { "disabled" };
            format!("{}:{state}", action.label)
        })
        .collect()
}

#[must_use]
pub fn workspace_pane_focus_intent(
    workspace_id: &WorkspaceId,
    tab_id: &WorkspaceTabId,
    pane_id: &WorkspacePaneId,
) -> WorkspaceShellIntent {
    WorkspaceShellIntent::FocusPane {
        workspace: workspace_id.clone(),
        tab: tab_id.clone(),
        pane: pane_id.clone(),
    }
}

#[must_use]
pub fn workspace_split_intent(pane_id: &WorkspacePaneId, axis: WorkspaceSplitAxis) -> WorkspaceShellIntent {
    WorkspaceShellIntent::SplitPane {
        pane: pane_id.clone(),
        axis,
    }
}

fn emit_intent(handler: &Option<EventHandler<WorkspaceShellIntent>>, intent: WorkspaceShellIntent) {
    if let Some(handler) = handler {
        handler.call(intent);
    }
}

fn workspace_classes(active: bool) -> String {
    join_classes(&[WORKSPACE_CLASS, if active { ACTIVE_WORKSPACE_CLASS } else { "" }])
}

fn tab_classes(active: bool) -> String {
    join_classes(&[TAB_CLASS, if active { ACTIVE_TAB_CLASS } else { "" }])
}

fn pane_classes(focused: bool) -> String {
    join_classes(&[PANE_CLASS, if focused { FOCUSED_PANE_CLASS } else { "" }])
}

fn action_classes(enabled: bool) -> String {
    join_classes(&[
        "met-workspace-shell-action",
        if enabled { "" } else { DISABLED_ACTION_CLASS },
    ])
}

fn join_classes(classes: &[&str]) -> String {
    classes.iter().copied().filter(|class| !class.is_empty()).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use ratcore::terminal_ide_kit::WorkspaceFocusPolicy;
    use ratcore::terminal_ide_kit::WorkspaceShellActionDescriptor;
    use ratcore::terminal_ide_kit::WorkspaceShellDiagnostic;
    use ratcore::terminal_ide_kit::WorkspaceShellDiagnosticCode;
    use ratcore::terminal_ide_kit::WorkspaceShellPane;
    use ratcore::terminal_ide_kit::WorkspaceShellTab;
    use ratcore::terminal_ide_kit::WorkspaceShellWorkspace;
    use ratcore::terminal_ide_kit::WorkspaceTaskStatus;
    use ratcore::terminal_ide_kit::build_workspace_shell_view_model;
    use ratcore::terminal_ide_kit::project_workspace_shell_actions;

    use super::*;

    const WORKSPACE_ID: &str = "workspace";
    const TAB_ID: &str = "tab";
    const PANE_ID: &str = "pane";
    const ACTION_ID: &str = "workspace.action";
    const DISABLED_ACTION_ID: &str = "workspace.disabled";
    const DISABLED_REASON: &str = "missing adapter";

    #[test]
    fn status_classes_map_known_and_unknown_statuses() {
        assert_eq!(workspace_status_class(STATUS_WORKING), "met-workspace-status met-workspace-status-working");
        assert_eq!(workspace_status_class("unsupported"), "met-workspace-status met-workspace-status-unknown");
    }

    #[test]
    fn diagnostics_and_disabled_actions_remain_visible() {
        let view = sample_view_model();

        let diagnostics = workspace_diagnostic_labels(&view);
        let actions = workspace_action_labels(&view);

        assert!(diagnostics.iter().any(|label| label.contains(PANE_ID)));
        assert!(actions.iter().any(|label| label == "Disabled:disabled"));
    }

    #[test]
    fn focus_and_split_helpers_emit_typed_intents() {
        let focus = workspace_pane_focus_intent(
            &WorkspaceId::new(WORKSPACE_ID),
            &WorkspaceTabId::new(TAB_ID),
            &WorkspacePaneId::new(PANE_ID),
        );
        let split = workspace_split_intent(&WorkspacePaneId::new(PANE_ID), WorkspaceSplitAxis::Vertical);

        assert_eq!(focus, WorkspaceShellIntent::FocusPane {
            workspace: WorkspaceId::new(WORKSPACE_ID),
            tab: WorkspaceTabId::new(TAB_ID),
            pane: WorkspacePaneId::new(PANE_ID),
        });
        assert_eq!(split, WorkspaceShellIntent::SplitPane {
            pane: WorkspacePaneId::new(PANE_ID),
            axis: WorkspaceSplitAxis::Vertical,
        });
    }

    fn sample_view_model() -> WorkspaceShellViewModel {
        let model = ratcore::terminal_ide_kit::WorkspaceShellModel::new(vec![WorkspaceShellWorkspace::new(
            WORKSPACE_ID,
            "workspace:persisted",
            "Workspace",
            vec![WorkspaceShellTab::new(TAB_ID, "tab:persisted", "Tab", vec![
                WorkspaceShellPane::new(PANE_ID, "pane:persisted", "Pane", WorkspaceTaskStatus::Unknown)
                    .with_diagnostic(WorkspaceShellDiagnostic::new(
                        WorkspaceShellDiagnosticCode::MissingStatusAdapter,
                        PANE_ID,
                        DISABLED_REASON,
                    )),
            ])],
        )]);
        let actions = project_workspace_shell_actions(
            vec![
                WorkspaceShellActionDescriptor::new(
                    ACTION_ID,
                    "Enabled",
                    WorkspaceFocusPolicy::Transfer,
                ),
                WorkspaceShellActionDescriptor::new(
                    DISABLED_ACTION_ID,
                    "Disabled",
                    WorkspaceFocusPolicy::Preserve,
                )
                .disabled(DISABLED_REASON),
            ],
            ratcore::action_registry::BindingCatalogBuilder::application_defaults(1),
            1,
            &ratcore::action_registry::RendererKeyCapabilities::meteorite(),
        );
        build_workspace_shell_view_model(&model, &actions)
    }
}
