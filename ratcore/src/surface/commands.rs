use super::*;

/// Projected command data for IDE command surfaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdeCommandSurfaces {
    /// Keymap bindings.
    pub keymap: Vec<crate::action_registry::KeymapBindingProjection>,
    /// Leader-key entries.
    pub leader: Vec<crate::action_registry::LeaderEntryProjection>,
    /// Command palette entries.
    pub palette: Vec<crate::action_registry::CommandPaletteItemProjection>,
    /// Menu entries.
    pub menu: Vec<crate::action_registry::MenuItemProjection>,
    /// Shortcut help grouped by category.
    pub help: Vec<crate::action_registry::ShortcutHelpSectionProjection>,
}

pub(super) fn registry_issues(
    registry: &crate::action_registry::ActionRegistryBuild,
) -> Vec<IdeIssue> {
    registry
        .issues
        .iter()
        .map(|issue| {
            IdeIssue::new(
                IdeIssueCode::ActionRegistryIssue,
                issue.field.clone().unwrap_or_else(|| "action".to_string()),
                issue.message.clone(),
            )
        })
        .collect()
}

pub(super) fn command_surfaces(
    registry: &crate::action_registry::ActionRegistryBuild,
    catalog: &crate::action_registry::BindingCatalogSnapshot,
    active: &crate::action_registry::ActiveBindingLayers,
    capabilities: &crate::action_registry::RendererKeyCapabilities,
) -> IdeCommandSurfaces {
    let bindings = crate::action_registry::project_binding_command_views(
        catalog,
        &registry.snapshot,
        active,
        capabilities,
    );
    IdeCommandSurfaces {
        keymap: crate::action_registry::project_keymap_bindings(&bindings),
        leader: crate::action_registry::project_leader_entries(&bindings),
        palette: crate::action_registry::project_command_palette_items(&bindings),
        menu: crate::action_registry::project_menu_items(&bindings),
        help: crate::action_registry::project_shortcut_help_sections(&bindings),
    }
}
