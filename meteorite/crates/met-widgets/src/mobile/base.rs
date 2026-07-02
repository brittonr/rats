//! Shared pure data model for Meteorite mobile primitives.

const EMPTY_TEXT: &str = "";
const PROGRESS_PER_MILLE: u32 = 1_000;
const DEFAULT_TOUCH_TARGET_PX: u32 = 44;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveKind {
    ActionSheet,
    AppBar,
    BottomNavigation,
    BottomSheet,
    FloatingActionButton,
    PullToRefresh,
    SafeArea,
    KeyboardAvoidingView,
    SearchBar,
    SegmentedControl,
    FilterChips,
    SwipeableListItem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticCode {
    DuplicateIdentifier,
    EmptyItems,
    MissingRequiredSelection,
    MissingSelectedIdentifier,
    DisabledSelection,
    Overflow,
    TinyViewport,
    InvalidGeometry,
    DisabledInteraction,
    StaleInteraction,
    UnsupportedInteraction,
    MissingCancelAction,
    MissingRoleMetadata,
    MissingTitle,
    CannotNavigateBack,
    KeyboardOccludesContent,
    InFlight,
    OutOfBounds,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: DiagnosticCode,
    pub message: &'static str,
    pub item_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionRole {
    Normal,
    Destructive,
    Cancel,
    Navigation,
    Primary,
    Secondary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Intent {
    Activate(String),
    Cancel,
    Dismiss,
    Navigate(String),
    Refresh,
    Select(String),
    Toggle(String),
    Submit(String),
    Commit(String),
    DragTo(u32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionSpec {
    pub id: String,
    pub label: String,
    pub role: ActionRole,
    pub disabled: bool,
    pub disabled_reason: Option<String>,
}

impl ActionSpec {
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>, role: ActionRole) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            role,
            disabled: false,
            disabled_reason: None,
        }
    }

    #[must_use]
    pub fn disabled(mut self, reason: impl Into<String>) -> Self {
        self.disabled = true;
        self.disabled_reason = Some(reason.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OptionSpec {
    pub id: String,
    pub label: String,
    pub disabled: bool,
    pub hidden: bool,
    pub badge: Option<String>,
}

impl OptionSpec {
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            disabled: false,
            hidden: false,
            badge: None,
        }
    }

    #[must_use]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    #[must_use]
    pub fn hidden(mut self) -> Self {
        self.hidden = true;
        self
    }

    #[must_use]
    pub fn badge(mut self, badge: impl Into<String>) -> Self {
        self.badge = Some(badge.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemProjection {
    pub id: String,
    pub label: String,
    pub role: ActionRole,
    pub active: bool,
    pub disabled: bool,
    pub hidden: bool,
    pub badge: Option<String>,
    pub disabled_reason: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Viewport {
    pub width_px: u32,
    pub height_px: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Insets {
    pub top_px: u32,
    pub right_px: u32,
    pub bottom_px: u32,
    pub left_px: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SignedInsets {
    pub top_px: i32,
    pub right_px: i32,
    pub bottom_px: i32,
    pub left_px: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Bounds {
    pub x_px: u32,
    pub y_px: u32,
    pub width_px: u32,
    pub height_px: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Projection {
    pub kind: PrimitiveKind,
    pub state_label: String,
    pub bounds: Bounds,
    pub padding: Insets,
    pub progress_per_mille: u32,
    pub items: Vec<ItemProjection>,
    pub diagnostics: Vec<Diagnostic>,
    pub intents: Vec<Intent>,
}

impl Projection {
    #[must_use]
    pub fn new(kind: PrimitiveKind, state_label: impl Into<String>, bounds: Bounds) -> Self {
        Self {
            kind,
            state_label: state_label.into(),
            bounds,
            padding: Insets::default(),
            progress_per_mille: u32::default(),
            items: Vec::new(),
            diagnostics: Vec::new(),
            intents: Vec::new(),
        }
    }
}

pub(super) fn action_item(action: &ActionSpec, active: bool) -> ItemProjection {
    ItemProjection {
        id: action.id.clone(),
        label: action.label.clone(),
        role: action.role,
        active,
        disabled: action.disabled,
        hidden: false,
        badge: None,
        disabled_reason: action.disabled_reason.clone(),
    }
}

pub(super) fn option_item(option: &OptionSpec, active: bool) -> ItemProjection {
    ItemProjection {
        id: option.id.clone(),
        label: option.label.clone(),
        role: ActionRole::Normal,
        active,
        disabled: option.disabled,
        hidden: option.hidden,
        badge: option.badge.clone(),
        disabled_reason: None,
    }
}

pub(super) fn diagnostic(code: DiagnosticCode, message: &'static str, item_id: Option<String>) -> Diagnostic {
    Diagnostic { code, message, item_id }
}

pub(super) fn duplicate_ids<'a>(ids: impl Iterator<Item = &'a str>) -> bool {
    let mut seen = std::collections::HashSet::new();
    for id in ids {
        if !seen.insert(id) {
            return true;
        }
    }
    false
}

pub(super) fn has_visible_capacity(item_count: u32, item_width_px: u32, available_width_px: u32) -> bool {
    debug_assert!(item_width_px > u32::default());
    item_count.saturating_mul(item_width_px) <= available_width_px
}

pub(super) fn progress_per_mille(value_px: u32, threshold_px: u32) -> u32 {
    if threshold_px == u32::default() {
        return PROGRESS_PER_MILLE;
    }
    value_px
        .saturating_mul(PROGRESS_PER_MILLE)
        .checked_div(threshold_px)
        .unwrap_or(PROGRESS_PER_MILLE)
        .min(PROGRESS_PER_MILLE)
}

pub(super) fn touch_target_px() -> u32 {
    DEFAULT_TOUCH_TARGET_PX
}

pub(super) fn empty_text() -> &'static str {
    EMPTY_TEXT
}
