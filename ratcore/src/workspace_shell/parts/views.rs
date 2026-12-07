//! Workspace shell action and view projections.

const ACTION_CATEGORY_SPACE: &str = "workspace";
const ACTION_SOURCE_SHELL: &str = "workspace-shell";

/// Renderable diagnostic view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticView {
    /// Stable diagnostic code label.
    pub code: String,
    /// Affected subject.
    pub subject: String,
    /// Human-readable message.
    pub message: String,
}

/// Renderable pane view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaneView {
    /// Pane live ID used for typed intents.
    pub live_id: super::types::PaneId,
    /// User-facing title.
    pub title: String,
    /// Status label.
    pub status: String,
    /// Whether this pane owns focus.
    pub focused: bool,
    /// Logical content summary.
    pub content_summary: String,
    /// Pane-local visible diagnostics.
    pub diagnostics: Vec<DiagnosticView>,
}

/// Renderable tab view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabView {
    /// Tab live ID used for typed intents.
    pub live_id: super::types::TabId,
    /// User-facing title.
    pub title: String,
    /// Whether this tab is active.
    pub active: bool,
    /// Aggregate status rollup.
    pub status_rollup: super::types::StatusRollup,
    /// Pane rows.
    pub panes: Vec<PaneView>,
}

/// Renderable workspace view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpaceView {
    /// Workspace live ID used for typed intents.
    pub live_id: super::types::WorkspaceId,
    /// User-facing title.
    pub title: String,
    /// Whether this workspace owns active focus.
    pub active: bool,
    /// Aggregate status rollup.
    pub status_rollup: super::types::StatusRollup,
    /// Tab rows.
    pub tabs: Vec<TabView>,
}

/// Meteorite-facing workspace shell view model with renderable data only.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewModel {
    /// Workspace rows.
    pub workspaces: Vec<SpaceView>,
    /// Workspace-specific action projections.
    pub actions: Vec<super::commands::ActionProjection>,
    /// Model-level visible diagnostics.
    pub diagnostics: Vec<DiagnosticView>,
    /// Overall workspace status.
    pub status_rollup: super::types::StatusRollup,
}

/// Projects workspace action descriptors through the shared registry.
#[must_use]
pub fn project_actions(
    actions: Vec<super::commands::ActionDescriptor>,
    defaults: crate::action_registry::BindingCatalogBuilder,
    context_generation: u64,
    capabilities: &crate::action_registry::RendererKeyCapabilities,
) -> super::commands::ActionSurfaces {
    let descriptors: Vec<_> = actions.iter().map(descriptor_from_action).collect();
    let registry = crate::action_registry::build_registry(descriptors.clone());
    let generation = defaults.generation();
    let catalog = match crate::action_registry::accept_binding_catalog(
        defaults.candidate(),
        &registry.snapshot,
        None,
    )
    .snapshot
    {
        Some(catalog) => catalog,
        None => crate::action_registry::accept_binding_catalog(
            crate::action_registry::BindingCatalogBuilder::application_defaults(generation)
                .candidate(),
            &registry.snapshot,
            None,
        )
        .snapshot
        .expect("empty binding catalog is always valid"),
    };
    let active = catalog
        .activate(
            context_generation,
            vec![crate::action_registry::ActiveBindingLayer::new(
                crate::action_registry::APPLICATION_DEFAULT_LAYER_ID,
                generation,
            )],
        )
        .expect("application defaults layer is active");
    let bindings = crate::action_registry::project_binding_command_views(
        &catalog,
        &registry.snapshot,
        &active,
        capabilities,
    );
    let workspace = actions
        .iter()
        .map(|action| {
            action_projection(
                action,
                &catalog,
                &registry.snapshot,
                &active,
                capabilities,
            )
        })
        .collect();
    super::commands::ActionSurfaces {
        descriptors,
        workspace,
        catalog,
        active,
        keymap: crate::action_registry::project_keymap_bindings(&bindings),
        menu: crate::action_registry::project_menu_items(&bindings),
        palette: crate::action_registry::project_command_palette_items(&bindings),
        help: crate::action_registry::project_shortcut_help_sections(&bindings),
    }
}

/// Builds a renderer-neutral view model.
#[must_use]
pub fn build_view_model(
    model: &super::state::Model,
    actions: &super::commands::ActionSurfaces,
) -> ViewModel {
    debug_assert!(model.workspaces.len() <= model.workspaces.capacity());
    debug_assert!(actions.workspace.len() <= actions.workspace.capacity());
    let workspaces = model
        .workspaces
        .iter()
        .map(|space| space_view(space, model))
        .collect();
    let diagnostics = model.diagnostics.iter().map(diagnostic_view).collect();
    let status_rollup = super::types::rollup(
        model
            .workspaces
            .iter()
            .flat_map(|space| space.tabs.iter())
            .flat_map(|tab| tab.panes.iter().map(|pane| pane.status)),
    );
    ViewModel {
        workspaces,
        actions: actions.workspace.clone(),
        diagnostics,
        status_rollup,
    }
}

fn descriptor_from_action(
    action: &super::commands::ActionDescriptor,
) -> crate::action_registry::ActionDescriptor {
    let mut descriptor = crate::action_registry::ActionDescriptor::new(
        action.id.clone(),
        action.label.clone(),
        crate::action_registry::ActionSource::new(ACTION_SOURCE_SHELL),
    )
    .with_category(ACTION_CATEGORY_SPACE);
    if let Some(description) = &action.description {
        descriptor = descriptor.with_description(description.clone());
    }
    if !action.enabled {
        descriptor =
            descriptor.with_enablement(crate::action_registry::ActionEnablement::Disabled {
                reason: action
                    .disabled_reason
                    .clone()
                    .unwrap_or_else(|| String::from("disabled")),
            });
    }
    descriptor
}

fn action_projection(
    action: &super::commands::ActionDescriptor,
    catalog: &crate::action_registry::BindingCatalogSnapshot,
    registry: &crate::action_registry::ActionRegistrySnapshot,
    active: &crate::action_registry::ActiveBindingLayers,
    capabilities: &crate::action_registry::RendererKeyCapabilities,
) -> super::commands::ActionProjection {
    let is_enabled = action.enabled;
    let diagnostic = disabled_diagnostic(action, is_enabled);
    let bindings = crate::action_registry::where_is_action(
        catalog,
        registry,
        active,
        &action.id,
        capabilities,
    );
    super::commands::ActionProjection {
        action_id: action.id.clone(),
        label: action.label.clone(),
        category: ACTION_CATEGORY_SPACE.to_string(),
        bindings,
        enabled: is_enabled,
        disabled_reason: action.disabled_reason.clone(),
        focus_policy: action.focus_policy,
        diagnostic,
    }
}

fn disabled_diagnostic(
    action: &super::commands::ActionDescriptor,
    is_enabled: bool,
) -> Option<super::types::Diagnostic> {
    if is_enabled {
        return None;
    }
    Some(super::types::Diagnostic::new(
        super::types::DiagnosticCode::DisabledAction,
        action.id.to_string(),
        action
            .disabled_reason
            .clone()
            .unwrap_or_else(|| String::from("disabled")),
    ))
}

fn space_view(space: &super::state::Space, model: &super::state::Model) -> SpaceView {
    let is_active = model
        .focus
        .as_ref()
        .map(|focus| focus.workspace == space.live_id)
        .unwrap_or(false);
    let tabs = space
        .tabs
        .iter()
        .map(|tab| tab_view(tab, space, model))
        .collect();
    SpaceView {
        live_id: space.live_id.clone(),
        title: space.title.clone(),
        active: is_active,
        status_rollup: super::types::space_rollup(space),
        tabs,
    }
}

fn tab_view(
    tab: &super::state::Tab,
    space: &super::state::Space,
    model: &super::state::Model,
) -> TabView {
    let is_active = space.active_tab.as_ref() == Some(&tab.live_id);
    let panes = tab
        .panes
        .iter()
        .map(|pane| pane_view(pane, tab, space, model))
        .collect();
    TabView {
        live_id: tab.live_id.clone(),
        title: tab.title.clone(),
        active: is_active,
        status_rollup: super::types::tab_rollup(tab),
        panes,
    }
}

fn pane_view(
    pane: &super::state::Pane,
    tab: &super::state::Tab,
    space: &super::state::Space,
    model: &super::state::Model,
) -> PaneView {
    let is_focused = model
        .focus
        .as_ref()
        .map(|focus| {
            focus.workspace == space.live_id
                && focus.tab == tab.live_id
                && focus.pane == pane.live_id
        })
        .unwrap_or(false);
    PaneView {
        live_id: pane.live_id.clone(),
        title: pane.title.clone(),
        status: pane.status.label().to_string(),
        focused: is_focused,
        content_summary: pane.content_summary.clone(),
        diagnostics: pane.diagnostics.iter().map(diagnostic_view).collect(),
    }
}

fn diagnostic_view(diagnostic: &super::types::Diagnostic) -> DiagnosticView {
    DiagnosticView {
        code: format!("{:?}", diagnostic.code),
        subject: diagnostic.subject.clone(),
        message: diagnostic.message.clone(),
    }
}
