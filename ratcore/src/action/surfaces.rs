use super::binding_core::{
    ActionBindingsProjection, BindingCommandViews, BindingInspection, BindingInspectionState,
};

/// Deterministic action registry snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionRegistrySnapshot {
    pub(super) actions: Vec<super::ActionDescriptor>,
    pub(super) blocked_reasons: std::collections::BTreeMap<super::ActionId, String>,
}

impl ActionRegistrySnapshot {
    /// Returns descriptors sorted by category, label, and ID.
    #[must_use]
    pub fn actions(&self) -> &[super::ActionDescriptor] {
        &self.actions
    }

    /// Finds an action by its canonical ID.
    #[must_use]
    pub fn action(&self, id: &super::ActionId) -> Option<&super::ActionDescriptor> {
        self.actions.iter().find(|action| &action.id == id)
    }

    /// Finds an action by raw text at an ingestion or compatibility boundary.
    #[must_use]
    pub fn action_by_raw_id(&self, id: &str) -> Option<&super::ActionDescriptor> {
        self.actions.iter().find(|action| action.id.as_str() == id)
    }

    /// Returns true when an action is enabled and not blocked by registry diagnostics.
    #[must_use]
    pub fn is_active(&self, action: &super::ActionDescriptor) -> bool {
        action.enablement.is_enabled() && !self.blocked_reasons.contains_key(&action.id)
    }

    /// Returns the inactive reason for a descriptor, when one exists.
    #[must_use]
    pub fn inactive_reason(&self, action: &super::ActionDescriptor) -> Option<String> {
        self.blocked_reasons
            .get(&action.id)
            .cloned()
            .or_else(|| action.enablement.disabled_reason().map(ToOwned::to_owned))
    }

    /// Projects all valid actions for toolbar-like consumers.
    #[must_use]
    pub fn toolbar_items(&self) -> Vec<ToolbarItemProjection> {
        self.actions
            .iter()
            .map(|action| ToolbarItemProjection {
                action_id: action.id.clone(),
                label: action.label.clone(),
                icon: action.icon.clone(),
                enabled: self.is_active(action),
                disabled_reason: self.inactive_reason(action),
            })
            .collect()
    }
}

/// Projection for keymap binding consumers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeymapBindingProjection {
    /// Stable action ID.
    pub action_id: super::ActionId,
    /// Action label.
    pub label: String,
    /// Accepted bindings with winner/shadow/source evidence.
    pub bindings: Vec<BindingInspection>,
}

/// Projection for leader-key menu consumers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaderEntryProjection {
    /// Stable action ID.
    pub action_id: super::ActionId,
    /// Action label.
    pub label: String,
    /// Accepted bindings with winner/shadow/source evidence.
    pub bindings: Vec<BindingInspection>,
}

/// Projection for command palette consumers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandPaletteItemProjection {
    /// Stable action ID.
    pub action_id: super::ActionId,
    /// Action label.
    pub label: String,
    /// Optional action description.
    pub description: Option<String>,
    /// Action category.
    pub category: String,
    /// Accepted bindings with winner/shadow/source evidence.
    pub bindings: Vec<BindingInspection>,
    /// Whether the item can be activated.
    pub enabled: bool,
    /// Disabled reason when the item cannot be activated.
    pub disabled_reason: Option<String>,
}

/// Projection for menu consumers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItemProjection {
    /// Stable action ID.
    pub action_id: super::ActionId,
    /// Action label.
    pub label: String,
    /// Action category.
    pub category: String,
    /// Accepted bindings with winner/shadow/source evidence.
    pub bindings: Vec<BindingInspection>,
    /// Whether the item can be activated.
    pub enabled: bool,
    /// Disabled reason when the item cannot be activated.
    pub disabled_reason: Option<String>,
}

/// Projection for toolbar consumers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolbarItemProjection {
    /// Stable action ID.
    pub action_id: super::ActionId,
    /// Action label.
    pub label: String,
    /// Optional icon name or glyph identifier.
    pub icon: Option<String>,
    /// Whether the item can be activated.
    pub enabled: bool,
    /// Disabled reason when the item cannot be activated.
    pub disabled_reason: Option<String>,
}

/// Shortcut help section projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutHelpSectionProjection {
    /// Category heading.
    pub category: String,
    /// Entries in the category.
    pub entries: Vec<ShortcutHelpEntryProjection>,
}

/// Shortcut help entry projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutHelpEntryProjection {
    /// Stable action ID.
    pub action_id: super::ActionId,
    /// Action label.
    pub label: String,
    /// Accepted bindings with winner/shadow/source evidence.
    pub bindings: Vec<BindingInspection>,
    /// Whether the shortcut can currently be activated.
    pub enabled: bool,
    /// Disabled reason when the shortcut cannot be activated.
    pub disabled_reason: Option<String>,
}

impl ActionBindingsProjection {
    /// Returns labels for bindings that currently win resolution.
    #[must_use]
    pub fn winning_labels(&self) -> Vec<String> {
        self.bindings
            .iter()
            .filter(|binding| binding.state == BindingInspectionState::Winner)
            .map(|binding| binding.sequence_label.clone())
            .collect()
    }

    /// Returns bindings that are accepted but shadowed by a higher layer.
    #[must_use]
    pub fn shadowed_bindings(&self) -> Vec<&BindingInspection> {
        self.bindings
            .iter()
            .filter(|binding| binding.state == BindingInspectionState::Shadowed)
            .collect()
    }
}

impl From<&ActionBindingsProjection> for KeymapBindingProjection {
    fn from(row: &ActionBindingsProjection) -> Self {
        Self {
            action_id: row.action_id.clone(),
            label: row.label.clone(),
            bindings: row.bindings.clone(),
        }
    }
}

impl From<&ActionBindingsProjection> for LeaderEntryProjection {
    fn from(row: &ActionBindingsProjection) -> Self {
        Self {
            action_id: row.action_id.clone(),
            label: row.label.clone(),
            bindings: row.bindings.clone(),
        }
    }
}

impl From<&ActionBindingsProjection> for CommandPaletteItemProjection {
    fn from(row: &ActionBindingsProjection) -> Self {
        Self {
            action_id: row.action_id.clone(),
            label: row.label.clone(),
            description: None,
            category: row.category.clone(),
            bindings: row.bindings.clone(),
            enabled: row.enabled,
            disabled_reason: row.disabled_reason.clone(),
        }
    }
}

impl From<&ActionBindingsProjection> for MenuItemProjection {
    fn from(row: &ActionBindingsProjection) -> Self {
        Self {
            action_id: row.action_id.clone(),
            label: row.label.clone(),
            category: row.category.clone(),
            bindings: row.bindings.clone(),
            enabled: row.enabled,
            disabled_reason: row.disabled_reason.clone(),
        }
    }
}

/// Projects keymap-like rows from accepted catalog views.
#[must_use]
pub fn project_keymap_bindings(views: &BindingCommandViews) -> Vec<KeymapBindingProjection> {
    views
        .keymap
        .iter()
        .map(KeymapBindingProjection::from)
        .collect()
}

/// Projects leader-menu rows from accepted catalog views.
#[must_use]
pub fn project_leader_entries(views: &BindingCommandViews) -> Vec<LeaderEntryProjection> {
    views
        .leader
        .iter()
        .map(LeaderEntryProjection::from)
        .collect()
}

/// Projects menu rows from accepted catalog views.
#[must_use]
pub fn project_menu_items(views: &BindingCommandViews) -> Vec<MenuItemProjection> {
    views.menu.iter().map(MenuItemProjection::from).collect()
}

/// Projects command-palette rows from accepted catalog views.
#[must_use]
pub fn project_command_palette_items(
    views: &BindingCommandViews,
) -> Vec<CommandPaletteItemProjection> {
    views
        .palette
        .iter()
        .map(CommandPaletteItemProjection::from)
        .collect()
}

/// Projects shortcut help grouped by action category.
#[must_use]
pub fn project_shortcut_help_sections(
    views: &BindingCommandViews,
) -> Vec<ShortcutHelpSectionProjection> {
    let mut grouped: std::collections::BTreeMap<String, Vec<ShortcutHelpEntryProjection>> =
        std::collections::BTreeMap::new();
    for row in &views.shortcut_help {
        grouped
            .entry(row.category.clone())
            .or_default()
            .push(ShortcutHelpEntryProjection {
                action_id: row.action_id.clone(),
                label: row.label.clone(),
                bindings: row.bindings.clone(),
                enabled: row.enabled,
                disabled_reason: row.disabled_reason.clone(),
            });
    }
    grouped
        .into_iter()
        .map(|(category, entries)| ShortcutHelpSectionProjection { category, entries })
        .collect()
}
