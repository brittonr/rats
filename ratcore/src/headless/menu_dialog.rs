//! Pure menu and dialog interaction families.
//!
//! Catalogs contain stable identities and display facts only. They contain no
//! callbacks, payloads, renderer nodes, geometry, native focus handles, clocks,
//! executors, I/O, persistence, or application authorization.

#![allow(missing_docs)]
#![allow(
    clippy::collapsible_if,
    clippy::missing_errors_doc,
    clippy::needless_lifetimes,
    clippy::needless_pass_by_value,
    clippy::result_large_err,
    clippy::struct_excessive_bools,
    clippy::unnested_or_patterns
)]

use std::collections::{HashMap, HashSet};

/// Maximum accepted menu items.
pub const MAX_MENU_ITEMS: usize = 1_024;
/// Maximum accepted menu nesting depth.
pub const MAX_MENU_DEPTH: usize = 16;
/// Maximum accepted dialog controls.
pub const MAX_DIALOG_CONTROLS: usize = 128;
/// Maximum bytes in one identity or label.
pub const MAX_OVERLAY_TEXT_BYTES: usize = 1_024;

macro_rules! string_id {
    ($name:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(String);

        impl $name {
            /// Creates a stable identity.
            #[must_use]
            pub fn new(value: impl Into<String>) -> Self {
                Self(value.into())
            }

            /// Returns identity text for adapter lookup.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }
    };
}

string_id!(MenuItemId);
string_id!(MenuActionId);
string_id!(DialogControlId);
string_id!(DialogActionId);
string_id!(FocusTargetId);

/// Atomic catalog generation.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OverlayGeneration(u64);

impl OverlayGeneration {
    /// Creates a generation.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the backing value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Common transition classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayDisposition {
    /// Accepted state or intents changed.
    Accepted,
    /// Valid message had no effect.
    Ignored,
    /// Invalid message preserved the complete previous model.
    Rejected,
}

/// Dismissal reason shared by overlay adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DismissalReason {
    /// Explicit acceptance.
    Accept,
    /// Explicit cancellation.
    Cancel,
    /// Escape input.
    Escape,
    /// Backdrop or outside-pointer input.
    Backdrop,
    /// Close-button input.
    CloseButton,
    /// Menu action activation.
    Activation,
    /// Caller-controlled close synchronization.
    External,
}

/// Ordered semantic intent. Applications execute no effect until current
/// payload, identity, capability, and authorization checks pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverlayIntent {
    /// Request renderer focus for a stable target.
    FocusRequest(FocusTargetId),
    /// Propose a menu action identity.
    MenuActivation {
        /// Catalog generation that produced the action.
        generation: OverlayGeneration,
        /// Stable item identity.
        item: MenuItemId,
        /// Caller-resolved action identity.
        action: MenuActionId,
    },
    /// Propose a dialog action identity.
    DialogActivation {
        /// Catalog generation that produced the action.
        generation: OverlayGeneration,
        /// Stable control identity.
        control: DialogControlId,
        /// Caller-resolved action identity.
        action: DialogActionId,
    },
    /// Report semantic dismissal.
    Dismissed(DismissalReason),
    /// Ask the caller to synchronize controlled open state to false.
    RequestClose(DismissalReason),
    /// Ask the renderer to return focus to the trigger.
    FocusReturn(FocusTargetId),
}

/// Deterministic validation and reducer diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverlayDiagnostic {
    /// Identity appears more than once.
    DuplicateIdentity,
    /// Action identity appears more than once.
    DuplicateAction,
    /// Parent identity is missing or is not a submenu.
    InvalidParent,
    /// Parent graph contains a cycle.
    Cycle,
    /// Sibling order is duplicated.
    InvalidOrder,
    /// Catalog exceeds item, control, text, or depth bounds.
    LimitExceeded,
    /// Replacement generation is not newer.
    StaleGeneration,
    /// Target is missing or not eligible in the current level.
    InvalidTarget,
    /// Message is invalid while the overlay is closed.
    Closed,
    /// No eligible focus target exists.
    EmptyFocus,
}

/// Logical invalidation categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayInvalidation {
    /// Open lifecycle changed.
    Open,
    /// Focus changed.
    Focus,
    /// Menu hierarchy changed.
    Hierarchy,
    /// Catalog changed.
    Catalog,
    /// Semantic projection changed.
    Semantics,
}

/// Explicit menu item kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItemKind {
    /// Leaf action resolved by the caller.
    Action(MenuActionId),
    /// Parent for child descriptors.
    Submenu,
    /// Non-focusable separator.
    Separator,
}

/// Flat validated menu descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItemDescriptor {
    /// Stable item identity.
    pub id: MenuItemId,
    /// Parent submenu identity, or root.
    pub parent: Option<MenuItemId>,
    /// Stable sibling order.
    pub order: u16,
    /// Display label. It is not action identity.
    pub label: String,
    /// Item kind.
    pub kind: MenuItemKind,
    /// Eligibility for focus and activation.
    pub enabled: bool,
}

/// Validated menu catalog input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuCatalog {
    /// Atomic generation.
    pub generation: OverlayGeneration,
    /// Flat hierarchy descriptors.
    pub items: Vec<MenuItemDescriptor>,
}

/// Menu traversal and dismissal policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuPolicy {
    /// Whether activation dismisses the menu.
    pub dismiss_on_activation: bool,
    /// Whether Escape dismisses the menu.
    pub dismiss_on_escape: bool,
    /// Whether backdrop input dismisses the menu.
    pub dismiss_on_backdrop: bool,
}

impl Default for MenuPolicy {
    fn default() -> Self {
        Self {
            dismiss_on_activation: true,
            dismiss_on_escape: true,
            dismiss_on_backdrop: true,
        }
    }
}

/// Accepted pure menu model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuModel {
    catalog: MenuCatalog,
    open: bool,
    focused: Option<MenuItemId>,
    open_path: Vec<MenuItemId>,
    trigger: Option<FocusTargetId>,
    policy: MenuPolicy,
}

impl MenuModel {
    /// Validates and creates a closed menu.
    pub fn try_new(catalog: MenuCatalog, policy: MenuPolicy) -> Result<Self, OverlayDiagnostic> {
        validate_menu_catalog(&catalog)?;
        Ok(Self {
            catalog,
            open: false,
            focused: None,
            open_path: Vec::new(),
            trigger: None,
            policy,
        })
    }

    /// Current catalog generation.
    #[must_use]
    pub const fn generation(&self) -> OverlayGeneration {
        self.catalog.generation
    }

    /// Whether the menu is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Focused stable item identity.
    #[must_use]
    pub const fn focused(&self) -> Option<&MenuItemId> {
        self.focused.as_ref()
    }

    /// Open submenu identities from root to current level.
    #[must_use]
    pub fn open_path(&self) -> &[MenuItemId] {
        &self.open_path
    }

    /// Accepted descriptors.
    #[must_use]
    pub fn items(&self) -> &[MenuItemDescriptor] {
        &self.catalog.items
    }

    /// Accepted traversal and dismissal policy.
    #[must_use]
    pub const fn policy(&self) -> MenuPolicy {
        self.policy
    }
}

/// Typed menu input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuMessage {
    /// Open and focus the first eligible root item.
    Open {
        /// Trigger that should receive focus after dismissal.
        trigger: Option<FocusTargetId>,
    },
    /// Dismiss explicitly.
    Dismiss(DismissalReason),
    /// Focus next eligible item in the current level.
    Next,
    /// Focus previous eligible item in the current level.
    Previous,
    /// Focus first eligible item in the current level.
    First,
    /// Focus last eligible item in the current level.
    Last,
    /// Focus a stable item from keyboard or program input.
    Focus(MenuItemId),
    /// Focus a stable item from a pointer hit map.
    PointerFocus(MenuItemId),
    /// Enter the focused submenu.
    EnterSubmenu,
    /// Leave the current submenu.
    LeaveSubmenu,
    /// Activate the focused item.
    Activate,
    /// Replace the catalog atomically.
    Replace(MenuCatalog),
    /// Escape input.
    Escape,
    /// Backdrop input.
    Backdrop,
}

/// Result of one menu update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuTransition {
    /// Complete accepted model.
    pub model: MenuModel,
    /// Transition classification.
    pub disposition: OverlayDisposition,
    /// Ordered semantic intents.
    pub intents: Vec<OverlayIntent>,
    /// Deterministic diagnostics.
    pub diagnostics: Vec<OverlayDiagnostic>,
    /// Logical invalidation.
    pub invalidation: Vec<OverlayInvalidation>,
}

impl MenuTransition {
    fn accepted(
        model: MenuModel,
        intents: Vec<OverlayIntent>,
        invalidation: Vec<OverlayInvalidation>,
    ) -> Self {
        Self {
            model,
            disposition: OverlayDisposition::Accepted,
            intents,
            diagnostics: Vec::new(),
            invalidation,
        }
    }
    fn ignored(model: &MenuModel) -> Self {
        Self {
            model: model.clone(),
            disposition: OverlayDisposition::Ignored,
            intents: Vec::new(),
            diagnostics: Vec::new(),
            invalidation: Vec::new(),
        }
    }
    fn rejected(model: &MenuModel, diagnostic: OverlayDiagnostic) -> Self {
        Self {
            model: model.clone(),
            disposition: OverlayDisposition::Rejected,
            intents: Vec::new(),
            diagnostics: vec![diagnostic],
            invalidation: Vec::new(),
        }
    }
}

/// Applies one pure menu message.
#[must_use]
pub fn update_menu(model: &MenuModel, message: MenuMessage) -> MenuTransition {
    match message {
        MenuMessage::Open { trigger } => open_menu(model, trigger),
        MenuMessage::Dismiss(reason) => dismiss_menu(model, reason),
        MenuMessage::Next => move_menu_focus(model, 1),
        MenuMessage::Previous => move_menu_focus(model, -1),
        MenuMessage::First => edge_menu_focus(model, false),
        MenuMessage::Last => edge_menu_focus(model, true),
        MenuMessage::Focus(id) | MenuMessage::PointerFocus(id) => direct_menu_focus(model, id),
        MenuMessage::EnterSubmenu => enter_submenu(model),
        MenuMessage::LeaveSubmenu => leave_submenu(model),
        MenuMessage::Activate => activate_menu(model),
        MenuMessage::Replace(catalog) => replace_menu(model, catalog),
        MenuMessage::Escape if model.policy.dismiss_on_escape => {
            dismiss_menu(model, DismissalReason::Escape)
        }
        MenuMessage::Backdrop if model.policy.dismiss_on_backdrop => {
            dismiss_menu(model, DismissalReason::Backdrop)
        }
        MenuMessage::Escape | MenuMessage::Backdrop => MenuTransition::ignored(model),
    }
}

fn valid_text(text: &str) -> bool {
    !text.is_empty() && text.len() <= MAX_OVERLAY_TEXT_BYTES && !text.contains('\0')
}

fn validate_menu_catalog(catalog: &MenuCatalog) -> Result<(), OverlayDiagnostic> {
    if catalog.items.len() > MAX_MENU_ITEMS {
        return Err(OverlayDiagnostic::LimitExceeded);
    }
    let mut ids = HashSet::new();
    let mut actions = HashSet::new();
    let mut orders = HashSet::new();
    for item in &catalog.items {
        if !ids.insert(item.id.clone())
            || !valid_text(item.id.as_str())
            || (!item.label.is_empty() && !valid_text(&item.label))
        {
            return Err(OverlayDiagnostic::DuplicateIdentity);
        }
        if !orders.insert((item.parent.clone(), item.order)) {
            return Err(OverlayDiagnostic::InvalidOrder);
        }
        if let MenuItemKind::Action(action) = &item.kind {
            if !valid_text(action.as_str()) || !actions.insert(action.clone()) {
                return Err(OverlayDiagnostic::DuplicateAction);
            }
        }
        if matches!(item.kind, MenuItemKind::Separator) && item.enabled {
            return Err(OverlayDiagnostic::InvalidTarget);
        }
    }
    let by_id: HashMap<_, _> = catalog.items.iter().map(|item| (&item.id, item)).collect();
    for item in &catalog.items {
        if let Some(parent) = &item.parent {
            let Some(parent_item) = by_id.get(parent) else {
                return Err(OverlayDiagnostic::InvalidParent);
            };
            if !matches!(parent_item.kind, MenuItemKind::Submenu) {
                return Err(OverlayDiagnostic::InvalidParent);
            }
        }
        let mut seen = HashSet::new();
        let mut cursor = item.parent.as_ref();
        let mut depth = 1;
        while let Some(parent) = cursor {
            if !seen.insert(parent) {
                return Err(OverlayDiagnostic::Cycle);
            }
            depth += 1;
            if depth > MAX_MENU_DEPTH {
                return Err(OverlayDiagnostic::LimitExceeded);
            }
            cursor = by_id.get(parent).and_then(|entry| entry.parent.as_ref());
        }
    }
    Ok(())
}

fn descriptor<'a>(model: &'a MenuModel, id: &MenuItemId) -> Option<&'a MenuItemDescriptor> {
    model.catalog.items.iter().find(|item| &item.id == id)
}

fn current_parent(model: &MenuModel) -> Option<&MenuItemId> {
    model.open_path.last()
}

fn level_items<'a>(model: &'a MenuModel) -> Vec<&'a MenuItemDescriptor> {
    let parent = current_parent(model);
    let mut items: Vec<_> = model
        .catalog
        .items
        .iter()
        .filter(|item| item.parent.as_ref() == parent)
        .collect();
    items.sort_by_key(|item| item.order);
    items
}

fn focusable(item: &MenuItemDescriptor) -> bool {
    item.enabled && !matches!(item.kind, MenuItemKind::Separator)
}

fn focus_intent(id: &MenuItemId) -> OverlayIntent {
    OverlayIntent::FocusRequest(FocusTargetId::new(format!("menu:{}", id.as_str())))
}

fn open_menu(model: &MenuModel, trigger: Option<FocusTargetId>) -> MenuTransition {
    let mut candidate = model.clone();
    candidate.open = true;
    candidate.open_path.clear();
    candidate.trigger = trigger;
    candidate.focused = level_items(&candidate)
        .into_iter()
        .find(|item| focusable(item))
        .map(|item| item.id.clone());
    let intents = candidate
        .focused
        .as_ref()
        .map(focus_intent)
        .into_iter()
        .collect();
    MenuTransition::accepted(
        candidate,
        intents,
        vec![
            OverlayInvalidation::Open,
            OverlayInvalidation::Focus,
            OverlayInvalidation::Semantics,
        ],
    )
}

fn dismissal_intents(
    reason: DismissalReason,
    trigger: Option<&FocusTargetId>,
) -> Vec<OverlayIntent> {
    let mut intents = vec![
        OverlayIntent::Dismissed(reason),
        OverlayIntent::RequestClose(reason),
    ];
    if let Some(trigger) = trigger {
        intents.push(OverlayIntent::FocusReturn(trigger.clone()));
    }
    intents
}

fn dismiss_menu(model: &MenuModel, reason: DismissalReason) -> MenuTransition {
    if !model.open {
        return MenuTransition::ignored(model);
    }
    let intents = dismissal_intents(reason, model.trigger.as_ref());
    let mut candidate = model.clone();
    candidate.open = false;
    candidate.focused = None;
    candidate.open_path.clear();
    MenuTransition::accepted(
        candidate,
        intents,
        vec![
            OverlayInvalidation::Open,
            OverlayInvalidation::Focus,
            OverlayInvalidation::Hierarchy,
            OverlayInvalidation::Semantics,
        ],
    )
}

fn require_open(model: &MenuModel) -> Result<(), MenuTransition> {
    if model.open {
        Ok(())
    } else {
        Err(MenuTransition::rejected(model, OverlayDiagnostic::Closed))
    }
}

fn move_menu_focus(model: &MenuModel, delta: i8) -> MenuTransition {
    if let Err(result) = require_open(model) {
        return result;
    }
    let eligible: Vec<_> = level_items(model)
        .into_iter()
        .filter(|item| focusable(item))
        .collect();
    if eligible.is_empty() {
        return MenuTransition::rejected(model, OverlayDiagnostic::EmptyFocus);
    }
    let current = model
        .focused
        .as_ref()
        .and_then(|id| eligible.iter().position(|item| &item.id == id));
    let index = match (current, delta > 0) {
        (Some(index), true) => (index + 1) % eligible.len(),
        (Some(0), false) | (None, false) => eligible.len() - 1,
        (Some(index), false) => index - 1,
        (None, true) => 0,
    };
    let next = eligible[index].id.clone();
    if model.focused.as_ref() == Some(&next) {
        return MenuTransition::ignored(model);
    }
    let mut candidate = model.clone();
    candidate.focused = Some(next.clone());
    MenuTransition::accepted(
        candidate,
        vec![focus_intent(&next)],
        vec![OverlayInvalidation::Focus, OverlayInvalidation::Semantics],
    )
}

fn edge_menu_focus(model: &MenuModel, last: bool) -> MenuTransition {
    if let Err(result) = require_open(model) {
        return result;
    }
    let eligible: Vec<_> = level_items(model)
        .into_iter()
        .filter(|item| focusable(item))
        .collect();
    let Some(item) = (if last {
        eligible.last()
    } else {
        eligible.first()
    }) else {
        return MenuTransition::rejected(model, OverlayDiagnostic::EmptyFocus);
    };
    direct_menu_focus(model, item.id.clone())
}

fn direct_menu_focus(model: &MenuModel, id: MenuItemId) -> MenuTransition {
    if let Err(result) = require_open(model) {
        return result;
    }
    if !level_items(model)
        .into_iter()
        .any(|item| item.id == id && focusable(item))
    {
        return MenuTransition::rejected(model, OverlayDiagnostic::InvalidTarget);
    }
    if model.focused.as_ref() == Some(&id) {
        return MenuTransition::ignored(model);
    }
    let mut candidate = model.clone();
    candidate.focused = Some(id.clone());
    MenuTransition::accepted(
        candidate,
        vec![focus_intent(&id)],
        vec![OverlayInvalidation::Focus, OverlayInvalidation::Semantics],
    )
}

fn enter_submenu(model: &MenuModel) -> MenuTransition {
    if let Err(result) = require_open(model) {
        return result;
    }
    let Some(focused) = model.focused.as_ref() else {
        return MenuTransition::rejected(model, OverlayDiagnostic::EmptyFocus);
    };
    let Some(item) = descriptor(model, focused) else {
        return MenuTransition::rejected(model, OverlayDiagnostic::InvalidTarget);
    };
    if !item.enabled || !matches!(item.kind, MenuItemKind::Submenu) {
        return MenuTransition::ignored(model);
    }
    let parent_id = item.id.clone();
    let mut candidate = model.clone();
    candidate.open_path.push(parent_id);
    candidate.focused = level_items(&candidate)
        .into_iter()
        .find(|child| focusable(child))
        .map(|child| child.id.clone());
    let Some(next) = candidate.focused.clone() else {
        return MenuTransition::ignored(model);
    };
    MenuTransition::accepted(
        candidate,
        vec![focus_intent(&next)],
        vec![
            OverlayInvalidation::Hierarchy,
            OverlayInvalidation::Focus,
            OverlayInvalidation::Semantics,
        ],
    )
}

fn leave_submenu(model: &MenuModel) -> MenuTransition {
    if let Err(result) = require_open(model) {
        return result;
    }
    let Some(parent) = model.open_path.last().cloned() else {
        return MenuTransition::ignored(model);
    };
    let mut candidate = model.clone();
    candidate.open_path.pop();
    candidate.focused = Some(parent.clone());
    MenuTransition::accepted(
        candidate,
        vec![focus_intent(&parent)],
        vec![
            OverlayInvalidation::Hierarchy,
            OverlayInvalidation::Focus,
            OverlayInvalidation::Semantics,
        ],
    )
}

fn activate_menu(model: &MenuModel) -> MenuTransition {
    if let Err(result) = require_open(model) {
        return result;
    }
    let Some(id) = model.focused.as_ref() else {
        return MenuTransition::rejected(model, OverlayDiagnostic::EmptyFocus);
    };
    let Some(item) = descriptor(model, id) else {
        return MenuTransition::rejected(model, OverlayDiagnostic::InvalidTarget);
    };
    if !focusable(item) {
        return MenuTransition::rejected(model, OverlayDiagnostic::InvalidTarget);
    }
    match &item.kind {
        MenuItemKind::Submenu => enter_submenu(model),
        MenuItemKind::Separator => {
            MenuTransition::rejected(model, OverlayDiagnostic::InvalidTarget)
        }
        MenuItemKind::Action(action) => {
            let mut intents = vec![OverlayIntent::MenuActivation {
                generation: model.catalog.generation,
                item: id.clone(),
                action: action.clone(),
            }];
            let mut candidate = model.clone();
            let mut invalidation = Vec::new();
            if model.policy.dismiss_on_activation {
                intents.extend(dismissal_intents(
                    DismissalReason::Activation,
                    model.trigger.as_ref(),
                ));
                candidate.open = false;
                candidate.focused = None;
                candidate.open_path.clear();
                invalidation.extend([
                    OverlayInvalidation::Open,
                    OverlayInvalidation::Focus,
                    OverlayInvalidation::Hierarchy,
                ]);
            }
            invalidation.push(OverlayInvalidation::Semantics);
            MenuTransition::accepted(candidate, intents, invalidation)
        }
    }
}

fn replace_menu(model: &MenuModel, catalog: MenuCatalog) -> MenuTransition {
    if catalog.generation <= model.catalog.generation {
        return MenuTransition::rejected(model, OverlayDiagnostic::StaleGeneration);
    }
    if let Err(diagnostic) = validate_menu_catalog(&catalog) {
        return MenuTransition::rejected(model, diagnostic);
    }
    let mut candidate = model.clone();
    candidate.catalog = catalog;
    // Keep the longest prefix of the open path that is still a chain of submenus
    // leading from the root: an entry that survives as a submenu but moved elsewhere
    // would make the path (and the focus restored by `leave_submenu`) point at items
    // the projected level does not show.
    let mut chain: Vec<MenuItemId> = Vec::new();
    for id in &model.open_path {
        let continues_chain = candidate.catalog.items.iter().any(|item| {
            &item.id == id
                && matches!(item.kind, MenuItemKind::Submenu)
                && item.parent.as_ref() == chain.last()
        });
        if !continues_chain {
            break;
        }
        chain.push(id.clone());
    }
    candidate.open_path = chain;
    if candidate.open {
        let focus_valid = candidate.focused.as_ref().is_some_and(|id| {
            level_items(&candidate)
                .into_iter()
                .any(|item| &item.id == id && focusable(item))
        });
        if !focus_valid {
            candidate.focused = level_items(&candidate)
                .into_iter()
                .find(|item| focusable(item))
                .map(|item| item.id.clone());
        }
    }
    MenuTransition::accepted(
        candidate,
        Vec::new(),
        vec![
            OverlayInvalidation::Catalog,
            OverlayInvalidation::Hierarchy,
            OverlayInvalidation::Focus,
            OverlayInvalidation::Semantics,
        ],
    )
}

/// Semantic role for one projected menu part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuSemanticRole {
    Menu,
    MenuItem,
    Separator,
    Submenu,
}

/// One current-level menu projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItemProjection {
    pub id: MenuItemId,
    pub label: String,
    pub role: MenuSemanticRole,
    pub focused: bool,
    pub enabled: bool,
    pub action: Option<MenuActionId>,
    pub parent: Option<MenuItemId>,
    pub position: usize,
    pub set_size: usize,
    pub has_popup: bool,
}

/// Immutable menu semantic projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuProjection {
    pub generation: OverlayGeneration,
    pub open: bool,
    pub role: MenuSemanticRole,
    pub focused: Option<MenuItemId>,
    pub open_path: Vec<MenuItemId>,
    pub items: Vec<MenuItemProjection>,
}

/// Projects the current level for visual and accessibility adapters.
#[must_use]
pub fn project_menu(model: &MenuModel) -> MenuProjection {
    let items = level_items(model);
    let set_size = items.len();
    MenuProjection {
        generation: model.catalog.generation,
        open: model.open,
        role: MenuSemanticRole::Menu,
        focused: model.focused.clone(),
        open_path: model.open_path.clone(),
        items: items
            .into_iter()
            .enumerate()
            .map(|(index, item)| MenuItemProjection {
                id: item.id.clone(),
                label: item.label.clone(),
                role: match item.kind {
                    MenuItemKind::Action(_) => MenuSemanticRole::MenuItem,
                    MenuItemKind::Submenu => MenuSemanticRole::Submenu,
                    MenuItemKind::Separator => MenuSemanticRole::Separator,
                },
                focused: model.focused.as_ref() == Some(&item.id),
                enabled: item.enabled,
                action: match &item.kind {
                    MenuItemKind::Action(action) => Some(action.clone()),
                    _ => None,
                },
                parent: item.parent.clone(),
                position: index + 1,
                set_size,
                has_popup: matches!(item.kind, MenuItemKind::Submenu),
            })
            .collect(),
    }
}

/// Dialog control behavior.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogControlKind {
    /// Action that optionally closes the dialog.
    Action {
        action: DialogActionId,
        closes: bool,
    },
    /// Default accept control.
    Accept(DialogActionId),
    /// Default cancel control.
    Cancel(Option<DialogActionId>),
}

/// Stable dialog control descriptor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogControlDescriptor {
    pub id: DialogControlId,
    pub order: u16,
    pub label: String,
    pub kind: DialogControlKind,
    pub enabled: bool,
}

/// Atomic dialog catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogCatalog {
    pub generation: OverlayGeneration,
    pub title: String,
    pub controls: Vec<DialogControlDescriptor>,
}

/// Controlled dismissal and modal policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DialogPolicy {
    pub modal: bool,
    pub escape_dismiss: bool,
    pub backdrop_dismiss: bool,
    pub close_button_dismiss: bool,
}

impl Default for DialogPolicy {
    fn default() -> Self {
        Self {
            modal: true,
            escape_dismiss: true,
            backdrop_dismiss: false,
            close_button_dismiss: true,
        }
    }
}

/// Accepted caller-controlled dialog interaction model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogInteractionModel {
    catalog: DialogCatalog,
    open: bool,
    focused: Option<DialogControlId>,
    trigger: Option<FocusTargetId>,
    policy: DialogPolicy,
}

impl DialogInteractionModel {
    pub fn try_new(
        catalog: DialogCatalog,
        policy: DialogPolicy,
    ) -> Result<Self, OverlayDiagnostic> {
        validate_dialog_catalog(&catalog)?;
        Ok(Self {
            catalog,
            open: false,
            focused: None,
            trigger: None,
            policy,
        })
    }
    #[must_use]
    pub const fn generation(&self) -> OverlayGeneration {
        self.catalog.generation
    }
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }
    #[must_use]
    pub const fn focused(&self) -> Option<&DialogControlId> {
        self.focused.as_ref()
    }
    #[must_use]
    pub fn controls(&self) -> &[DialogControlDescriptor] {
        &self.catalog.controls
    }
    #[must_use]
    pub const fn policy(&self) -> DialogPolicy {
        self.policy
    }
}

/// Typed dialog input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogMessage {
    SyncOpen {
        open: bool,
        trigger: Option<FocusTargetId>,
    },
    Next,
    Previous,
    First,
    Last,
    Focus(DialogControlId),
    PointerFocus(DialogControlId),
    Activate,
    Accept,
    Cancel,
    Escape,
    Backdrop,
    CloseButton,
    Replace(DialogCatalog),
}

/// Result of one dialog update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogTransition {
    pub model: DialogInteractionModel,
    pub disposition: OverlayDisposition,
    pub intents: Vec<OverlayIntent>,
    pub diagnostics: Vec<OverlayDiagnostic>,
    pub invalidation: Vec<OverlayInvalidation>,
}

impl DialogTransition {
    fn accepted(
        model: DialogInteractionModel,
        intents: Vec<OverlayIntent>,
        invalidation: Vec<OverlayInvalidation>,
    ) -> Self {
        Self {
            model,
            disposition: OverlayDisposition::Accepted,
            intents,
            diagnostics: Vec::new(),
            invalidation,
        }
    }
    fn ignored(model: &DialogInteractionModel) -> Self {
        Self {
            model: model.clone(),
            disposition: OverlayDisposition::Ignored,
            intents: Vec::new(),
            diagnostics: Vec::new(),
            invalidation: Vec::new(),
        }
    }
    fn rejected(model: &DialogInteractionModel, diagnostic: OverlayDiagnostic) -> Self {
        Self {
            model: model.clone(),
            disposition: OverlayDisposition::Rejected,
            intents: Vec::new(),
            diagnostics: vec![diagnostic],
            invalidation: Vec::new(),
        }
    }
}

/// Applies one pure dialog message.
#[must_use]
pub fn update_dialog(model: &DialogInteractionModel, message: DialogMessage) -> DialogTransition {
    match message {
        DialogMessage::SyncOpen { open, trigger } => sync_dialog_open(model, open, trigger),
        DialogMessage::Next => move_dialog_focus(model, 1),
        DialogMessage::Previous => move_dialog_focus(model, -1),
        DialogMessage::First => edge_dialog_focus(model, false),
        DialogMessage::Last => edge_dialog_focus(model, true),
        DialogMessage::Focus(id) | DialogMessage::PointerFocus(id) => {
            direct_dialog_focus(model, id)
        }
        DialogMessage::Activate => activate_dialog(model, None),
        DialogMessage::Accept => activate_dialog(model, Some(true)),
        DialogMessage::Cancel => activate_dialog(model, Some(false)),
        DialogMessage::Escape if model.policy.escape_dismiss => {
            dismiss_dialog(model, DismissalReason::Escape)
        }
        DialogMessage::Backdrop if model.policy.backdrop_dismiss => {
            dismiss_dialog(model, DismissalReason::Backdrop)
        }
        DialogMessage::CloseButton if model.policy.close_button_dismiss => {
            dismiss_dialog(model, DismissalReason::CloseButton)
        }
        DialogMessage::Escape | DialogMessage::Backdrop | DialogMessage::CloseButton => {
            DialogTransition::ignored(model)
        }
        DialogMessage::Replace(catalog) => replace_dialog(model, catalog),
    }
}

fn validate_dialog_catalog(catalog: &DialogCatalog) -> Result<(), OverlayDiagnostic> {
    if catalog.controls.len() > MAX_DIALOG_CONTROLS
        || (!catalog.title.is_empty() && !valid_text(&catalog.title))
    {
        return Err(OverlayDiagnostic::LimitExceeded);
    }
    let mut ids = HashSet::new();
    let mut actions = HashSet::new();
    let mut orders = HashSet::new();
    for control in &catalog.controls {
        if !ids.insert(control.id.clone())
            || !valid_text(control.id.as_str())
            || !valid_text(&control.label)
        {
            return Err(OverlayDiagnostic::DuplicateIdentity);
        }
        if !orders.insert(control.order) {
            return Err(OverlayDiagnostic::InvalidOrder);
        }
        let action = match &control.kind {
            DialogControlKind::Action { action, .. } | DialogControlKind::Accept(action) => {
                Some(action)
            }
            DialogControlKind::Cancel(action) => action.as_ref(),
        };
        if let Some(action) = action {
            if !valid_text(action.as_str()) || !actions.insert(action.clone()) {
                return Err(OverlayDiagnostic::DuplicateAction);
            }
        }
    }
    Ok(())
}

fn dialog_controls(model: &DialogInteractionModel) -> Vec<&DialogControlDescriptor> {
    let mut controls: Vec<_> = model.catalog.controls.iter().collect();
    controls.sort_by_key(|control| control.order);
    controls
}
fn dialog_focusable(control: &DialogControlDescriptor) -> bool {
    control.enabled
}
fn dialog_focus_intent(id: &DialogControlId) -> OverlayIntent {
    OverlayIntent::FocusRequest(FocusTargetId::new(format!("dialog:{}", id.as_str())))
}
fn require_dialog_open(model: &DialogInteractionModel) -> Result<(), DialogTransition> {
    if model.open {
        Ok(())
    } else {
        Err(DialogTransition::rejected(model, OverlayDiagnostic::Closed))
    }
}

fn sync_dialog_open(
    model: &DialogInteractionModel,
    open: bool,
    trigger: Option<FocusTargetId>,
) -> DialogTransition {
    if open == model.open && (!open || trigger == model.trigger) {
        return DialogTransition::ignored(model);
    }
    if open {
        let mut candidate = model.clone();
        candidate.open = true;
        candidate.trigger = trigger;
        candidate.focused = dialog_controls(&candidate)
            .into_iter()
            .find(|control| dialog_focusable(control))
            .map(|control| control.id.clone());
        let intents = candidate
            .focused
            .as_ref()
            .map(dialog_focus_intent)
            .into_iter()
            .collect();
        DialogTransition::accepted(
            candidate,
            intents,
            vec![
                OverlayInvalidation::Open,
                OverlayInvalidation::Focus,
                OverlayInvalidation::Semantics,
            ],
        )
    } else {
        let intents = dismissal_intents(DismissalReason::External, model.trigger.as_ref());
        let mut candidate = model.clone();
        candidate.open = false;
        candidate.focused = None;
        DialogTransition::accepted(
            candidate,
            intents,
            vec![
                OverlayInvalidation::Open,
                OverlayInvalidation::Focus,
                OverlayInvalidation::Semantics,
            ],
        )
    }
}

fn move_dialog_focus(model: &DialogInteractionModel, delta: i8) -> DialogTransition {
    if let Err(result) = require_dialog_open(model) {
        return result;
    }
    let eligible: Vec<_> = dialog_controls(model)
        .into_iter()
        .filter(|control| dialog_focusable(control))
        .collect();
    if eligible.is_empty() {
        return DialogTransition::rejected(model, OverlayDiagnostic::EmptyFocus);
    }
    let current = model
        .focused
        .as_ref()
        .and_then(|id| eligible.iter().position(|control| &control.id == id));
    let index = match (current, delta > 0) {
        (Some(index), true) => (index + 1) % eligible.len(),
        (Some(0), false) | (None, false) => eligible.len() - 1,
        (Some(index), false) => index - 1,
        (None, true) => 0,
    };
    direct_dialog_focus(model, eligible[index].id.clone())
}

fn edge_dialog_focus(model: &DialogInteractionModel, last: bool) -> DialogTransition {
    if let Err(result) = require_dialog_open(model) {
        return result;
    }
    let eligible: Vec<_> = dialog_controls(model)
        .into_iter()
        .filter(|control| dialog_focusable(control))
        .collect();
    let Some(control) = (if last {
        eligible.last()
    } else {
        eligible.first()
    }) else {
        return DialogTransition::rejected(model, OverlayDiagnostic::EmptyFocus);
    };
    direct_dialog_focus(model, control.id.clone())
}

fn direct_dialog_focus(model: &DialogInteractionModel, id: DialogControlId) -> DialogTransition {
    if let Err(result) = require_dialog_open(model) {
        return result;
    }
    if !dialog_controls(model)
        .into_iter()
        .any(|control| control.id == id && dialog_focusable(control))
    {
        return DialogTransition::rejected(model, OverlayDiagnostic::InvalidTarget);
    }
    if model.focused.as_ref() == Some(&id) {
        return DialogTransition::ignored(model);
    }
    let mut candidate = model.clone();
    candidate.focused = Some(id.clone());
    DialogTransition::accepted(
        candidate,
        vec![dialog_focus_intent(&id)],
        vec![OverlayInvalidation::Focus, OverlayInvalidation::Semantics],
    )
}

fn activate_dialog(model: &DialogInteractionModel, default: Option<bool>) -> DialogTransition {
    if let Err(result) = require_dialog_open(model) {
        return result;
    }
    let control = match default {
        Some(true) => dialog_controls(model).into_iter().find(|control| {
            control.enabled && matches!(control.kind, DialogControlKind::Accept(_))
        }),
        Some(false) => dialog_controls(model).into_iter().find(|control| {
            control.enabled && matches!(control.kind, DialogControlKind::Cancel(_))
        }),
        None => model.focused.as_ref().and_then(|id| {
            model
                .catalog
                .controls
                .iter()
                .find(|control| &control.id == id && control.enabled)
        }),
    };
    let Some(control) = control else {
        return DialogTransition::rejected(model, OverlayDiagnostic::InvalidTarget);
    };
    let (action, reason, closes) = match &control.kind {
        DialogControlKind::Action { action, closes } => {
            (Some(action.clone()), DismissalReason::Activation, *closes)
        }
        DialogControlKind::Accept(action) => (Some(action.clone()), DismissalReason::Accept, true),
        DialogControlKind::Cancel(action) => (action.clone(), DismissalReason::Cancel, true),
    };
    let mut intents = Vec::new();
    if let Some(action) = action {
        intents.push(OverlayIntent::DialogActivation {
            generation: model.catalog.generation,
            control: control.id.clone(),
            action,
        });
    }
    let mut candidate = model.clone();
    let mut invalidation = vec![OverlayInvalidation::Semantics];
    if closes {
        intents.extend(dismissal_intents(reason, model.trigger.as_ref()));
        candidate.open = false;
        candidate.focused = None;
        invalidation.extend([OverlayInvalidation::Open, OverlayInvalidation::Focus]);
    }
    DialogTransition::accepted(candidate, intents, invalidation)
}

fn dismiss_dialog(model: &DialogInteractionModel, reason: DismissalReason) -> DialogTransition {
    if !model.open {
        return DialogTransition::ignored(model);
    }
    let intents = dismissal_intents(reason, model.trigger.as_ref());
    let mut candidate = model.clone();
    candidate.open = false;
    candidate.focused = None;
    DialogTransition::accepted(
        candidate,
        intents,
        vec![
            OverlayInvalidation::Open,
            OverlayInvalidation::Focus,
            OverlayInvalidation::Semantics,
        ],
    )
}

fn replace_dialog(model: &DialogInteractionModel, catalog: DialogCatalog) -> DialogTransition {
    if catalog.generation <= model.catalog.generation {
        return DialogTransition::rejected(model, OverlayDiagnostic::StaleGeneration);
    }
    if let Err(diagnostic) = validate_dialog_catalog(&catalog) {
        return DialogTransition::rejected(model, diagnostic);
    }
    let mut candidate = model.clone();
    candidate.catalog = catalog;
    if candidate.open {
        let valid = candidate.focused.as_ref().is_some_and(|id| {
            candidate
                .catalog
                .controls
                .iter()
                .any(|control| &control.id == id && control.enabled)
        });
        if !valid {
            candidate.focused = dialog_controls(&candidate)
                .into_iter()
                .find(|control| control.enabled)
                .map(|control| control.id.clone());
        }
    }
    DialogTransition::accepted(
        candidate,
        Vec::new(),
        vec![
            OverlayInvalidation::Catalog,
            OverlayInvalidation::Focus,
            OverlayInvalidation::Semantics,
        ],
    )
}

/// One semantic dialog control projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogControlProjection {
    pub id: DialogControlId,
    pub label: String,
    pub focused: bool,
    pub enabled: bool,
    pub action: Option<DialogActionId>,
    pub position: usize,
    pub set_size: usize,
}

/// Immutable dialog semantic projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogProjection {
    pub generation: OverlayGeneration,
    pub title: String,
    pub open: bool,
    pub modal: bool,
    pub active: bool,
    pub focused: Option<DialogControlId>,
    pub controls: Vec<DialogControlProjection>,
    pub relationship: &'static str,
}

/// Projects accepted dialog facts without renderer nodes or geometry.
#[must_use]
pub fn project_dialog(model: &DialogInteractionModel) -> DialogProjection {
    let controls = dialog_controls(model);
    let set_size = controls.len();
    DialogProjection {
        generation: model.catalog.generation,
        title: model.catalog.title.clone(),
        open: model.open,
        modal: model.policy.modal,
        active: model.open,
        focused: model.focused.clone(),
        relationship: "dialog-controls",
        controls: controls
            .into_iter()
            .enumerate()
            .map(|(index, control)| DialogControlProjection {
                id: control.id.clone(),
                label: control.label.clone(),
                focused: model.focused.as_ref() == Some(&control.id),
                enabled: control.enabled,
                action: match &control.kind {
                    DialogControlKind::Action { action, .. }
                    | DialogControlKind::Accept(action) => Some(action.clone()),
                    DialogControlKind::Cancel(action) => action.clone(),
                },
                position: index + 1,
                set_size,
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu_catalog(generation: u64) -> MenuCatalog {
        MenuCatalog {
            generation: OverlayGeneration::new(generation),
            items: vec![
                MenuItemDescriptor {
                    id: MenuItemId::new("sep"),
                    parent: None,
                    order: 0,
                    label: String::new(),
                    kind: MenuItemKind::Separator,
                    enabled: false,
                },
                MenuItemDescriptor {
                    id: MenuItemId::new("disabled"),
                    parent: None,
                    order: 1,
                    label: "Disabled".into(),
                    kind: MenuItemKind::Action(MenuActionId::new("disabled-action")),
                    enabled: false,
                },
                MenuItemDescriptor {
                    id: MenuItemId::new("open"),
                    parent: None,
                    order: 2,
                    label: "Open".into(),
                    kind: MenuItemKind::Action(MenuActionId::new("open-action")),
                    enabled: true,
                },
                MenuItemDescriptor {
                    id: MenuItemId::new("more"),
                    parent: None,
                    order: 3,
                    label: "More".into(),
                    kind: MenuItemKind::Submenu,
                    enabled: true,
                },
                MenuItemDescriptor {
                    id: MenuItemId::new("child"),
                    parent: Some(MenuItemId::new("more")),
                    order: 0,
                    label: "Child".into(),
                    kind: MenuItemKind::Action(MenuActionId::new("child-action")),
                    enabled: true,
                },
            ],
        }
    }
    fn menu() -> MenuModel {
        MenuModel::try_new(menu_catalog(1), MenuPolicy::default()).unwrap()
    }
    fn dialog_catalog(generation: u64) -> DialogCatalog {
        DialogCatalog {
            generation: OverlayGeneration::new(generation),
            title: "Confirm".into(),
            controls: vec![
                DialogControlDescriptor {
                    id: DialogControlId::new("disabled"),
                    order: 0,
                    label: "Disabled".into(),
                    kind: DialogControlKind::Action {
                        action: DialogActionId::new("disabled-action"),
                        closes: false,
                    },
                    enabled: false,
                },
                DialogControlDescriptor {
                    id: DialogControlId::new("ok"),
                    order: 1,
                    label: "OK".into(),
                    kind: DialogControlKind::Accept(DialogActionId::new("accept")),
                    enabled: true,
                },
                DialogControlDescriptor {
                    id: DialogControlId::new("cancel"),
                    order: 2,
                    label: "Cancel".into(),
                    kind: DialogControlKind::Cancel(Some(DialogActionId::new("cancel-action"))),
                    enabled: true,
                },
            ],
        }
    }
    fn dialog() -> DialogInteractionModel {
        DialogInteractionModel::try_new(dialog_catalog(1), DialogPolicy::default()).unwrap()
    }

    #[test]
    fn menu_open_skips_separator_and_disabled() {
        let transition = update_menu(
            &menu(),
            MenuMessage::Open {
                trigger: Some(FocusTargetId::new("button")),
            },
        );
        assert_eq!(transition.model.focused(), Some(&MenuItemId::new("open")));
        assert!(matches!(
            transition.intents.as_slice(),
            [OverlayIntent::FocusRequest(_)]
        ));
    }
    #[test]
    fn nested_menu_uses_same_order_and_semantics() {
        let open = update_menu(&menu(), MenuMessage::Open { trigger: None }).model;
        let more = update_menu(&open, MenuMessage::Next).model;
        let child = update_menu(&more, MenuMessage::EnterSubmenu).model;
        assert_eq!(child.open_path(), &[MenuItemId::new("more")]);
        let projection = project_menu(&child);
        assert_eq!(projection.items[0].id, MenuItemId::new("child"));
        assert_eq!(projection.items[0].position, 1);
    }
    #[test]
    fn activation_returns_identity_then_dismissal_and_focus_return() {
        let open = update_menu(
            &menu(),
            MenuMessage::Open {
                trigger: Some(FocusTargetId::new("button")),
            },
        )
        .model;
        let transition = update_menu(&open, MenuMessage::Activate);
        assert!(
            matches!(transition.intents.as_slice(), [OverlayIntent::MenuActivation { action, .. }, OverlayIntent::Dismissed(DismissalReason::Activation), OverlayIntent::RequestClose(DismissalReason::Activation), OverlayIntent::FocusReturn(_)] if action == &MenuActionId::new("open-action"))
        );
        assert!(!transition.model.is_open());
    }
    #[test]
    fn pointer_disabled_and_closed_inputs_reject() {
        let closed = menu();
        assert_eq!(
            update_menu(&closed, MenuMessage::Next).disposition,
            OverlayDisposition::Rejected
        );
        let open = update_menu(&closed, MenuMessage::Open { trigger: None }).model;
        let rejected = update_menu(
            &open,
            MenuMessage::PointerFocus(MenuItemId::new("disabled")),
        );
        assert_eq!(rejected.model, open);
    }
    #[test]
    fn invalid_and_stale_menu_replacements_preserve_state() {
        let open = update_menu(&menu(), MenuMessage::Open { trigger: None }).model;
        let stale = update_menu(&open, MenuMessage::Replace(menu_catalog(1)));
        assert_eq!(stale.model, open);
        let mut invalid = menu_catalog(2);
        invalid.items[1].id = MenuItemId::new("open");
        let rejected = update_menu(&open, MenuMessage::Replace(invalid));
        assert_eq!(rejected.model, open);
    }
    #[test]
    fn replacing_the_catalog_cuts_an_open_path_that_no_longer_leads_from_the_root() {
        let open = update_menu(&menu(), MenuMessage::Open { trigger: None }).model;
        let more = update_menu(&open, MenuMessage::Next).model;
        let inside = update_menu(&more, MenuMessage::EnterSubmenu).model;
        assert_eq!(inside.open_path(), &[MenuItemId::new("more")]);
        // "more" moves into a new submenu "extra": it is still a submenu but no
        // longer a child of the root level the open path started from.
        let mut moved = menu_catalog(2);
        moved.items.push(MenuItemDescriptor {
            id: MenuItemId::new("extra"),
            parent: None,
            order: 4,
            label: "Extra".into(),
            kind: MenuItemKind::Submenu,
            enabled: true,
        });
        moved.items[3].parent = Some(MenuItemId::new("extra"));
        moved.items[3].order = 0;

        let replaced = update_menu(&inside, MenuMessage::Replace(moved)).model;

        assert_eq!(replaced.open_path(), &[] as &[MenuItemId]);
        let projection = project_menu(&replaced);
        let focused = replaced.focused().expect("a focusable item remains");
        assert!(
            projection.items.iter().any(|item| &item.id == focused),
            "focus {focused:?} is not in the projected level"
        );
    }
    #[test]
    fn missing_parent_cycle_order_and_depth_are_rejected() {
        let mut missing = menu_catalog(1);
        missing.items[4].parent = Some(MenuItemId::new("missing"));
        assert_eq!(
            MenuModel::try_new(missing, MenuPolicy::default()),
            Err(OverlayDiagnostic::InvalidParent)
        );
        let mut order = menu_catalog(1);
        order.items[2].order = 1;
        assert_eq!(
            MenuModel::try_new(order, MenuPolicy::default()),
            Err(OverlayDiagnostic::InvalidOrder)
        );
    }
    #[test]
    fn menu_projection_is_deterministic() {
        let open = update_menu(&menu(), MenuMessage::Open { trigger: None }).model;
        assert_eq!(project_menu(&open), project_menu(&open));
    }

    #[test]
    fn dialog_external_open_focuses_first_eligible_control() {
        let transition = update_dialog(
            &dialog(),
            DialogMessage::SyncOpen {
                open: true,
                trigger: Some(FocusTargetId::new("trigger")),
            },
        );
        assert_eq!(
            transition.model.focused(),
            Some(&DialogControlId::new("ok"))
        );
        assert!(transition.model.is_open());
    }
    #[test]
    fn dialog_accept_orders_activation_close_and_focus_return() {
        let open = update_dialog(
            &dialog(),
            DialogMessage::SyncOpen {
                open: true,
                trigger: Some(FocusTargetId::new("trigger")),
            },
        )
        .model;
        let transition = update_dialog(&open, DialogMessage::Accept);
        assert!(
            matches!(transition.intents.as_slice(), [OverlayIntent::DialogActivation { action, .. }, OverlayIntent::Dismissed(DismissalReason::Accept), OverlayIntent::RequestClose(DismissalReason::Accept), OverlayIntent::FocusReturn(_)] if action == &DialogActionId::new("accept"))
        );
    }
    #[test]
    fn dialog_navigation_wraps_and_disabled_focus_rejects() {
        let open = update_dialog(
            &dialog(),
            DialogMessage::SyncOpen {
                open: true,
                trigger: None,
            },
        )
        .model;
        let next = update_dialog(&open, DialogMessage::Next).model;
        assert_eq!(next.focused(), Some(&DialogControlId::new("cancel")));
        let wrapped = update_dialog(&next, DialogMessage::Next).model;
        assert_eq!(wrapped.focused(), Some(&DialogControlId::new("ok")));
        let rejected = update_dialog(
            &open,
            DialogMessage::Focus(DialogControlId::new("disabled")),
        );
        assert_eq!(rejected.model, open);
    }
    #[test]
    fn dialog_policy_controls_escape_and_backdrop() {
        let open = update_dialog(
            &dialog(),
            DialogMessage::SyncOpen {
                open: true,
                trigger: None,
            },
        )
        .model;
        assert!(!update_dialog(&open, DialogMessage::Escape).model.is_open());
        assert_eq!(
            update_dialog(&open, DialogMessage::Backdrop).disposition,
            OverlayDisposition::Ignored
        );
    }
    #[test]
    fn accepted_policies_are_readable_and_survive_every_transition() {
        let menu_policy = MenuPolicy {
            dismiss_on_activation: false,
            dismiss_on_escape: false,
            dismiss_on_backdrop: false,
        };
        let opened_menu = update_menu(
            &MenuModel::try_new(menu_catalog(1), menu_policy).unwrap(),
            MenuMessage::Open { trigger: None },
        )
        .model;
        assert_eq!(opened_menu.policy(), menu_policy);
        assert_eq!(
            update_menu(&opened_menu, MenuMessage::Next).model.policy(),
            menu_policy
        );

        let dialog_policy = DialogPolicy {
            modal: false,
            escape_dismiss: false,
            backdrop_dismiss: true,
            close_button_dismiss: false,
        };
        let opened_dialog = update_dialog(
            &DialogInteractionModel::try_new(dialog_catalog(1), dialog_policy).unwrap(),
            DialogMessage::SyncOpen {
                open: true,
                trigger: None,
            },
        )
        .model;
        assert_eq!(opened_dialog.policy(), dialog_policy);
        assert_eq!(
            update_dialog(&opened_dialog, DialogMessage::Next)
                .model
                .policy(),
            dialog_policy
        );
    }
    #[test]
    fn stale_invalid_and_empty_dialogs_are_deterministic() {
        let open = update_dialog(
            &dialog(),
            DialogMessage::SyncOpen {
                open: true,
                trigger: None,
            },
        )
        .model;
        assert_eq!(
            update_dialog(&open, DialogMessage::Replace(dialog_catalog(1))).model,
            open
        );
        let empty = DialogInteractionModel::try_new(
            DialogCatalog {
                generation: OverlayGeneration::new(1),
                title: "Empty".into(),
                controls: Vec::new(),
            },
            DialogPolicy::default(),
        )
        .unwrap();
        let opened = update_dialog(
            &empty,
            DialogMessage::SyncOpen {
                open: true,
                trigger: None,
            },
        );
        assert!(opened.model.focused().is_none());
        assert_eq!(
            update_dialog(&opened.model, DialogMessage::Activate).disposition,
            OverlayDisposition::Rejected
        );
    }
    #[test]
    fn dialog_projection_agrees_with_accepted_state() {
        let open = update_dialog(
            &dialog(),
            DialogMessage::SyncOpen {
                open: true,
                trigger: None,
            },
        )
        .model;
        let first = project_dialog(&open);
        assert_eq!(first, project_dialog(&open));
        assert!(first.open && first.modal && first.active);
        assert_eq!(
            first
                .controls
                .iter()
                .filter(|control| control.focused)
                .count(),
            1
        );
    }
}
