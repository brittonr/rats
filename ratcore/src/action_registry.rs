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
//!     ActionDescriptor, ActionShortcut, ActionSource, build_registry,
//! };
//!
//! let registry = build_registry(vec![
//!     ActionDescriptor::new("file.save", "Save", ActionSource::new("builtin"))
//!         .with_category("file")
//!         .with_shortcut(ActionShortcut::global("s", vec!["Ctrl".to_string()])),
//! ]);
//!
//! assert!(registry.is_valid());
//! let tui_menu_items = registry.snapshot.menu_items();
//! let meteorite_palette_items = registry.snapshot.command_palette_items();
//! assert_eq!(tui_menu_items[0].action_id, "file.save");
//! assert_eq!(meteorite_palette_items[0].action_id, "file.save");
//! ```
//!
//! Migration path: keep existing renderer-specific command structs as thin
//! adapters, build this registry at application startup, fail startup or disable
//! ambiguous bindings when [`ActionRegistryBuild::issues`] is non-empty, and
//! feed the resulting snapshot into each renderer projection instead of copying
//! labels, shortcuts, and enablement decisions by hand.

const DEFAULT_CATEGORY: &str = "general";
const DEFAULT_SHORTCUT_SCOPE: &str = "global";
const DISPLAY_SEPARATOR: &str = "+";
const FIELD_ID: &str = "id";
const FIELD_LABEL: &str = "label";
const FIELD_SOURCE: &str = "source";
const FIELD_CATEGORY: &str = "category";
const FIELD_SHORTCUT_SCOPE: &str = "shortcut.scope";
const FIELD_SHORTCUT_KEY: &str = "shortcut.key";
const FIELD_SHORTCUT_MODIFIER: &str = "shortcut.modifier";
const BLOCKED_CONFLICT_REASON: &str = "shortcut conflict";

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

/// A keyboard shortcut in a named command scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionShortcut {
    /// Shortcut scope, such as `global`, `editor`, or `palette`.
    pub scope: String,
    /// Key name, such as `k`, `Enter`, or `F1`.
    pub key: String,
    /// Modifier names, such as `Ctrl`, `Alt`, or `Shift`.
    pub modifiers: Vec<String>,
}

impl ActionShortcut {
    /// Creates a shortcut in a named scope.
    #[must_use]
    pub fn new(scope: impl Into<String>, key: impl Into<String>, modifiers: Vec<String>) -> Self {
        Self {
            scope: scope.into(),
            key: key.into(),
            modifiers,
        }
    }

    /// Creates a shortcut in the global command scope.
    #[must_use]
    pub fn global(key: impl Into<String>, modifiers: Vec<String>) -> Self {
        Self::new(DEFAULT_SHORTCUT_SCOPE, key, modifiers)
    }

    /// Returns a deterministic user-facing shortcut label.
    #[must_use]
    pub fn display(&self) -> String {
        let mut parts = self.modifiers.clone();
        parts.push(self.key.clone());
        parts.join(DISPLAY_SEPARATOR)
    }

    fn canonical_key(&self) -> ShortcutConflictKey {
        let mut modifiers = self
            .modifiers
            .iter()
            .map(|modifier| modifier.trim().to_lowercase())
            .collect::<Vec<_>>();
        modifiers.sort();
        ShortcutConflictKey {
            scope: self.scope.trim().to_lowercase(),
            key: self.key.trim().to_lowercase(),
            modifiers,
        }
    }
}

/// Renderer-neutral action descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionDescriptor {
    /// Stable action ID.
    pub id: String,
    /// Display label.
    pub label: String,
    /// Optional longer description.
    pub description: Option<String>,
    /// Optional keyboard shortcut.
    pub shortcut: Option<ActionShortcut>,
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
    pub fn new(id: impl Into<String>, label: impl Into<String>, source: ActionSource) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
            shortcut: None,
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

    /// Adds a shortcut.
    #[must_use]
    pub fn with_shortcut(mut self, shortcut: ActionShortcut) -> Self {
        self.shortcut = Some(shortcut);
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

/// Stable issue code for registry validation diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ActionRegistryIssueCode {
    /// An action ID is empty after trimming whitespace.
    EmptyId,
    /// An action label is empty after trimming whitespace.
    EmptyLabel,
    /// An action category is empty after trimming whitespace.
    EmptyCategory,
    /// An action source name is empty after trimming whitespace.
    EmptySource,
    /// A shortcut scope is empty after trimming whitespace.
    EmptyShortcutScope,
    /// A shortcut key is empty after trimming whitespace.
    EmptyShortcutKey,
    /// A shortcut modifier is empty after trimming whitespace.
    EmptyShortcutModifier,
    /// More than one descriptor declared the same action ID.
    DuplicateId,
    /// More than one enabled action declared the same shortcut in the same scope.
    ShortcutConflict,
}

/// Deterministic registry validation diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionRegistryIssue {
    /// Stable issue code.
    pub code: ActionRegistryIssueCode,
    /// Affected descriptor IDs when known.
    pub action_ids: Vec<String>,
    /// Affected field when the issue is field-local.
    pub field: Option<String>,
    /// Human-readable diagnostic.
    pub message: String,
}

impl ActionRegistryIssue {
    fn field_issue(
        code: ActionRegistryIssueCode,
        action_id: String,
        field: &str,
        message: &str,
    ) -> Self {
        Self {
            code,
            action_ids: vec![action_id],
            field: Some(field.to_string()),
            message: message.to_string(),
        }
    }

    fn multi_action_issue(
        code: ActionRegistryIssueCode,
        mut action_ids: Vec<String>,
        message: String,
    ) -> Self {
        action_ids.sort();
        action_ids.dedup();
        Self {
            code,
            action_ids,
            field: None,
            message,
        }
    }
}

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

/// Deterministic action registry snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionRegistrySnapshot {
    actions: Vec<ActionDescriptor>,
    blocked_reasons: std::collections::BTreeMap<String, String>,
}

impl ActionRegistrySnapshot {
    /// Returns descriptors sorted by category, label, and ID.
    #[must_use]
    pub fn actions(&self) -> &[ActionDescriptor] {
        &self.actions
    }

    /// Finds an action by ID.
    #[must_use]
    pub fn action(&self, id: &str) -> Option<&ActionDescriptor> {
        self.actions.iter().find(|action| action.id == id)
    }

    /// Returns true when an action is enabled and not blocked by registry diagnostics.
    #[must_use]
    pub fn is_active(&self, action: &ActionDescriptor) -> bool {
        action.enablement.is_enabled() && !self.blocked_reasons.contains_key(&action.id)
    }

    /// Returns the inactive reason for a descriptor, when one exists.
    #[must_use]
    pub fn inactive_reason(&self, action: &ActionDescriptor) -> Option<String> {
        self.blocked_reasons
            .get(&action.id)
            .cloned()
            .or_else(|| action.enablement.disabled_reason().map(ToOwned::to_owned))
    }

    /// Projects active shortcut bindings for keymap-like consumers.
    #[must_use]
    pub fn keymap_bindings(&self) -> Vec<KeymapBindingProjection> {
        self.actions
            .iter()
            .filter(|action| self.is_active(action))
            .filter_map(|action| {
                let shortcut = action.shortcut.as_ref()?;
                Some(KeymapBindingProjection {
                    action_id: action.id.clone(),
                    label: action.label.clone(),
                    scope: shortcut.scope.clone(),
                    key: shortcut.key.clone(),
                    modifiers: shortcut.modifiers.clone(),
                })
            })
            .collect()
    }

    /// Projects active shortcut entries for leader-key-like consumers.
    #[must_use]
    pub fn leader_entries(&self) -> Vec<LeaderEntryProjection> {
        self.keymap_bindings()
            .into_iter()
            .map(|binding| LeaderEntryProjection {
                action_id: binding.action_id,
                label: binding.label,
                shortcut_label: shortcut_label(&binding.modifiers, &binding.key),
                scope: binding.scope,
            })
            .collect()
    }

    /// Projects all valid actions for command-palette-like consumers.
    #[must_use]
    pub fn command_palette_items(&self) -> Vec<CommandPaletteItemProjection> {
        self.actions
            .iter()
            .map(|action| CommandPaletteItemProjection {
                action_id: action.id.clone(),
                label: action.label.clone(),
                description: action.description.clone(),
                category: action.category.clone(),
                shortcut_label: action.shortcut.as_ref().map(ActionShortcut::display),
                enabled: self.is_active(action),
                disabled_reason: self.inactive_reason(action),
            })
            .collect()
    }

    /// Projects all valid actions for menu-like consumers.
    #[must_use]
    pub fn menu_items(&self) -> Vec<MenuItemProjection> {
        self.actions
            .iter()
            .map(|action| MenuItemProjection {
                action_id: action.id.clone(),
                label: action.label.clone(),
                category: action.category.clone(),
                shortcut_label: action.shortcut.as_ref().map(ActionShortcut::display),
                enabled: self.is_active(action),
                disabled_reason: self.inactive_reason(action),
            })
            .collect()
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

    /// Projects shortcut help entries grouped by category.
    #[must_use]
    pub fn shortcut_help_sections(&self) -> Vec<ShortcutHelpSectionProjection> {
        let mut grouped: std::collections::BTreeMap<String, Vec<ShortcutHelpEntryProjection>> =
            std::collections::BTreeMap::new();
        for action in &self.actions {
            let Some(shortcut) = &action.shortcut else {
                continue;
            };
            grouped
                .entry(action.category.clone())
                .or_default()
                .push(ShortcutHelpEntryProjection {
                    action_id: action.id.clone(),
                    label: action.label.clone(),
                    shortcut_label: shortcut.display(),
                    enabled: self.is_active(action),
                    disabled_reason: self.inactive_reason(action),
                });
        }
        grouped
            .into_iter()
            .map(|(category, entries)| ShortcutHelpSectionProjection { category, entries })
            .collect()
    }
}

/// Projection for keymap binding consumers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeymapBindingProjection {
    /// Stable action ID.
    pub action_id: String,
    /// Action label.
    pub label: String,
    /// Shortcut scope.
    pub scope: String,
    /// Shortcut key.
    pub key: String,
    /// Shortcut modifiers.
    pub modifiers: Vec<String>,
}

/// Projection for leader-key menu consumers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaderEntryProjection {
    /// Stable action ID.
    pub action_id: String,
    /// Action label.
    pub label: String,
    /// User-facing shortcut label.
    pub shortcut_label: String,
    /// Shortcut scope.
    pub scope: String,
}

/// Projection for command palette consumers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandPaletteItemProjection {
    /// Stable action ID.
    pub action_id: String,
    /// Action label.
    pub label: String,
    /// Optional action description.
    pub description: Option<String>,
    /// Action category.
    pub category: String,
    /// Optional user-facing shortcut label.
    pub shortcut_label: Option<String>,
    /// Whether the item can be activated.
    pub enabled: bool,
    /// Disabled reason when the item cannot be activated.
    pub disabled_reason: Option<String>,
}

/// Projection for menu consumers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItemProjection {
    /// Stable action ID.
    pub action_id: String,
    /// Action label.
    pub label: String,
    /// Action category.
    pub category: String,
    /// Optional user-facing shortcut label.
    pub shortcut_label: Option<String>,
    /// Whether the item can be activated.
    pub enabled: bool,
    /// Disabled reason when the item cannot be activated.
    pub disabled_reason: Option<String>,
}

/// Projection for toolbar consumers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolbarItemProjection {
    /// Stable action ID.
    pub action_id: String,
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
    pub action_id: String,
    /// Action label.
    pub label: String,
    /// User-facing shortcut label.
    pub shortcut_label: String,
    /// Whether the shortcut can currently be activated.
    pub enabled: bool,
    /// Disabled reason when the shortcut cannot be activated.
    pub disabled_reason: Option<String>,
}

/// Builds a deterministic action registry snapshot.
#[must_use]
pub fn build_registry(actions: Vec<ActionDescriptor>) -> ActionRegistryBuild {
    let action_count = actions.len();
    let duplicate_ids = duplicate_ids(&actions);
    let mut issues = Vec::with_capacity(action_count);
    let mut valid_actions = Vec::with_capacity(action_count);
    debug_assert!(issues.capacity() >= action_count);
    debug_assert!(valid_actions.capacity() >= action_count);

    for action in actions {
        let mut action_issues = validate_descriptor(&action);
        if duplicate_ids.contains(&action.id) {
            action_issues.push(ActionRegistryIssue::field_issue(
                ActionRegistryIssueCode::DuplicateId,
                action.id.clone(),
                FIELD_ID,
                "duplicate action id",
            ));
        }
        if action_issues.is_empty() {
            valid_actions.push(action);
        } else {
            issues.extend(action_issues);
        }
    }

    valid_actions.sort_by(|left, right| {
        left.category
            .cmp(&right.category)
            .then_with(|| left.label.cmp(&right.label))
            .then_with(|| left.id.cmp(&right.id))
    });

    debug_assert!(valid_actions.len() <= action_count);
    debug_assert!(issues.len() <= issues.capacity());

    let (shortcut_issues, blocked_reasons) = shortcut_conflicts(&valid_actions);
    issues.extend(shortcut_issues);
    issues.sort_by(|left, right| {
        left.code
            .cmp(&right.code)
            .then_with(|| left.action_ids.cmp(&right.action_ids))
            .then_with(|| left.field.cmp(&right.field))
            .then_with(|| left.message.cmp(&right.message))
    });

    ActionRegistryBuild {
        snapshot: ActionRegistrySnapshot {
            actions: valid_actions,
            blocked_reasons,
        },
        issues,
    }
}

fn duplicate_ids(actions: &[ActionDescriptor]) -> std::collections::BTreeSet<String> {
    let mut seen = std::collections::BTreeSet::new();
    let mut duplicates = std::collections::BTreeSet::new();
    for action in actions {
        let id = action.id.trim().to_string();
        if id.is_empty() {
            continue;
        }
        if !seen.insert(id.clone()) {
            duplicates.insert(id);
        }
    }
    duplicates
}

fn validate_descriptor(action: &ActionDescriptor) -> Vec<ActionRegistryIssue> {
    debug_assert!(action.id.trim().len() <= action.id.len());
    debug_assert!(action.label.trim().len() <= action.label.len());
    let mut issues = Vec::new();
    push_if_empty(
        &mut issues,
        action.id.trim(),
        ActionRegistryIssue::field_issue(
            ActionRegistryIssueCode::EmptyId,
            action.id.clone(),
            FIELD_ID,
            "action id must not be empty",
        ),
    );
    push_if_empty(
        &mut issues,
        action.label.trim(),
        ActionRegistryIssue::field_issue(
            ActionRegistryIssueCode::EmptyLabel,
            action.id.clone(),
            FIELD_LABEL,
            "action label must not be empty",
        ),
    );
    push_if_empty(
        &mut issues,
        action.category.trim(),
        ActionRegistryIssue::field_issue(
            ActionRegistryIssueCode::EmptyCategory,
            action.id.clone(),
            FIELD_CATEGORY,
            "action category must not be empty",
        ),
    );
    push_if_empty(
        &mut issues,
        action.source.name.trim(),
        ActionRegistryIssue::field_issue(
            ActionRegistryIssueCode::EmptySource,
            action.id.clone(),
            FIELD_SOURCE,
            "action source must not be empty",
        ),
    );
    if let Some(shortcut) = &action.shortcut {
        issues.extend(validate_shortcut(action, shortcut));
    }
    issues
}

fn validate_shortcut(
    action: &ActionDescriptor,
    shortcut: &ActionShortcut,
) -> Vec<ActionRegistryIssue> {
    let issue_bound = shortcut.modifiers.len().saturating_add(2);
    let mut issues = Vec::with_capacity(issue_bound);
    debug_assert!(issues.capacity() >= issue_bound);
    debug_assert!(shortcut.modifiers.len() <= issue_bound);
    push_if_empty(
        &mut issues,
        shortcut.scope.trim(),
        ActionRegistryIssue::field_issue(
            ActionRegistryIssueCode::EmptyShortcutScope,
            action.id.clone(),
            FIELD_SHORTCUT_SCOPE,
            "shortcut scope must not be empty",
        ),
    );
    push_if_empty(
        &mut issues,
        shortcut.key.trim(),
        ActionRegistryIssue::field_issue(
            ActionRegistryIssueCode::EmptyShortcutKey,
            action.id.clone(),
            FIELD_SHORTCUT_KEY,
            "shortcut key must not be empty",
        ),
    );
    for modifier in &shortcut.modifiers {
        push_if_empty(
            &mut issues,
            modifier.trim(),
            ActionRegistryIssue::field_issue(
                ActionRegistryIssueCode::EmptyShortcutModifier,
                action.id.clone(),
                FIELD_SHORTCUT_MODIFIER,
                "shortcut modifier must not be empty",
            ),
        );
    }
    issues
}

fn push_if_empty(
    issues: &mut impl Extend<ActionRegistryIssue>,
    value: &str,
    issue: ActionRegistryIssue,
) {
    if value.is_empty() {
        issues.extend(std::iter::once(issue));
    }
}

fn shortcut_conflicts(
    actions: &[ActionDescriptor],
) -> (
    Vec<ActionRegistryIssue>,
    std::collections::BTreeMap<String, String>,
) {
    let mut by_shortcut: std::collections::BTreeMap<ShortcutConflictKey, Vec<String>> =
        std::collections::BTreeMap::new();
    for action in actions {
        if !action.enablement.is_enabled() {
            continue;
        }
        let Some(shortcut) = &action.shortcut else {
            continue;
        };
        by_shortcut
            .entry(shortcut.canonical_key())
            .or_default()
            .push(action.id.clone());
    }

    debug_assert!(by_shortcut.len() <= actions.len());
    debug_assert!(
        by_shortcut
            .values()
            .all(|action_ids| !action_ids.is_empty())
    );

    let conflicts: Vec<(ShortcutConflictKey, Vec<String>)> = by_shortcut
        .into_iter()
        .filter(|(_shortcut, action_ids)| action_ids.len() > 1)
        .collect();
    let blocked = conflicts
        .iter()
        .flat_map(|(_shortcut, action_ids)| action_ids.iter())
        .map(|action_id| (action_id.clone(), BLOCKED_CONFLICT_REASON.to_string()))
        .collect::<std::collections::BTreeMap<_, _>>();
    let mut issues = Vec::with_capacity(conflicts.len());
    debug_assert!(issues.capacity() >= conflicts.len());
    debug_assert!(blocked.len() >= conflicts.len());
    for (shortcut, action_ids) in conflicts {
        issues.push(ActionRegistryIssue::multi_action_issue(
            ActionRegistryIssueCode::ShortcutConflict,
            action_ids,
            format!(
                "shortcut conflict in scope `{}` for `{}`",
                shortcut.scope, shortcut.key
            ),
        ));
    }
    (issues, blocked)
}

fn shortcut_label(modifiers: &[String], key: &str) -> String {
    let mut parts = modifiers.to_vec();
    parts.push(key.to_string());
    parts.join(DISPLAY_SEPARATOR)
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct ShortcutConflictKey {
    scope: String,
    key: String,
    modifiers: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAVE_ID: &str = "file.save";
    const OPEN_ID: &str = "file.open";
    const QUIT_ID: &str = "app.quit";
    const SOURCE_NAME: &str = "builtin";
    const FILE_CATEGORY: &str = "file";
    const APP_CATEGORY: &str = "app";
    const SAVE_KEY: &str = "s";
    const OPEN_KEY: &str = "o";
    const CTRL_MODIFIER: &str = "Ctrl";
    const DISABLED_REASON: &str = "workspace is read-only";

    fn source() -> ActionSource {
        ActionSource::new(SOURCE_NAME).with_kind("core")
    }

    fn save_action() -> ActionDescriptor {
        ActionDescriptor::new(SAVE_ID, "Save", source())
            .with_description("Save the current file")
            .with_category(FILE_CATEGORY)
            .with_icon("save")
            .with_shortcut(ActionShortcut::global(
                SAVE_KEY,
                vec![CTRL_MODIFIER.to_string()],
            ))
    }

    fn open_action() -> ActionDescriptor {
        ActionDescriptor::new(OPEN_ID, "Open", source())
            .with_category(FILE_CATEGORY)
            .with_shortcut(ActionShortcut::global(
                OPEN_KEY,
                vec![CTRL_MODIFIER.to_string()],
            ))
    }

    fn quit_action() -> ActionDescriptor {
        ActionDescriptor::new(QUIT_ID, "Quit", source())
            .with_category(APP_CATEGORY)
            .with_enablement(ActionEnablement::Disabled {
                reason: DISABLED_REASON.to_string(),
            })
    }

    #[test]
    fn registry_snapshot_preserves_valid_metadata() {
        let build = build_registry(vec![save_action(), quit_action()]);
        assert!(build.is_valid(), "issues: {:?}", build.issues);
        let save = build.snapshot.action(SAVE_ID).unwrap();
        assert_eq!(save.label, "Save");
        assert_eq!(save.description.as_deref(), Some("Save the current file"));
        assert_eq!(save.icon.as_deref(), Some("save"));
        assert_eq!(save.category, FILE_CATEGORY);
        assert_eq!(save.source.name, SOURCE_NAME);
        assert_eq!(save.source.kind.as_deref(), Some("core"));
        assert_eq!(
            save.shortcut.as_ref().map(ActionShortcut::display),
            Some("Ctrl+s".to_string())
        );
        let quit = build.snapshot.action(QUIT_ID).unwrap();
        assert_eq!(quit.enablement.disabled_reason(), Some(DISABLED_REASON));
    }

    #[test]
    fn projections_keep_order_and_enablement() {
        let build = build_registry(vec![save_action(), quit_action(), open_action()]);
        assert!(build.is_valid(), "issues: {:?}", build.issues);
        let palette_items = build.snapshot.command_palette_items();
        assert_eq!(palette_items[0].action_id, QUIT_ID);
        assert!(!palette_items[0].enabled);
        assert_eq!(
            palette_items[0].disabled_reason.as_deref(),
            Some(DISABLED_REASON)
        );
        assert_eq!(palette_items[1].action_id, OPEN_ID);
        assert!(palette_items[1].enabled);
        assert_eq!(palette_items[2].action_id, SAVE_ID);
        let bindings = build.snapshot.keymap_bindings();
        assert_eq!(bindings.len(), 2);
        assert!(bindings.iter().any(|binding| binding.action_id == SAVE_ID));
        assert!(bindings.iter().all(|binding| binding.action_id != QUIT_ID));
        let help = build.snapshot.shortcut_help_sections();
        assert_eq!(help.len(), 1);
        assert_eq!(help[0].category, FILE_CATEGORY);
        assert_eq!(help[0].entries.len(), 2);
    }

    #[test]
    fn duplicate_ids_are_reported_and_omitted() {
        let duplicate = ActionDescriptor::new(SAVE_ID, "Save Copy", source());
        let build = build_registry(vec![save_action(), duplicate]);
        assert!(!build.is_valid());
        assert!(
            build
                .issues
                .iter()
                .any(|issue| issue.code == ActionRegistryIssueCode::DuplicateId)
        );
        assert!(build.snapshot.action(SAVE_ID).is_none());
    }

    #[test]
    fn malformed_descriptor_reports_field_diagnostics() {
        let malformed = ActionDescriptor::new("", "", ActionSource::new(""))
            .with_category("")
            .with_shortcut(ActionShortcut::new("", "", vec![String::new()]));
        let build = build_registry(vec![malformed]);
        assert!(!build.is_valid());
        let codes = build
            .issues
            .iter()
            .map(|issue| issue.code)
            .collect::<std::collections::BTreeSet<_>>();
        assert!(codes.contains(&ActionRegistryIssueCode::EmptyId));
        assert!(codes.contains(&ActionRegistryIssueCode::EmptyLabel));
        assert!(codes.contains(&ActionRegistryIssueCode::EmptyCategory));
        assert!(codes.contains(&ActionRegistryIssueCode::EmptySource));
        assert!(codes.contains(&ActionRegistryIssueCode::EmptyShortcutScope));
        assert!(codes.contains(&ActionRegistryIssueCode::EmptyShortcutKey));
        assert!(codes.contains(&ActionRegistryIssueCode::EmptyShortcutModifier));
        assert!(build.snapshot.actions().is_empty());
    }

    #[test]
    fn conflicting_shortcuts_fail_closed() {
        let open_conflict = ActionDescriptor::new(OPEN_ID, "Open", source())
            .with_category(FILE_CATEGORY)
            .with_shortcut(ActionShortcut::global(
                SAVE_KEY,
                vec![CTRL_MODIFIER.to_string()],
            ));
        let build = build_registry(vec![save_action(), open_conflict]);
        assert!(!build.is_valid());
        assert!(
            build
                .issues
                .iter()
                .any(|issue| issue.code == ActionRegistryIssueCode::ShortcutConflict)
        );
        assert!(build.snapshot.keymap_bindings().is_empty());
        let menu_items = build.snapshot.menu_items();
        assert!(menu_items.iter().all(|item| !item.enabled));
        assert!(
            menu_items
                .iter()
                .all(|item| item.disabled_reason.as_deref() == Some(BLOCKED_CONFLICT_REASON))
        );
    }

    #[test]
    fn disabled_action_does_not_conflict_with_enabled_shortcut() {
        let disabled_conflict = ActionDescriptor::new(OPEN_ID, "Open", source())
            .with_category(FILE_CATEGORY)
            .with_shortcut(ActionShortcut::global(
                SAVE_KEY,
                vec![CTRL_MODIFIER.to_string()],
            ))
            .with_enablement(ActionEnablement::Disabled {
                reason: DISABLED_REASON.to_string(),
            });
        let build = build_registry(vec![save_action(), disabled_conflict]);
        assert!(build.is_valid(), "issues: {:?}", build.issues);
        let bindings = build.snapshot.keymap_bindings();
        assert_eq!(bindings.len(), 1);
        assert_eq!(bindings[0].action_id, SAVE_ID);
        let disabled_item = build
            .snapshot
            .command_palette_items()
            .into_iter()
            .find(|item| item.action_id == OPEN_ID)
            .unwrap();
        assert!(!disabled_item.enabled);
        assert_eq!(
            disabled_item.disabled_reason.as_deref(),
            Some(DISABLED_REASON)
        );
    }
}
