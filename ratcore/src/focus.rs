//! Renderer-neutral focus graph and accessibility metadata.
//!
//! The graph stores focus scopes, focusable nodes, semantic roles, labels,
//! disabled/hidden state, shortcut hints, modal traps, and announcements.
//! Renderer adapters can map the same transition into web ARIA/live-region
//! output or terminal status/focus styling without changing widget logic.
//!
//! # Example
//!
//! ```
//! use ratcore::focus::{FocusGraph, FocusNode, FocusRole, FocusScope};
//!
//! let graph = FocusGraph::new()
//!     .with_scope(FocusScope::root("root", "Application"))
//!     .with_node(FocusNode::new("save", "root", FocusRole::Button, "Save"))
//!     .activate_first().unwrap();
//! assert_eq!(graph.active_id(), Some("save"));
//! assert_eq!(graph.tui_projection().unwrap().status_text, "Button: Save");
//! ```

const ROOT_SCOPE_ID: &str = "root";
const ROLE_BUTTON: &str = "Button";
const ROLE_MENU_ITEM: &str = "Menu item";
const ROLE_DIALOG: &str = "Dialog";
const ROLE_LIST_ITEM: &str = "List item";
const ROLE_TABLE_CELL: &str = "Table cell";
const ROLE_TREE_ITEM: &str = "Tree item";
const ROLE_FORM_FIELD: &str = "Form field";
const ROLE_PANEL: &str = "Panel";
const STYLE_FOCUSED: &str = "focused";
const STATUS_SEPARATOR: &str = ": ";

/// Semantic focus role.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum FocusRole {
    /// Button or command control.
    Button,
    /// Menu item.
    MenuItem,
    /// Dialog container or dialog action.
    Dialog,
    /// List row or option.
    ListItem,
    /// Table cell or row.
    TableCell,
    /// Tree item.
    TreeItem,
    /// Form field.
    FormField,
    /// Panel or region.
    Panel,
    /// Application-specific role.
    Custom(String),
}

impl FocusRole {
    /// Returns a human-readable role label.
    #[must_use]
    pub fn label(&self) -> &str {
        match self {
            Self::Button => ROLE_BUTTON,
            Self::MenuItem => ROLE_MENU_ITEM,
            Self::Dialog => ROLE_DIALOG,
            Self::ListItem => ROLE_LIST_ITEM,
            Self::TableCell => ROLE_TABLE_CELL,
            Self::TreeItem => ROLE_TREE_ITEM,
            Self::FormField => ROLE_FORM_FIELD,
            Self::Panel => ROLE_PANEL,
            Self::Custom(label) => label.as_str(),
        }
    }
}

/// High-level widget family exposing shared focus metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FocusWidgetKind {
    /// Command palette result or input item.
    CommandPalette,
    /// Leader-key overlay item.
    LeaderKey,
    /// Chrome menu item.
    ChromeMenu,
    /// Dialog action or body control.
    Dialog,
    /// Table row/cell.
    Table,
    /// Tree row.
    Tree,
    /// Form field.
    Form,
}

impl FocusWidgetKind {
    /// Returns the default role for the widget kind.
    #[must_use]
    pub fn default_role(self) -> FocusRole {
        match self {
            Self::CommandPalette | Self::LeaderKey | Self::ChromeMenu => FocusRole::MenuItem,
            Self::Dialog => FocusRole::Dialog,
            Self::Table => FocusRole::TableCell,
            Self::Tree => FocusRole::TreeItem,
            Self::Form => FocusRole::FormField,
        }
    }
}

/// Focus scope such as an app root, panel, menu, or modal dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusScope {
    /// Stable scope ID.
    pub id: String,
    /// Optional parent scope ID.
    pub parent: Option<String>,
    /// Scope label for announcements.
    pub label: String,
    /// Whether focus is trapped inside this scope while active.
    pub modal: bool,
    /// Whether descendants use roving focus semantics.
    pub roving: bool,
}

impl FocusScope {
    /// Creates a root scope.
    #[must_use]
    pub fn root(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            parent: None,
            label: label.into(),
            modal: false,
            roving: false,
        }
    }

    /// Creates a child scope.
    #[must_use]
    pub fn child(
        id: impl Into<String>,
        parent: impl Into<String>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            parent: Some(parent.into()),
            label: label.into(),
            modal: false,
            roving: false,
        }
    }

    /// Marks the scope as modal.
    #[must_use]
    pub fn modal(mut self) -> Self {
        self.modal = true;
        self
    }

    /// Marks the scope as a roving-focus scope.
    #[must_use]
    pub fn roving(mut self) -> Self {
        self.roving = true;
        self
    }
}

/// Focusable node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusNode {
    /// Stable node ID.
    pub id: String,
    /// Owning scope ID.
    pub scope: String,
    /// Semantic role.
    pub role: FocusRole,
    /// Accessible label.
    pub label: String,
    /// Optional shortcut hints.
    pub shortcuts: Vec<String>,
    /// Whether the node cannot be activated.
    pub disabled: bool,
    /// Whether the node is hidden from traversal.
    pub hidden: bool,
}

impl FocusNode {
    /// Creates a focus node.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        scope: impl Into<String>,
        role: FocusRole,
        label: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            scope: scope.into(),
            role,
            label: label.into(),
            shortcuts: Vec::new(),
            disabled: false,
            hidden: false,
        }
    }

    /// Creates a node for a known widget family.
    #[must_use]
    pub fn for_widget(
        kind: FocusWidgetKind,
        id: impl Into<String>,
        scope: impl Into<String>,
        label: impl Into<String>,
    ) -> Self {
        Self::new(id, scope, kind.default_role(), label)
    }

    /// Adds shortcut hints.
    #[must_use]
    pub fn with_shortcuts(mut self, shortcuts: Vec<String>) -> Self {
        self.shortcuts = shortcuts;
        self
    }

    /// Marks the node disabled.
    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    /// Marks the node hidden.
    #[must_use]
    pub fn hidden(mut self) -> Self {
        self.hidden = true;
        self
    }

    fn eligible(&self) -> bool {
        !self.disabled && !self.hidden
    }
}

/// Focus graph validation or traversal error code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusErrorCode {
    /// A referenced scope does not exist.
    UnknownScope,
    /// A referenced node does not exist.
    UnknownNode,
    /// A node has an empty label.
    MissingLabel,
    /// The active node is disabled.
    ActiveDisabled,
    /// The active node is hidden.
    ActiveHidden,
    /// No eligible focus target exists.
    NoEligibleTarget,
    /// A requested focus target is outside the active modal scope.
    ModalEscape,
}

/// Deterministic focus error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusError {
    /// Stable error code.
    pub code: FocusErrorCode,
    /// Related ID when available.
    pub id: Option<String>,
    /// Human-readable diagnostic.
    pub message: String,
}

impl FocusError {
    fn new(code: FocusErrorCode, id: Option<String>, message: impl Into<String>) -> Self {
        Self {
            code,
            id,
            message: message.into(),
        }
    }
}

/// Result of a focus transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FocusTransition {
    /// Previously active node ID.
    pub previous: Option<String>,
    /// Newly active node ID.
    pub active: Option<String>,
    /// Announcement text for status/live-region adapters.
    pub announcement: Option<String>,
}

/// Pure focus graph.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FocusGraph {
    scopes: std::collections::BTreeMap<String, FocusScope>,
    nodes: std::collections::BTreeMap<String, FocusNode>,
    order: Vec<String>,
    active: Option<String>,
    modal_scope: Option<String>,
    restore_stack: Vec<String>,
}

impl FocusGraph {
    /// Creates an empty graph.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds or replaces a scope.
    #[must_use]
    pub fn with_scope(mut self, scope: FocusScope) -> Self {
        self.scopes.insert(scope.id.clone(), scope);
        self
    }

    /// Adds or replaces a focus node.
    #[must_use]
    pub fn with_node(mut self, node: FocusNode) -> Self {
        if !self.order.iter().any(|id| id == &node.id) {
            self.order.push(node.id.clone());
        }
        self.nodes.insert(node.id.clone(), node);
        self
    }

    /// Returns the active node ID.
    #[must_use]
    pub fn active_id(&self) -> Option<&str> {
        self.active.as_deref()
    }

    /// Returns the active modal scope ID.
    #[must_use]
    pub fn modal_scope(&self) -> Option<&str> {
        self.modal_scope.as_deref()
    }

    /// Returns a node by ID.
    #[must_use]
    pub fn node(&self, id: &str) -> Option<&FocusNode> {
        self.nodes.get(id)
    }

    /// Returns a scope by ID.
    #[must_use]
    pub fn scope(&self, id: &str) -> Option<&FocusScope> {
        self.scopes.get(id)
    }

    /// Validates the graph shape and active node.
    ///
    /// # Errors
    ///
    /// Returns [`FocusError`] for unknown scopes, missing labels, disabled active
    /// nodes, hidden active nodes, and modal-scope inconsistencies.
    pub fn validate(&self) -> Result<(), FocusError> {
        for node in self.nodes.values() {
            if !self.scopes.contains_key(&node.scope) {
                return Err(FocusError::new(
                    FocusErrorCode::UnknownScope,
                    Some(node.scope.clone()),
                    "node references unknown focus scope",
                ));
            }
            if node.label.trim().is_empty() {
                return Err(FocusError::new(
                    FocusErrorCode::MissingLabel,
                    Some(node.id.clone()),
                    "focus node label must not be empty",
                ));
            }
        }
        if let Some(active_id) = &self.active {
            let active = self.nodes.get(active_id).ok_or_else(|| {
                FocusError::new(
                    FocusErrorCode::UnknownNode,
                    Some(active_id.clone()),
                    "active focus node is missing",
                )
            })?;
            if active.disabled {
                return Err(FocusError::new(
                    FocusErrorCode::ActiveDisabled,
                    Some(active_id.clone()),
                    "active focus node is disabled",
                ));
            }
            if active.hidden {
                return Err(FocusError::new(
                    FocusErrorCode::ActiveHidden,
                    Some(active_id.clone()),
                    "active focus node is hidden",
                ));
            }
        }
        if let Some(scope_id) = &self.modal_scope
            && !self.scopes.contains_key(scope_id)
        {
            return Err(FocusError::new(
                FocusErrorCode::UnknownScope,
                Some(scope_id.clone()),
                "modal focus scope is missing",
            ));
        }
        Ok(())
    }

    /// Activates the first eligible node in the current traversal scope.
    ///
    /// # Errors
    ///
    /// Returns [`FocusError::NoEligibleTarget`] when no eligible node exists, or
    /// another validation error when the graph is invalid.
    pub fn activate_first(mut self) -> Result<Self, FocusError> {
        self.validate()?;
        let target = self.eligible_ids().into_iter().next().ok_or_else(|| {
            FocusError::new(
                FocusErrorCode::NoEligibleTarget,
                None,
                "no eligible focus target",
            )
        })?;
        self.active = Some(target);
        Ok(self)
    }

    /// Moves to the next eligible node.
    ///
    /// # Errors
    ///
    /// Returns [`FocusError::NoEligibleTarget`] when traversal scope has no
    /// eligible nodes, or another validation error when the graph is invalid.
    pub fn move_next(mut self) -> Result<(Self, FocusTransition), FocusError> {
        self.move_by(Direction::Next)
    }

    /// Moves to the previous eligible node.
    ///
    /// # Errors
    ///
    /// Returns [`FocusError::NoEligibleTarget`] when traversal scope has no
    /// eligible nodes, or another validation error when the graph is invalid.
    pub fn move_previous(mut self) -> Result<(Self, FocusTransition), FocusError> {
        self.move_by(Direction::Previous)
    }

    /// Focuses a specific node if it is eligible and inside any active modal trap.
    ///
    /// # Errors
    ///
    /// Returns [`FocusError`] when the target is missing, disabled, hidden, or
    /// outside the active modal scope.
    pub fn focus_node(mut self, id: &str) -> Result<(Self, FocusTransition), FocusError> {
        self.validate()?;
        let target = self.nodes.get(id).ok_or_else(|| {
            FocusError::new(
                FocusErrorCode::UnknownNode,
                Some(id.to_string()),
                "focus target is missing",
            )
        })?;
        if !target.eligible() {
            return Err(FocusError::new(
                FocusErrorCode::NoEligibleTarget,
                Some(id.to_string()),
                "focus target is disabled or hidden",
            ));
        }
        if !self.node_allowed_by_modal(target) {
            return Err(FocusError::new(
                FocusErrorCode::ModalEscape,
                Some(id.to_string()),
                "focus target is outside active modal scope",
            ));
        }
        let previous = self.active.clone();
        self.active = Some(id.to_string());
        let transition = self.transition(previous);
        Ok((self, transition))
    }

    /// Enters a modal scope and focuses the first eligible node inside it.
    ///
    /// # Errors
    ///
    /// Returns [`FocusError`] when the scope is missing or has no eligible target.
    pub fn enter_modal(mut self, scope_id: &str) -> Result<(Self, FocusTransition), FocusError> {
        self.validate()?;
        if !self.scopes.contains_key(scope_id) {
            return Err(FocusError::new(
                FocusErrorCode::UnknownScope,
                Some(scope_id.to_string()),
                "modal scope is missing",
            ));
        }
        if let Some(active) = &self.active {
            self.restore_stack.push(active.clone());
        }
        self.modal_scope = Some(scope_id.to_string());
        let previous = self.active.clone();
        let target = self.eligible_ids().into_iter().next().ok_or_else(|| {
            FocusError::new(
                FocusErrorCode::NoEligibleTarget,
                Some(scope_id.to_string()),
                "modal scope has no eligible focus target",
            )
        })?;
        self.active = Some(target);
        let transition = self.transition(previous);
        Ok((self, transition))
    }

    /// Leaves the active modal scope and restores prior focus when possible.
    ///
    /// # Errors
    ///
    /// Returns [`FocusError::NoEligibleTarget`] when no restore target and no
    /// fallback eligible node exist.
    pub fn leave_modal(mut self) -> Result<(Self, FocusTransition), FocusError> {
        self.modal_scope = None;
        let previous = self.active.clone();
        let restore = self.restore_stack.pop();
        let target = restore
            .filter(|id| self.nodes.get(id).is_some_and(FocusNode::eligible))
            .or_else(|| self.eligible_ids().into_iter().next())
            .ok_or_else(|| {
                FocusError::new(
                    FocusErrorCode::NoEligibleTarget,
                    None,
                    "no restore focus target",
                )
            })?;
        self.active = Some(target);
        let transition = self.transition(previous);
        Ok((self, transition))
    }

    /// Returns the active node as Meteorite/web accessibility metadata.
    ///
    /// # Errors
    ///
    /// Returns [`FocusError`] when the graph is invalid or has no active node.
    pub fn aria_projection(&self) -> Result<AriaProjection, FocusError> {
        let node = self.active_node()?;
        Ok(AriaProjection {
            active_id: node.id.clone(),
            role: node.role.label().to_string(),
            label: node.label.clone(),
            aria_disabled: node.disabled,
            aria_hidden: node.hidden,
            live_region: Self::announcement_for(node),
        })
    }

    /// Returns the active node as Subwayrat/TUI focus metadata.
    ///
    /// # Errors
    ///
    /// Returns [`FocusError`] when the graph is invalid or has no active node.
    pub fn tui_projection(&self) -> Result<TuiFocusProjection, FocusError> {
        let node = self.active_node()?;
        Ok(TuiFocusProjection {
            active_id: node.id.clone(),
            label: node.label.clone(),
            style_state: STYLE_FOCUSED.to_string(),
            status_text: Self::announcement_for(node),
            shortcuts: node.shortcuts.clone(),
        })
    }

    fn active_node(&self) -> Result<&FocusNode, FocusError> {
        self.validate()?;
        let active_id = self.active.as_ref().ok_or_else(|| {
            FocusError::new(
                FocusErrorCode::NoEligibleTarget,
                None,
                "no active focus node",
            )
        })?;
        self.nodes.get(active_id).ok_or_else(|| {
            FocusError::new(
                FocusErrorCode::UnknownNode,
                Some(active_id.clone()),
                "active focus node is missing",
            )
        })
    }

    fn move_by(&mut self, direction: Direction) -> Result<(Self, FocusTransition), FocusError> {
        self.validate()?;
        let eligible = self.eligible_ids();
        if eligible.is_empty() {
            return Err(FocusError::new(
                FocusErrorCode::NoEligibleTarget,
                None,
                "no eligible focus target",
            ));
        }
        let previous = self.active.clone();
        let current_index = previous
            .as_ref()
            .and_then(|id| eligible.iter().position(|candidate| candidate == id));
        let next_index = next_index(current_index, eligible.len(), direction);
        self.active = Some(eligible[next_index].clone());
        let transition = self.transition(previous);
        Ok((self.clone(), transition))
    }

    fn transition(&self, previous: Option<String>) -> FocusTransition {
        FocusTransition {
            previous,
            active: self.active.clone(),
            announcement: self
                .active
                .as_ref()
                .and_then(|id| self.nodes.get(id))
                .map(Self::announcement_for),
        }
    }

    fn announcement_for(node: &FocusNode) -> String {
        format!("{}{}{}", node.role.label(), STATUS_SEPARATOR, node.label)
    }

    fn eligible_ids(&self) -> Vec<String> {
        self.order
            .iter()
            .filter_map(|id| self.nodes.get(id))
            .filter(|node| node.eligible())
            .filter(|node| self.node_allowed_by_modal(node))
            .map(|node| node.id.clone())
            .collect()
    }

    fn node_allowed_by_modal(&self, node: &FocusNode) -> bool {
        self.modal_scope
            .as_ref()
            .is_none_or(|scope_id| self.scope_contains(scope_id, &node.scope))
    }

    fn scope_contains(&self, ancestor: &str, child: &str) -> bool {
        if ancestor == child {
            return true;
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut cursor = Some(child.to_string());
        while let Some(scope_id) = cursor.as_ref() {
            if !seen.insert(scope_id.clone()) {
                return false;
            }
            let Some(scope) = self.scopes.get(scope_id) else {
                return false;
            };
            if scope.parent.as_deref() == Some(ancestor) {
                return true;
            }
            cursor.clone_from(&scope.parent);
        }
        false
    }
}

/// Meteorite/web accessibility projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AriaProjection {
    /// Active node ID.
    pub active_id: String,
    /// ARIA-like role label.
    pub role: String,
    /// Accessible label.
    pub label: String,
    /// Disabled state.
    pub aria_disabled: bool,
    /// Hidden state.
    pub aria_hidden: bool,
    /// Live-region announcement text.
    pub live_region: String,
}

/// Subwayrat/TUI focus projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TuiFocusProjection {
    /// Active node ID.
    pub active_id: String,
    /// Focus label.
    pub label: String,
    /// Renderer-neutral style state token.
    pub style_state: String,
    /// Status or announcement text.
    pub status_text: String,
    /// Shortcut hints.
    pub shortcuts: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Next,
    Previous,
}

fn next_index(current_index: Option<usize>, len: usize, direction: Direction) -> usize {
    if len == 0 {
        return 0;
    }
    let Some(index) = current_index else {
        return 0;
    };
    debug_assert!(len > 0);
    debug_assert!(len.saturating_sub(1) < len);
    match direction {
        Direction::Next => match index.saturating_add(1).checked_rem(len) {
            Some(next) => next,
            None => 0,
        },
        Direction::Previous => {
            if index == 0 {
                len.saturating_sub(1)
            } else {
                index.saturating_sub(1)
            }
        }
    }
}

/// Returns the default root scope ID used by examples and simple applications.
#[must_use]
pub fn default_root_scope_id() -> &'static str {
    ROOT_SCOPE_ID
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &str = "root";
    const DIALOG: &str = "dialog";
    const SAVE: &str = "save";
    const OPEN: &str = "open";
    const CANCEL: &str = "cancel";
    const HIDDEN: &str = "hidden";
    const MISSING_SCOPE: &str = "missing";
    const SAVE_LABEL: &str = "Save";
    const OPEN_LABEL: &str = "Open";
    const CANCEL_LABEL: &str = "Cancel";
    const CTRL_S: &str = "Ctrl+S";

    fn graph() -> FocusGraph {
        FocusGraph::new()
            .with_scope(FocusScope::root(ROOT, "Application"))
            .with_scope(FocusScope::child(DIALOG, ROOT, "Dialog").modal().roving())
            .with_node(
                FocusNode::for_widget(FocusWidgetKind::CommandPalette, SAVE, ROOT, SAVE_LABEL)
                    .with_shortcuts(vec![CTRL_S.to_string()]),
            )
            .with_node(FocusNode::new(OPEN, ROOT, FocusRole::Button, OPEN_LABEL).disabled())
            .with_node(FocusNode::new(HIDDEN, ROOT, FocusRole::Button, "Hidden").hidden())
            .with_node(FocusNode::for_widget(
                FocusWidgetKind::Dialog,
                CANCEL,
                DIALOG,
                CANCEL_LABEL,
            ))
    }

    #[test]
    fn graph_records_nested_scopes_roles_labels_and_active_focus() {
        let graph = graph().activate_first().unwrap();
        assert_eq!(graph.active_id(), Some(SAVE));
        assert_eq!(graph.scope(DIALOG).unwrap().parent.as_deref(), Some(ROOT));
        let save = graph.node(SAVE).unwrap();
        assert_eq!(save.role, FocusRole::MenuItem);
        assert_eq!(save.label, SAVE_LABEL);
        assert_eq!(save.shortcuts, vec![CTRL_S.to_string()]);
    }

    #[test]
    fn traversal_skips_disabled_and_hidden_nodes() {
        let graph = graph().activate_first().unwrap();
        let (graph, transition) = graph.move_next().unwrap();
        assert_eq!(transition.previous.as_deref(), Some(SAVE));
        assert_eq!(transition.active.as_deref(), Some(CANCEL));
        assert_eq!(graph.active_id(), Some(CANCEL));
    }

    #[test]
    fn modal_trap_keeps_focus_inside_scope_and_restores() {
        let graph = graph().activate_first().unwrap();
        let (graph, transition) = graph.enter_modal(DIALOG).unwrap();
        assert_eq!(transition.active.as_deref(), Some(CANCEL));
        assert_eq!(graph.modal_scope(), Some(DIALOG));
        assert_eq!(
            graph.clone().focus_node(SAVE).unwrap_err().code,
            FocusErrorCode::ModalEscape
        );
        let (graph, transition) = graph.leave_modal().unwrap();
        assert_eq!(transition.active.as_deref(), Some(SAVE));
        assert_eq!(graph.modal_scope(), None);
    }

    #[test]
    fn renderer_adapters_project_shared_semantics() {
        let graph = graph().activate_first().unwrap();
        let aria = graph.aria_projection().unwrap();
        assert_eq!(aria.active_id, SAVE);
        assert_eq!(aria.role, ROLE_MENU_ITEM);
        assert_eq!(aria.label, SAVE_LABEL);
        assert_eq!(aria.live_region, "Menu item: Save");
        let tui = graph.tui_projection().unwrap();
        assert_eq!(tui.active_id, SAVE);
        assert_eq!(tui.status_text, "Menu item: Save");
        assert_eq!(tui.style_state, STYLE_FOCUSED);
        assert_eq!(tui.shortcuts, vec![CTRL_S.to_string()]);
    }

    #[test]
    fn missing_label_is_rejected() {
        let graph = FocusGraph::new()
            .with_scope(FocusScope::root(ROOT, "Application"))
            .with_node(FocusNode::new(SAVE, ROOT, FocusRole::Button, ""));
        assert_eq!(
            graph.validate().unwrap_err().code,
            FocusErrorCode::MissingLabel
        );
    }

    #[test]
    fn unknown_scope_is_rejected() {
        let graph = FocusGraph::new()
            .with_scope(FocusScope::root(ROOT, "Application"))
            .with_node(FocusNode::new(
                SAVE,
                MISSING_SCOPE,
                FocusRole::Button,
                SAVE_LABEL,
            ));
        assert_eq!(
            graph.validate().unwrap_err().code,
            FocusErrorCode::UnknownScope
        );
    }

    #[test]
    fn disabled_active_node_is_rejected() {
        let mut graph = FocusGraph::new()
            .with_scope(FocusScope::root(ROOT, "Application"))
            .with_node(FocusNode::new(SAVE, ROOT, FocusRole::Button, SAVE_LABEL).disabled());
        graph.active = Some(SAVE.to_string());
        assert_eq!(
            graph.validate().unwrap_err().code,
            FocusErrorCode::ActiveDisabled
        );
    }

    #[test]
    fn hidden_active_node_is_rejected() {
        let mut graph = FocusGraph::new()
            .with_scope(FocusScope::root(ROOT, "Application"))
            .with_node(FocusNode::new(SAVE, ROOT, FocusRole::Button, SAVE_LABEL).hidden());
        graph.active = Some(SAVE.to_string());
        assert_eq!(
            graph.validate().unwrap_err().code,
            FocusErrorCode::ActiveHidden
        );
    }

    #[test]
    fn no_eligible_target_is_rejected() {
        let graph = FocusGraph::new()
            .with_scope(FocusScope::root(ROOT, "Application"))
            .with_node(FocusNode::new(OPEN, ROOT, FocusRole::Button, OPEN_LABEL).disabled());
        assert_eq!(
            graph.activate_first().unwrap_err().code,
            FocusErrorCode::NoEligibleTarget
        );
    }
}
