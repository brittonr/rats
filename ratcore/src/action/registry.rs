//! Renderer-neutral action registry and projection helpers.
//!
//! The registry is a pure metadata core for command-like UI surfaces. It keeps
//! action descriptors independent of ratatui, Dioxus, crossterm, or browser
//! event types, then exposes deterministic projection structs that renderer
//! crates can adapt into keymaps, command palettes, menus, toolbars, and
//! shortcut help.
//!
//! # Example
//!
//! ```
//! use ratcore::action_registry::{
//!     ActionDescriptor, ActionSource, build_registry,
//! };
//!
//! let registry = build_registry(vec![
//!     ActionDescriptor::new("file.save", "Save", ActionSource::new("builtin"))
//!         .with_category("file"),
//! ]);
//!
//! assert!(registry.is_valid());
//! let toolbar_items = registry.snapshot.toolbar_items();
//! assert_eq!(toolbar_items[0].action_id, "file.save");
//! ```
//!
//! Migration path: keep existing renderer-specific command structs as thin
//! adapters, build this registry at application startup, fail startup or disable
//! ambiguous bindings when [`ActionRegistryBuild::issues`] is non-empty, and
//! feed the resulting snapshot into each renderer projection instead of copying
//! labels, shortcuts, and enablement decisions by hand.

const DEFAULT_CATEGORY: &str = "general";
const FIELD_ID: &str = "id";
const FIELD_LABEL: &str = "label";
const FIELD_SOURCE: &str = "source";
const FIELD_CATEGORY: &str = "category";

semantic_string_id! {
    /// Canonical identifier for an action registered with the shared action registry.
    ///
    /// This is a role-only identity: malformed text remains representable until
    /// registry validation reports it. It is compiler-distinct from item and target
    /// identities even when their textual values match.
    ///
    /// ```compile_fail
    /// use ratcore::action_registry::{ActionDescriptor, ActionSource, DesktopMenuItemId};
    /// let item = DesktopMenuItemId::new("file.save");
    /// let _ = ActionDescriptor::new(item, "Save", ActionSource::new("test"));
    /// ```
    pub struct ActionId;
}

/// Metadata describing where an action came from.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ActionSource {
    /// Stable source name, such as `builtin`, `plugin:git`, or `user-config`.
    pub name: String,
    /// Optional source kind for diagnostics and grouping.
    pub kind: Option<String>,
}

impl ActionSource {
    /// Creates source metadata with a stable source name.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            kind: None,
        }
    }

    /// Adds a source kind.
    #[must_use]
    pub fn with_kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = Some(kind.into());
        self
    }
}

/// Deterministic action enablement state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionEnablement {
    /// The action can be activated when no registry conflict blocks it.
    Enabled,
    /// The action is visible but cannot be activated.
    Disabled {
        /// Human-readable disabled reason.
        reason: String,
    },
}

impl ActionEnablement {
    /// Returns true when the descriptor declares itself enabled.
    #[must_use]
    pub fn is_enabled(&self) -> bool {
        matches!(self, Self::Enabled)
    }

    /// Returns the disabled reason when present.
    #[must_use]
    pub fn disabled_reason(&self) -> Option<&str> {
        match self {
            Self::Enabled => None,
            Self::Disabled { reason } => Some(reason.as_str()),
        }
    }
}

/// Renderer-neutral action descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionDescriptor {
    /// Stable action ID.
    pub id: ActionId,
    /// Display label.
    pub label: String,
    /// Optional longer description.
    pub description: Option<String>,
    /// Optional icon name or glyph identifier.
    pub icon: Option<String>,
    /// Category used for deterministic grouping.
    pub category: String,
    /// Source metadata for diagnostics.
    pub source: ActionSource,
    /// Deterministic enablement state.
    pub enablement: ActionEnablement,
}

impl ActionDescriptor {
    /// Creates a descriptor with the required stable metadata.
    #[must_use]
    pub fn new(id: impl Into<ActionId>, label: impl Into<String>, source: ActionSource) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            icon: None,
            category: DEFAULT_CATEGORY.to_string(),
            source,
            enablement: ActionEnablement::Enabled,
        }
    }

    /// Adds a longer description.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds an icon identifier.
    #[must_use]
    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Sets a category.
    #[must_use]
    pub fn with_category(mut self, category: impl Into<String>) -> Self {
        self.category = category.into();
        self
    }

    /// Sets the enablement state.
    #[must_use]
    pub fn with_enablement(mut self, enablement: ActionEnablement) -> Self {
        self.enablement = enablement;
        self
    }
}

mod assembly;
#[path = "key_sequence.rs"]
mod binding_core;
mod binding_defaults;
mod compatibility;
mod contextual;
mod desktop_menu;
mod diagnostics;
mod leader_input;
mod surfaces;
pub use assembly::build_registry;
pub use binding_defaults::{
    APPLICATION_DEFAULT_LAYER_ID, APPLICATION_DEFAULT_PRECEDENCE, BindingCatalogBuilder,
    CatalogInput, CatalogInputBuildError, CatalogInputOutcome, LEADER_TRANSIENT_LAYER_ID,
    LEADER_TRANSIENT_PRECEDENCE, LeaderCatalogSelection, LeaderSelectionOutcome,
    STALE_LEADER_SELECTION, USER_BINDING_LAYER_ID, USER_BINDING_PRECEDENCE, activate_leader_layer,
    application_routing_snapshot, dispatch_leader_selection, leader_transient_layer,
    rebind_to_user_layer, sequence_label, stroke_label,
};
pub use compatibility::*;
pub use contextual::*;
pub use leader_input::{CatalogLeader, CatalogLeaderError, CatalogLeaderOutcome};

pub use binding_core::*;
pub use desktop_menu::{
    DesktopMenuCheckedState, DesktopMenuDiagnostic, DesktopMenuDiagnosticCode, DesktopMenuEntry,
    DesktopMenuFocusNode, DesktopMenuFocusProjection, DesktopMenuFocusRole, DesktopMenuItemKind,
    DesktopMenuItemProjection, DesktopMenuProjection, DesktopMenuRenderer,
    DesktopMenuRendererProjection, build_desktop_menu_projection, project_desktop_menu_focus,
    project_desktop_menu_renderer,
};
pub use diagnostics::{ActionRegistryIssue, ActionRegistryIssueCode};
pub use surfaces::{
    ActionRegistrySnapshot, CommandPaletteItemProjection, KeymapBindingProjection,
    LeaderEntryProjection, MenuItemProjection, ShortcutHelpEntryProjection,
    ShortcutHelpSectionProjection, ToolbarItemProjection, project_command_palette_items,
    project_keymap_bindings, project_leader_entries, project_menu_items,
    project_shortcut_help_sections,
};

/// Result of building an action registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionRegistryBuild {
    /// Valid registry snapshot. Malformed and duplicate-ID descriptors are omitted.
    pub snapshot: ActionRegistrySnapshot,
    /// Deterministic validation diagnostics.
    pub issues: Vec<ActionRegistryIssue>,
}

impl ActionRegistryBuild {
    /// Returns true when the registry had no validation issues.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }
}
#[cfg(test)]
#[path = "tests.rs"]
mod tests;
