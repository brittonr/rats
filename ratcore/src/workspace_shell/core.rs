//! Pure workspace shell model, reducer, action projection, and view models.
//!
//! The shell owns renderer-neutral state only. Applications own process handles,
//! terminals, browser APIs, sockets, filesystems, and live status adapters.

const ACTION_CATEGORY_WORKSPACE: &str = "workspace";
const ACTION_SOURCE_WORKSPACE_SHELL: &str = "workspace-shell";
const DIAGNOSTIC_SUBJECT_WORKSPACE: &str = "workspace";
const DIAGNOSTIC_SUBJECT_TAB: &str = "tab";
const DIAGNOSTIC_SUBJECT_PANE: &str = "pane";
const DIAGNOSTIC_SUBJECT_LAYOUT: &str = "layout";
const STATUS_WORKING_LABEL: &str = "working";
const STATUS_BLOCKED_LABEL: &str = "blocked";
const STATUS_DONE_LABEL: &str = "done";
const STATUS_IDLE_LABEL: &str = "idle";
const STATUS_UNKNOWN_LABEL: &str = "unknown";

/// Compact session-visible workspace, tab, or pane identifier.
pub type WorkspaceLiveId = String;

/// Durable persisted workspace, tab, pane, or layout identifier.
pub type WorkspacePersistedId = String;

/// Portable task status vocabulary for workspace panes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WorkspaceTaskStatus {
    /// Work is actively running.
    Working,
    /// Work cannot proceed without intervention.
    Blocked,
    /// Work completed successfully.
    Done,
    /// No active work is attached.
    Idle,
    /// Status is unavailable or unsupported.
    Unknown,
}

impl WorkspaceTaskStatus {
    /// Returns a stable lowercase display label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Working => STATUS_WORKING_LABEL,
            Self::Blocked => STATUS_BLOCKED_LABEL,
            Self::Done => STATUS_DONE_LABEL,
            Self::Idle => STATUS_IDLE_LABEL,
            Self::Unknown => STATUS_UNKNOWN_LABEL,
        }
    }
}

/// Aggregated task status counts and overall state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceStatusRollup {
    /// Number of working panes.
    pub working: usize,
    /// Number of blocked panes.
    pub blocked: usize,
    /// Number of done panes.
    pub done: usize,
    /// Number of idle panes.
    pub idle: usize,
    /// Number of unknown panes.
    pub unknown: usize,
    /// Deterministic aggregate status.
    pub overall: WorkspaceTaskStatus,
}

impl WorkspaceStatusRollup {
    /// Creates an empty unknown rollup.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            working: 0,
            blocked: 0,
            done: 0,
            idle: 0,
            unknown: 0,
            overall: WorkspaceTaskStatus::Unknown,
        }
    }

    fn increment(&mut self, status: WorkspaceTaskStatus) {
        match status {
            WorkspaceTaskStatus::Working => self.working = self.working.saturating_add(1),
            WorkspaceTaskStatus::Blocked => self.blocked = self.blocked.saturating_add(1),
            WorkspaceTaskStatus::Done => self.done = self.done.saturating_add(1),
            WorkspaceTaskStatus::Idle => self.idle = self.idle.saturating_add(1),
            WorkspaceTaskStatus::Unknown => self.unknown = self.unknown.saturating_add(1),
        }
    }

    fn finalize(mut self) -> Self {
        self.overall = rollup_overall_status(&self);
        self
    }
}

impl Default for WorkspaceStatusRollup {
    fn default() -> Self {
        Self::empty()
    }
}

/// Stable workspace shell diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WorkspaceShellDiagnosticCode {
    /// A live ID was duplicated inside the active session model.
    DuplicateLiveId,
    /// A durable persisted ID was duplicated inside the model or restore payload.
    DuplicatePersistedId,
    /// A command referenced an unknown live workspace, tab, or pane.
    UnknownLiveId,
    /// A command referenced a known retired live ID.
    StaleLiveId,
    /// A restore payload is not structurally usable.
    UnsupportedRestoreShape,
    /// A command was visible but disabled.
    DisabledAction,
    /// A status adapter is absent.
    MissingStatusAdapter,
    /// A status provider is unsupported.
    UnsupportedStatusProvider,
}

/// Deterministic workspace shell diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShellDiagnostic {
    /// Stable diagnostic code.
    pub code: WorkspaceShellDiagnosticCode,
    /// Affected field, action, or ID.
    pub subject: String,
    /// Human-readable diagnostic.
    pub message: String,
}

impl WorkspaceShellDiagnostic {
    /// Creates a deterministic diagnostic.
    #[must_use]
    pub fn new(
        code: WorkspaceShellDiagnosticCode,
        subject: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            subject: subject.into(),
            message: message.into(),
        }
    }
}

/// Shell focus target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShellFocus {
    /// Focused workspace live ID.
    pub workspace: WorkspaceLiveId,
    /// Focused tab live ID.
    pub tab: WorkspaceLiveId,
    /// Focused pane live ID.
    pub pane: WorkspaceLiveId,
}

impl WorkspaceShellFocus {
    /// Creates a focus target.
    #[must_use]
    pub fn new(
        workspace: impl Into<WorkspaceLiveId>,
        tab: impl Into<WorkspaceLiveId>,
        pane: impl Into<WorkspaceLiveId>,
    ) -> Self {
        Self {
            workspace: workspace.into(),
            tab: tab.into(),
            pane: pane.into(),
        }
    }
}

/// Workspace pane state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShellPane {
    /// Compact session-visible pane ID.
    pub live_id: WorkspaceLiveId,
    /// Durable persisted pane ID.
    pub persisted_id: WorkspacePersistedId,
    /// User-facing pane title.
    pub title: String,
    /// Current portable task status.
    pub status: WorkspaceTaskStatus,
    /// Logical content summary used by replay and status projections.
    pub content_summary: String,
    /// Pane-local deterministic diagnostics.
    pub diagnostics: Vec<WorkspaceShellDiagnostic>,
}

impl WorkspaceShellPane {
    /// Creates a pane with empty content and no diagnostics.
    #[must_use]
    pub fn new(
        live_id: impl Into<WorkspaceLiveId>,
        persisted_id: impl Into<WorkspacePersistedId>,
        title: impl Into<String>,
        status: WorkspaceTaskStatus,
    ) -> Self {
        Self {
            live_id: live_id.into(),
            persisted_id: persisted_id.into(),
            title: title.into(),
            status,
            content_summary: String::new(),
            diagnostics: Vec::new(),
        }
    }

    /// Sets a deterministic content summary.
    #[must_use]
    pub fn with_content_summary(mut self, content_summary: impl Into<String>) -> Self {
        self.content_summary = content_summary.into();
        self
    }

    /// Adds a visible pane diagnostic.
    #[must_use]
    pub fn with_diagnostic(mut self, diagnostic: WorkspaceShellDiagnostic) -> Self {
        self.diagnostics.push(diagnostic);
        self
    }
}

/// Workspace tab state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShellTab {
    /// Compact session-visible tab ID.
    pub live_id: WorkspaceLiveId,
    /// Durable persisted tab ID.
    pub persisted_id: WorkspacePersistedId,
    /// User-facing tab title.
    pub title: String,
    /// Panes inside the tab.
    pub panes: Vec<WorkspaceShellPane>,
    /// Active pane live ID when a pane is selected.
    pub active_pane: Option<WorkspaceLiveId>,
}

impl WorkspaceShellTab {
    /// Creates a tab and selects its first pane when present.
    #[must_use]
    pub fn new(
        live_id: impl Into<WorkspaceLiveId>,
        persisted_id: impl Into<WorkspacePersistedId>,
        title: impl Into<String>,
        panes: Vec<WorkspaceShellPane>,
    ) -> Self {
        let active_pane = panes.first().map(|pane| pane.live_id.clone());
        Self {
            live_id: live_id.into(),
            persisted_id: persisted_id.into(),
            title: title.into(),
            panes,
            active_pane,
        }
    }
}

/// Workspace state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShellWorkspace {
    /// Compact session-visible workspace ID.
    pub live_id: WorkspaceLiveId,
    /// Durable persisted workspace ID.
    pub persisted_id: WorkspacePersistedId,
    /// User-facing workspace title.
    pub title: String,
    /// Tabs inside the workspace.
    pub tabs: Vec<WorkspaceShellTab>,
    /// Active tab live ID when a tab is selected.
    pub active_tab: Option<WorkspaceLiveId>,
}

impl WorkspaceShellWorkspace {
    /// Creates a workspace and selects its first tab when present.
    #[must_use]
    pub fn new(
        live_id: impl Into<WorkspaceLiveId>,
        persisted_id: impl Into<WorkspacePersistedId>,
        title: impl Into<String>,
        tabs: Vec<WorkspaceShellTab>,
    ) -> Self {
        let active_tab = tabs.first().map(|tab| tab.live_id.clone());
        Self {
            live_id: live_id.into(),
            persisted_id: persisted_id.into(),
            title: title.into(),
            tabs,
            active_tab,
        }
    }
}

/// Workspace shell state accepted by pure reducers and renderer projections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShellModel {
    /// Workspaces in deterministic display order.
    pub workspaces: Vec<WorkspaceShellWorkspace>,
    /// Focused pane target when a focusable pane exists.
    pub focus: Option<WorkspaceShellFocus>,
    /// Retired live IDs that must be rejected as stale.
    pub retired_live_ids: std::collections::BTreeSet<WorkspaceLiveId>,
    /// Model-level deterministic diagnostics.
    pub diagnostics: Vec<WorkspaceShellDiagnostic>,
}

impl WorkspaceShellModel {
    /// Creates a shell model and chooses the first focusable pane.
    #[must_use]
    pub fn new(workspaces: Vec<WorkspaceShellWorkspace>) -> Self {
        let focus = first_focus(&workspaces);
        Self {
            workspaces,
            focus,
            retired_live_ids: std::collections::BTreeSet::new(),
            diagnostics: Vec::new(),
        }
    }

    /// Overrides the focused pane target.
    #[must_use]
    pub fn with_focus(mut self, focus: WorkspaceShellFocus) -> Self {
        self.focus = Some(focus);
        self
    }

    /// Records a retired live ID for deterministic stale-ID rejection.
    #[must_use]
    pub fn with_retired_live_id(mut self, live_id: impl Into<WorkspaceLiveId>) -> Self {
        self.retired_live_ids.insert(live_id.into());
        self
    }

    /// Adds a model-level visible diagnostic.
    #[must_use]
    pub fn with_diagnostic(mut self, diagnostic: WorkspaceShellDiagnostic) -> Self {
        self.diagnostics.push(diagnostic);
        self
    }
}

/// Focus behavior for commands that create panes or tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceFocusPolicy {
    /// Preserve the previously focused pane.
    Preserve,
    /// Transfer focus to the newly created or targeted pane.
    Transfer,
}

/// Split axis requested by a workspace shell command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceSplitAxis {
    /// Horizontal split creates side-by-side regions.
    Horizontal,
    /// Vertical split creates stacked regions.
    Vertical,
}

/// Pure workspace shell command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceShellCommand {
    /// Create a tab in an existing workspace.
    CreateTab {
        /// Target workspace live ID.
        workspace: WorkspaceLiveId,
        /// Tab to insert.
        tab: WorkspaceShellTab,
        /// Focus behavior after insertion.
        focus_policy: WorkspaceFocusPolicy,
    },
    /// Split a pane by inserting a sibling pane.
    SplitPane {
        /// Target workspace live ID.
        workspace: WorkspaceLiveId,
        /// Target tab live ID.
        tab: WorkspaceLiveId,
        /// Pane live ID being split.
        target_pane: WorkspaceLiveId,
        /// Pane to insert.
        pane: WorkspaceShellPane,
        /// Requested split axis.
        axis: WorkspaceSplitAxis,
        /// Focus behavior after insertion.
        focus_policy: WorkspaceFocusPolicy,
    },
    /// Move focus to a pane.
    FocusPane {
        /// Target workspace live ID.
        workspace: WorkspaceLiveId,
        /// Target tab live ID.
        tab: WorkspaceLiveId,
        /// Target pane live ID.
        pane: WorkspaceLiveId,
    },
    /// Close a pane and retire its live ID.
    ClosePane {
        /// Target workspace live ID.
        workspace: WorkspaceLiveId,
        /// Target tab live ID.
        tab: WorkspaceLiveId,
        /// Target pane live ID.
        pane: WorkspaceLiveId,
    },
    /// Restore a validated shell model.
    RestoreLayout {
        /// Candidate restored shell model.
        model: WorkspaceShellModel,
    },
    /// Update a pane task status.
    UpdateTaskStatus {
        /// Target pane live ID.
        pane: WorkspaceLiveId,
        /// New task status.
        status: WorkspaceTaskStatus,
    },
    /// Represent a disabled command activation attempt.
    DisabledAction {
        /// Stable action ID.
        action_id: String,
        /// Disabled reason.
        reason: String,
    },
}

/// Declarative effect request returned by the pure reducer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceShellEffectRequest {
    /// Application may create resources associated with a tab.
    CreateTab {
        /// Inserted tab live ID.
        tab: WorkspaceLiveId,
    },
    /// Application may arrange renderer-owned split visuals.
    SplitPane {
        /// Inserted pane live ID.
        pane: WorkspaceLiveId,
        /// Requested split axis.
        axis: WorkspaceSplitAxis,
    },
    /// Application may update external focus affordances.
    FocusPane {
        /// Focused pane live ID.
        pane: WorkspaceLiveId,
    },
    /// Application may dispose resources associated with a pane.
    ClosePane {
        /// Closed pane live ID.
        pane: WorkspaceLiveId,
    },
    /// Application may publish status changes.
    UpdateTaskStatus {
        /// Updated pane live ID.
        pane: WorkspaceLiveId,
        /// New task status.
        status: WorkspaceTaskStatus,
    },
    /// Application may rebuild renderer state after layout restore.
    RestoreLayout,
}

/// Result of reducing one workspace command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShellCommandOutput {
    /// Accepted shell model after the command, or the previous model on failure.
    pub model: WorkspaceShellModel,
    /// Declarative effects for the imperative shell to execute.
    pub effects: Vec<WorkspaceShellEffectRequest>,
    /// Deterministic command diagnostics.
    pub diagnostics: Vec<WorkspaceShellDiagnostic>,
}

/// Workspace action metadata before registry projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShellActionDescriptor {
    /// Stable action ID.
    pub id: String,
    /// User-facing action label.
    pub label: String,
    /// Optional action description.
    pub description: Option<String>,
    /// Optional shortcut.
    pub shortcut: Option<crate::action_registry::ActionShortcut>,
    /// Focus behavior associated with the action.
    pub focus_policy: WorkspaceFocusPolicy,
    /// Whether the command can currently run.
    pub enabled: bool,
    /// Disabled reason when the command cannot run.
    pub disabled_reason: Option<String>,
}

impl WorkspaceShellActionDescriptor {
    /// Creates enabled workspace action metadata.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        focus_policy: WorkspaceFocusPolicy,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            shortcut: None,
            focus_policy,
            enabled: true,
            disabled_reason: None,
        }
    }

    /// Adds a description.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds a shortcut.
    #[must_use]
    pub fn with_shortcut(mut self, shortcut: crate::action_registry::ActionShortcut) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    /// Marks the action disabled with a deterministic reason.
    #[must_use]
    pub fn disabled(mut self, reason: impl Into<String>) -> Self {
        self.enabled = false;
        self.disabled_reason = Some(reason.into());
        self
    }
}

/// Workspace action projection with focus-policy metadata.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShellActionProjection {
    /// Stable action ID.
    pub action_id: String,
    /// User-facing action label.
    pub label: String,
    /// Workspace action category.
    pub category: String,
    /// Optional user-facing shortcut label.
    pub shortcut_label: Option<String>,
    /// Whether the action can be activated.
    pub enabled: bool,
    /// Disabled reason when the action cannot be activated.
    pub disabled_reason: Option<String>,
    /// Focus behavior associated with the action.
    pub focus_policy: WorkspaceFocusPolicy,
    /// Disabled diagnostic shown by renderers when present.
    pub diagnostic: Option<WorkspaceShellDiagnostic>,
}

/// Workspace command surfaces projected through the shared action registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShellActionSurfaces {
    /// Registry descriptors used to build shared projections.
    pub descriptors: Vec<crate::action_registry::ActionDescriptor>,
    /// Workspace-specific projections including focus policy metadata.
    pub workspace: Vec<WorkspaceShellActionProjection>,
    /// Keymap projection.
    pub keymap: Vec<crate::action_registry::KeymapBindingProjection>,
    /// Menu projection.
    pub menu: Vec<crate::action_registry::MenuItemProjection>,
    /// Command palette projection.
    pub palette: Vec<crate::action_registry::CommandPaletteItemProjection>,
    /// Shortcut help labels by action ID.
    pub help: std::collections::BTreeMap<String, String>,
}

/// Renderable diagnostic view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShellDiagnosticView {
    /// Stable diagnostic code label.
    pub code: String,
    /// Affected subject.
    pub subject: String,
    /// Human-readable message.
    pub message: String,
}

/// Renderable pane view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShellPaneView {
    /// Pane live ID used for typed intents.
    pub live_id: WorkspaceLiveId,
    /// User-facing title.
    pub title: String,
    /// Status label.
    pub status: String,
    /// Whether this pane owns focus.
    pub focused: bool,
    /// Logical content summary.
    pub content_summary: String,
    /// Pane-local visible diagnostics.
    pub diagnostics: Vec<WorkspaceShellDiagnosticView>,
}

/// Renderable tab view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShellTabView {
    /// Tab live ID used for typed intents.
    pub live_id: WorkspaceLiveId,
    /// User-facing title.
    pub title: String,
    /// Whether this tab is active.
    pub active: bool,
    /// Aggregate status rollup.
    pub status_rollup: WorkspaceStatusRollup,
    /// Pane rows.
    pub panes: Vec<WorkspaceShellPaneView>,
}

/// Renderable workspace view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShellWorkspaceView {
    /// Workspace live ID used for typed intents.
    pub live_id: WorkspaceLiveId,
    /// User-facing title.
    pub title: String,
    /// Whether this workspace owns active focus.
    pub active: bool,
    /// Aggregate status rollup.
    pub status_rollup: WorkspaceStatusRollup,
    /// Tab rows.
    pub tabs: Vec<WorkspaceShellTabView>,
}

/// Meteorite-facing workspace shell view model with renderable data only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceShellViewModel {
    /// Workspace rows.
    pub workspaces: Vec<WorkspaceShellWorkspaceView>,
    /// Shared action projections for command surfaces.
    pub actions: Vec<WorkspaceShellActionProjection>,
    /// Visible diagnostics.
    pub diagnostics: Vec<WorkspaceShellDiagnosticView>,
}

/// Typed UI intent emitted by workspace shell components.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkspaceShellIntent {
    /// Focus a pane row.
    FocusPane {
        /// Workspace live ID.
        workspace: WorkspaceLiveId,
        /// Tab live ID.
        tab: WorkspaceLiveId,
        /// Pane live ID.
        pane: WorkspaceLiveId,
    },
    /// Select a tab row.
    SelectTab {
        /// Workspace live ID.
        workspace: WorkspaceLiveId,
        /// Tab live ID.
        tab: WorkspaceLiveId,
    },
    /// Open a pane context menu.
    OpenContextMenu {
        /// Pane live ID.
        pane: WorkspaceLiveId,
    },
    /// Request a split gesture.
    SplitPane {
        /// Pane live ID.
        pane: WorkspaceLiveId,
        /// Requested axis.
        axis: WorkspaceSplitAxis,
    },
    /// Invoke an action registry command.
    InvokeAction {
        /// Stable action ID.
        action_id: String,
    },
}

/// Reduces a command against a workspace shell model.
#[must_use]
pub fn reduce_workspace_shell_command(
    model: &WorkspaceShellModel,
    command: &WorkspaceShellCommand,
) -> WorkspaceShellCommandOutput {
    match reduce_workspace_shell_command_inner(model, command) {
        Ok((accepted_model, effects)) => WorkspaceShellCommandOutput {
            model: accepted_model,
            effects,
            diagnostics: Vec::new(),
        },
        Err(diagnostic) => WorkspaceShellCommandOutput {
            model: model.clone(),
            effects: Vec::new(),
            diagnostics: vec![diagnostic],
        },
    }
}

/// Rolls pane statuses into stable counts and an overall status.
#[must_use]
pub fn rollup_workspace_statuses(
    statuses: impl IntoIterator<Item = WorkspaceTaskStatus>,
) -> WorkspaceStatusRollup {
    let mut rollup = WorkspaceStatusRollup::empty();
    for status in statuses {
        rollup.increment(status);
    }
    rollup.finalize()
}

/// Rolls a tab's panes into stable status counts.
#[must_use]
pub fn tab_status_rollup(tab: &WorkspaceShellTab) -> WorkspaceStatusRollup {
    rollup_workspace_statuses(tab.panes.iter().map(|pane| pane.status))
}

/// Rolls a workspace's panes into stable status counts.
#[must_use]
pub fn workspace_status_rollup(workspace: &WorkspaceShellWorkspace) -> WorkspaceStatusRollup {
    rollup_workspace_statuses(
        workspace
            .tabs
            .iter()
            .flat_map(|tab| tab.panes.iter().map(|pane| pane.status)),
    )
}

/// Validates live IDs, durable IDs, and focus targets.
#[must_use]
pub fn validate_workspace_shell(model: &WorkspaceShellModel) -> Vec<WorkspaceShellDiagnostic> {
    let mut diagnostics = Vec::new();
    collect_duplicate_id_diagnostics(model, &mut diagnostics);
    collect_focus_diagnostics(model, &mut diagnostics);
    diagnostics
}

/// Projects workspace commands through the shared action registry.
#[must_use]
pub fn project_workspace_shell_actions(
    actions: Vec<WorkspaceShellActionDescriptor>,
) -> WorkspaceShellActionSurfaces {
    let descriptors = actions
        .iter()
        .map(action_descriptor_from_workspace_action)
        .collect::<Vec<_>>();
    let registry = crate::action_registry::build_registry(descriptors.clone());
    let workspace = actions
        .iter()
        .map(|action| workspace_action_projection(action, &registry.snapshot))
        .collect::<Vec<_>>();
    let keymap = registry.snapshot.keymap_bindings();
    let help = keymap
        .iter()
        .map(|binding| {
            let shortcut = shortcut_label(&binding.modifiers, &binding.key);
            (binding.action_id.clone(), shortcut)
        })
        .collect();
    WorkspaceShellActionSurfaces {
        descriptors,
        workspace,
        keymap,
        menu: registry.snapshot.menu_items(),
        palette: registry.snapshot.command_palette_items(),
        help,
    }
}

/// Builds a Meteorite-facing view model from shared shell state and action metadata.
#[must_use]
pub fn build_workspace_shell_view_model(
    model: &WorkspaceShellModel,
    actions: &WorkspaceShellActionSurfaces,
) -> WorkspaceShellViewModel {
    let mut diagnostics = model
        .diagnostics
        .iter()
        .map(diagnostic_view)
        .collect::<Vec<_>>();
    diagnostics.extend(validate_workspace_shell(model).iter().map(diagnostic_view));
    WorkspaceShellViewModel {
        workspaces: model
            .workspaces
            .iter()
            .map(|workspace| workspace_view(workspace, model.focus.as_ref()))
            .collect(),
        actions: actions.workspace.clone(),
        diagnostics,
    }
}

fn reduce_workspace_shell_command_inner(
    model: &WorkspaceShellModel,
    command: &WorkspaceShellCommand,
) -> Result<(WorkspaceShellModel, Vec<WorkspaceShellEffectRequest>), WorkspaceShellDiagnostic> {
    match command {
        WorkspaceShellCommand::CreateTab {
            workspace,
            tab,
            focus_policy,
        } => create_tab(model, workspace, tab.clone(), *focus_policy),
        WorkspaceShellCommand::SplitPane {
            workspace,
            tab,
            target_pane,
            pane,
            axis,
            focus_policy,
        } => split_pane(
            model,
            workspace,
            tab,
            target_pane,
            pane.clone(),
            *axis,
            *focus_policy,
        ),
        WorkspaceShellCommand::FocusPane {
            workspace,
            tab,
            pane,
        } => focus_pane(model, workspace, tab, pane),
        WorkspaceShellCommand::ClosePane {
            workspace,
            tab,
            pane,
        } => close_pane(model, workspace, tab, pane),
        WorkspaceShellCommand::RestoreLayout { model: candidate } => {
            restore_layout(candidate.clone())
        }
        WorkspaceShellCommand::UpdateTaskStatus { pane, status } => {
            update_task_status(model, pane, *status)
        }
        WorkspaceShellCommand::DisabledAction { action_id, reason } => {
            Err(WorkspaceShellDiagnostic::new(
                WorkspaceShellDiagnosticCode::DisabledAction,
                action_id,
                format!("workspace action `{action_id}` is disabled: {reason}"),
            ))
        }
    }
}

fn create_tab(
    model: &WorkspaceShellModel,
    workspace_id: &str,
    tab: WorkspaceShellTab,
    focus_policy: WorkspaceFocusPolicy,
) -> Result<(WorkspaceShellModel, Vec<WorkspaceShellEffectRequest>), WorkspaceShellDiagnostic> {
    ensure_unique_ids(model, &tab.live_id, &tab.persisted_id)?;
    let mut next = model.clone();
    let workspace_index = workspace_index(&next, workspace_id).ok_or_else(|| {
        missing_live_diagnostic(&next, workspace_id, DIAGNOSTIC_SUBJECT_WORKSPACE)
    })?;
    let new_focus = tab
        .active_pane
        .as_ref()
        .map(|pane| WorkspaceShellFocus::new(workspace_id, tab.live_id.clone(), pane.clone()));
    let inserted_tab_id = tab.live_id.clone();
    next.workspaces[workspace_index].tabs.push(tab);
    if focus_policy == WorkspaceFocusPolicy::Transfer {
        next.workspaces[workspace_index].active_tab = Some(inserted_tab_id.clone());
        next.focus = new_focus;
    }
    Ok((
        next,
        vec![WorkspaceShellEffectRequest::CreateTab {
            tab: inserted_tab_id,
        }],
    ))
}

fn split_pane(
    model: &WorkspaceShellModel,
    workspace_id: &str,
    tab_id: &str,
    target_pane: &str,
    pane: WorkspaceShellPane,
    axis: WorkspaceSplitAxis,
    focus_policy: WorkspaceFocusPolicy,
) -> Result<(WorkspaceShellModel, Vec<WorkspaceShellEffectRequest>), WorkspaceShellDiagnostic> {
    ensure_unique_ids(model, &pane.live_id, &pane.persisted_id)?;
    let mut next = model.clone();
    let (workspace_position, tab_position) = require_tab(&next, workspace_id, tab_id)?;
    if pane_index(
        &next.workspaces[workspace_position].tabs[tab_position],
        target_pane,
    )
    .is_none()
    {
        return Err(missing_live_diagnostic(
            &next,
            target_pane,
            DIAGNOSTIC_SUBJECT_PANE,
        ));
    }
    let inserted_pane_id = pane.live_id.clone();
    next.workspaces[workspace_position].tabs[tab_position]
        .panes
        .push(pane);
    if focus_policy == WorkspaceFocusPolicy::Transfer {
        next.workspaces[workspace_position].active_tab = Some(tab_id.to_string());
        next.workspaces[workspace_position].tabs[tab_position].active_pane =
            Some(inserted_pane_id.clone());
        next.focus = Some(WorkspaceShellFocus::new(
            workspace_id,
            tab_id,
            inserted_pane_id.clone(),
        ));
    }
    Ok((
        next,
        vec![WorkspaceShellEffectRequest::SplitPane {
            pane: inserted_pane_id,
            axis,
        }],
    ))
}

fn focus_pane(
    model: &WorkspaceShellModel,
    workspace_id: &str,
    tab_id: &str,
    pane_id: &str,
) -> Result<(WorkspaceShellModel, Vec<WorkspaceShellEffectRequest>), WorkspaceShellDiagnostic> {
    let mut next = model.clone();
    let (workspace_position, tab_position) = require_tab(&next, workspace_id, tab_id)?;
    if pane_index(
        &next.workspaces[workspace_position].tabs[tab_position],
        pane_id,
    )
    .is_none()
    {
        return Err(missing_live_diagnostic(
            &next,
            pane_id,
            DIAGNOSTIC_SUBJECT_PANE,
        ));
    }
    next.workspaces[workspace_position].active_tab = Some(tab_id.to_string());
    next.workspaces[workspace_position].tabs[tab_position].active_pane = Some(pane_id.to_string());
    next.focus = Some(WorkspaceShellFocus::new(workspace_id, tab_id, pane_id));
    Ok((
        next,
        vec![WorkspaceShellEffectRequest::FocusPane {
            pane: pane_id.to_string(),
        }],
    ))
}

fn close_pane(
    model: &WorkspaceShellModel,
    workspace_id: &str,
    tab_id: &str,
    pane_id: &str,
) -> Result<(WorkspaceShellModel, Vec<WorkspaceShellEffectRequest>), WorkspaceShellDiagnostic> {
    let mut next = model.clone();
    let (workspace_position, tab_position) = require_tab(&next, workspace_id, tab_id)?;
    let pane_position = pane_index(
        &next.workspaces[workspace_position].tabs[tab_position],
        pane_id,
    )
    .ok_or_else(|| missing_live_diagnostic(&next, pane_id, DIAGNOSTIC_SUBJECT_PANE))?;
    next.workspaces[workspace_position].tabs[tab_position]
        .panes
        .remove(pane_position);
    next.retired_live_ids.insert(pane_id.to_string());
    repair_focus_after_close(&mut next, workspace_position, tab_position, pane_id);
    Ok((
        next,
        vec![WorkspaceShellEffectRequest::ClosePane {
            pane: pane_id.to_string(),
        }],
    ))
}

fn restore_layout(
    candidate: WorkspaceShellModel,
) -> Result<(WorkspaceShellModel, Vec<WorkspaceShellEffectRequest>), WorkspaceShellDiagnostic> {
    let diagnostics = validate_workspace_shell(&candidate);
    if let Some(diagnostic) = diagnostics.into_iter().next() {
        return Err(WorkspaceShellDiagnostic::new(
            WorkspaceShellDiagnosticCode::UnsupportedRestoreShape,
            DIAGNOSTIC_SUBJECT_LAYOUT,
            diagnostic.message,
        ));
    }
    Ok((candidate, vec![WorkspaceShellEffectRequest::RestoreLayout]))
}

fn update_task_status(
    model: &WorkspaceShellModel,
    pane_id: &str,
    status: WorkspaceTaskStatus,
) -> Result<(WorkspaceShellModel, Vec<WorkspaceShellEffectRequest>), WorkspaceShellDiagnostic> {
    let mut next = model.clone();
    let Some((workspace_position, tab_position, pane_position)) =
        pane_position_in_model(&next, pane_id)
    else {
        return Err(missing_live_diagnostic(
            &next,
            pane_id,
            DIAGNOSTIC_SUBJECT_PANE,
        ));
    };
    next.workspaces[workspace_position].tabs[tab_position].panes[pane_position].status = status;
    Ok((
        next,
        vec![WorkspaceShellEffectRequest::UpdateTaskStatus {
            pane: pane_id.to_string(),
            status,
        }],
    ))
}

fn repair_focus_after_close(
    model: &mut WorkspaceShellModel,
    workspace_position: usize,
    tab_position: usize,
    closed_pane: &str,
) {
    let closed_pane_owned = closed_pane.to_string();
    if model.focus.as_ref().map(|focus| &focus.pane) != Some(&closed_pane_owned) {
        return;
    }
    let workspace_id = model.workspaces[workspace_position].live_id.clone();
    let tab = &mut model.workspaces[workspace_position].tabs[tab_position];
    let tab_id = tab.live_id.clone();
    let next_active_pane = tab.panes.first().map(|pane| pane.live_id.clone());
    tab.active_pane.clone_from(&next_active_pane);
    model.focus = next_active_pane.map(|pane| WorkspaceShellFocus::new(workspace_id, tab_id, pane));
}

fn ensure_unique_ids(
    model: &WorkspaceShellModel,
    live_id: &str,
    persisted_id: &str,
) -> Result<(), WorkspaceShellDiagnostic> {
    if all_live_ids(model)
        .iter()
        .any(|existing| existing == live_id)
    {
        return Err(WorkspaceShellDiagnostic::new(
            WorkspaceShellDiagnosticCode::DuplicateLiveId,
            live_id,
            format!("live ID `{live_id}` already exists"),
        ));
    }
    if all_persisted_ids(model)
        .iter()
        .any(|existing| existing == persisted_id)
    {
        return Err(WorkspaceShellDiagnostic::new(
            WorkspaceShellDiagnosticCode::DuplicatePersistedId,
            persisted_id,
            format!("persisted ID `{persisted_id}` already exists"),
        ));
    }
    Ok(())
}

fn require_tab(
    model: &WorkspaceShellModel,
    workspace_id: &str,
    tab_id: &str,
) -> Result<(usize, usize), WorkspaceShellDiagnostic> {
    let workspace_position = workspace_index(model, workspace_id).ok_or_else(|| {
        missing_live_diagnostic(model, workspace_id, DIAGNOSTIC_SUBJECT_WORKSPACE)
    })?;
    let tab_position = tab_index(&model.workspaces[workspace_position], tab_id)
        .ok_or_else(|| missing_live_diagnostic(model, tab_id, DIAGNOSTIC_SUBJECT_TAB))?;
    Ok((workspace_position, tab_position))
}

fn workspace_index(model: &WorkspaceShellModel, live_id: &str) -> Option<usize> {
    model
        .workspaces
        .iter()
        .position(|workspace| workspace.live_id == live_id)
}

fn tab_index(workspace: &WorkspaceShellWorkspace, live_id: &str) -> Option<usize> {
    workspace.tabs.iter().position(|tab| tab.live_id == live_id)
}

fn pane_index(tab: &WorkspaceShellTab, live_id: &str) -> Option<usize> {
    tab.panes.iter().position(|pane| pane.live_id == live_id)
}

fn pane_position_in_model(
    model: &WorkspaceShellModel,
    live_id: &str,
) -> Option<(usize, usize, usize)> {
    for (workspace_position, workspace) in model.workspaces.iter().enumerate() {
        for (tab_position, tab) in workspace.tabs.iter().enumerate() {
            if let Some(pane_position) = pane_index(tab, live_id) {
                return Some((workspace_position, tab_position, pane_position));
            }
        }
    }
    None
}

fn first_focus(workspaces: &[WorkspaceShellWorkspace]) -> Option<WorkspaceShellFocus> {
    workspaces.iter().find_map(|workspace| {
        workspace.tabs.iter().find_map(|tab| {
            tab.panes.first().map(|pane| {
                WorkspaceShellFocus::new(
                    workspace.live_id.clone(),
                    tab.live_id.clone(),
                    pane.live_id.clone(),
                )
            })
        })
    })
}

fn collect_duplicate_id_diagnostics(
    model: &WorkspaceShellModel,
    diagnostics: &mut Vec<WorkspaceShellDiagnostic>,
) {
    collect_duplicate_live_ids(all_live_ids(model), diagnostics);
    collect_duplicate_persisted_ids(all_persisted_ids(model), diagnostics);
}

fn collect_duplicate_live_ids(ids: Vec<String>, diagnostics: &mut Vec<WorkspaceShellDiagnostic>) {
    let mut seen = std::collections::BTreeSet::new();
    for id in ids {
        if !seen.insert(id.clone()) {
            diagnostics.push(WorkspaceShellDiagnostic::new(
                WorkspaceShellDiagnosticCode::DuplicateLiveId,
                id.clone(),
                format!("duplicate live ID `{id}`"),
            ));
        }
    }
}

fn collect_duplicate_persisted_ids(
    ids: Vec<String>,
    diagnostics: &mut Vec<WorkspaceShellDiagnostic>,
) {
    let mut seen = std::collections::BTreeSet::new();
    for id in ids {
        if !seen.insert(id.clone()) {
            diagnostics.push(WorkspaceShellDiagnostic::new(
                WorkspaceShellDiagnosticCode::DuplicatePersistedId,
                id.clone(),
                format!("duplicate persisted ID `{id}`"),
            ));
        }
    }
}

fn all_live_ids(model: &WorkspaceShellModel) -> Vec<String> {
    let mut ids = Vec::new();
    for workspace in &model.workspaces {
        ids.push(workspace.live_id.clone());
        for tab in &workspace.tabs {
            ids.push(tab.live_id.clone());
            ids.extend(tab.panes.iter().map(|pane| pane.live_id.clone()));
        }
    }
    ids
}

fn all_persisted_ids(model: &WorkspaceShellModel) -> Vec<String> {
    let mut ids = Vec::new();
    for workspace in &model.workspaces {
        ids.push(workspace.persisted_id.clone());
        for tab in &workspace.tabs {
            ids.push(tab.persisted_id.clone());
            ids.extend(tab.panes.iter().map(|pane| pane.persisted_id.clone()));
        }
    }
    ids
}

fn collect_focus_diagnostics(
    model: &WorkspaceShellModel,
    diagnostics: &mut Vec<WorkspaceShellDiagnostic>,
) {
    let Some(focus) = &model.focus else {
        return;
    };
    let Some(workspace_position) = workspace_index(model, &focus.workspace) else {
        diagnostics.push(missing_live_diagnostic(
            model,
            &focus.workspace,
            DIAGNOSTIC_SUBJECT_WORKSPACE,
        ));
        return;
    };
    let Some(tab_position) = tab_index(&model.workspaces[workspace_position], &focus.tab) else {
        diagnostics.push(missing_live_diagnostic(
            model,
            &focus.tab,
            DIAGNOSTIC_SUBJECT_TAB,
        ));
        return;
    };
    if pane_index(
        &model.workspaces[workspace_position].tabs[tab_position],
        &focus.pane,
    )
    .is_none()
    {
        diagnostics.push(missing_live_diagnostic(
            model,
            &focus.pane,
            DIAGNOSTIC_SUBJECT_PANE,
        ));
    }
}

fn missing_live_diagnostic(
    model: &WorkspaceShellModel,
    live_id: &str,
    subject: &str,
) -> WorkspaceShellDiagnostic {
    if model.retired_live_ids.contains(live_id) {
        WorkspaceShellDiagnostic::new(
            WorkspaceShellDiagnosticCode::StaleLiveId,
            live_id,
            format!("{subject} live ID `{live_id}` is stale"),
        )
    } else {
        WorkspaceShellDiagnostic::new(
            WorkspaceShellDiagnosticCode::UnknownLiveId,
            live_id,
            format!("{subject} live ID `{live_id}` is unknown"),
        )
    }
}

fn rollup_overall_status(rollup: &WorkspaceStatusRollup) -> WorkspaceTaskStatus {
    if rollup.blocked > 0 {
        WorkspaceTaskStatus::Blocked
    } else if rollup.working > 0 {
        WorkspaceTaskStatus::Working
    } else if rollup.unknown > 0 {
        WorkspaceTaskStatus::Unknown
    } else if rollup.done > 0 && rollup.idle == 0 {
        WorkspaceTaskStatus::Done
    } else if rollup.idle > 0 {
        WorkspaceTaskStatus::Idle
    } else {
        WorkspaceTaskStatus::Unknown
    }
}

fn action_descriptor_from_workspace_action(
    action: &WorkspaceShellActionDescriptor,
) -> crate::action_registry::ActionDescriptor {
    let source = crate::action_registry::ActionSource::new(ACTION_SOURCE_WORKSPACE_SHELL);
    let mut descriptor =
        crate::action_registry::ActionDescriptor::new(&action.id, &action.label, source)
            .with_category(ACTION_CATEGORY_WORKSPACE);
    if let Some(description) = &action.description {
        descriptor = descriptor.with_description(description.clone());
    }
    if let Some(shortcut) = &action.shortcut {
        descriptor = descriptor.with_shortcut(shortcut.clone());
    }
    if !action.enabled {
        let reason = action.disabled_reason.clone().unwrap_or_default();
        descriptor = descriptor
            .with_enablement(crate::action_registry::ActionEnablement::Disabled { reason });
    }
    descriptor
}

fn workspace_action_projection(
    action: &WorkspaceShellActionDescriptor,
    registry: &crate::action_registry::ActionRegistrySnapshot,
) -> WorkspaceShellActionProjection {
    let descriptor = registry.action(&action.id);
    let disabled_reason = descriptor.and_then(|item| registry.inactive_reason(item));
    let enabled = descriptor.is_some_and(|item| registry.is_active(item));
    let diagnostic = disabled_reason.as_ref().map(|reason| {
        WorkspaceShellDiagnostic::new(
            WorkspaceShellDiagnosticCode::DisabledAction,
            action.id.clone(),
            format!("workspace action `{}` is disabled: {reason}", action.id),
        )
    });
    WorkspaceShellActionProjection {
        action_id: action.id.clone(),
        label: action.label.clone(),
        category: ACTION_CATEGORY_WORKSPACE.to_string(),
        shortcut_label: action
            .shortcut
            .as_ref()
            .map(crate::action_registry::ActionShortcut::display),
        enabled,
        disabled_reason,
        focus_policy: action.focus_policy,
        diagnostic,
    }
}

fn shortcut_label(modifiers: &[String], key: &str) -> String {
    let mut parts = modifiers.to_vec();
    parts.push(key.to_string());
    parts.join("+")
}

fn workspace_view(
    workspace: &WorkspaceShellWorkspace,
    focus: Option<&WorkspaceShellFocus>,
) -> WorkspaceShellWorkspaceView {
    WorkspaceShellWorkspaceView {
        live_id: workspace.live_id.clone(),
        title: workspace.title.clone(),
        active: focus.is_some_and(|target| target.workspace == workspace.live_id),
        status_rollup: workspace_status_rollup(workspace),
        tabs: workspace
            .tabs
            .iter()
            .map(|tab| tab_view(workspace, tab, focus))
            .collect(),
    }
}

fn tab_view(
    workspace: &WorkspaceShellWorkspace,
    tab: &WorkspaceShellTab,
    focus: Option<&WorkspaceShellFocus>,
) -> WorkspaceShellTabView {
    WorkspaceShellTabView {
        live_id: tab.live_id.clone(),
        title: tab.title.clone(),
        active: workspace.active_tab.as_ref() == Some(&tab.live_id),
        status_rollup: tab_status_rollup(tab),
        panes: tab
            .panes
            .iter()
            .map(|pane| pane_view(workspace, tab, pane, focus))
            .collect(),
    }
}

fn pane_view(
    workspace: &WorkspaceShellWorkspace,
    tab: &WorkspaceShellTab,
    pane: &WorkspaceShellPane,
    focus: Option<&WorkspaceShellFocus>,
) -> WorkspaceShellPaneView {
    WorkspaceShellPaneView {
        live_id: pane.live_id.clone(),
        title: pane.title.clone(),
        status: pane.status.label().to_string(),
        focused: focus.is_some_and(|target| {
            target.workspace == workspace.live_id
                && target.tab == tab.live_id
                && target.pane == pane.live_id
        }),
        content_summary: pane.content_summary.clone(),
        diagnostics: pane.diagnostics.iter().map(diagnostic_view).collect(),
    }
}

fn diagnostic_view(diagnostic: &WorkspaceShellDiagnostic) -> WorkspaceShellDiagnosticView {
    WorkspaceShellDiagnosticView {
        code: format!("{:?}", diagnostic.code),
        subject: diagnostic.subject.clone(),
        message: diagnostic.message.clone(),
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
