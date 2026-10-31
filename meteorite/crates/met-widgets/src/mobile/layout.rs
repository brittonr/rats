//! Pure layout projections for safe area, keyboard, app bar, and bottom bar.

use super::base::*;

const STATE_READY: &str = "ready";
const STATE_INVALID: &str = "invalid";
const STATE_KEYBOARD: &str = "keyboard";
const DIAG_NEGATIVE_INSET: &str = "safe-area inset is negative";
const DIAG_INSET_OUT_OF_BOUNDS: &str = "safe-area inset exceeds viewport";
const DIAG_ZERO_VIEWPORT: &str = "viewport has no drawable area";
const DIAG_KEYBOARD_OCCLUSION: &str = "keyboard occludes focused content";
const DIAG_MISSING_TITLE: &str = "app bar title is missing";
const DIAG_DUPLICATE_ACTION: &str = "app bar action identifiers are duplicated";
const DIAG_CANNOT_GO_BACK: &str = "route cannot navigate back";
const DIAG_NARROW_APPBAR: &str = "viewport is too narrow for app bar actions";
const DIAG_EMPTY_ROUTES: &str = "bottom navigation has no visible routes";
const DIAG_DUPLICATE_ROUTE: &str = "bottom navigation route identifiers are duplicated";
const DIAG_MISSING_ROUTE: &str = "selected route is missing";
const DIAG_HIDDEN_ROUTE: &str = "selected route is hidden";
const DIAG_LABEL_OVERFLOW: &str = "bottom navigation labels cannot fit";
const MIN_APPBAR_WIDTH_PX: u32 = 160;
const NAV_ITEM_WIDTH_PX: u32 = 72;
/// Identifier of the synthesized back button; `Intent::Navigate` carries it.
const BACK_ID: &str = "back";
const BACK_LABEL: &str = "Back";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafeAreaInput {
    pub viewport: Viewport,
    pub insets: SignedInsets,
    pub protect_top: bool,
    pub protect_right: bool,
    pub protect_bottom: bool,
    pub protect_left: bool,
    pub keyboard_height_px: u32,
    pub keyboard_open: bool,
    pub focused_bottom_px: u32,
    pub avoid_keyboard: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppBarInput {
    pub viewport_width_px: u32,
    pub safe_top_px: u32,
    pub title: String,
    pub subtitle: Option<String>,
    pub wants_back: bool,
    pub can_go_back: bool,
    pub actions: Vec<ActionSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BottomNavigationInput {
    pub viewport_width_px: u32,
    pub safe_bottom_px: u32,
    pub selected_id: String,
    pub routes: Vec<OptionSpec>,
}

#[must_use]
pub fn project_safe_area(input: &SafeAreaInput) -> Projection {
    let mut projection = Projection::new(PrimitiveKind::SafeArea, STATE_READY, viewport_bounds(input.viewport));
    projection.padding = protected_insets(input);
    validate_safe_area(input, &mut projection);
    projection.bounds = safe_bounds(input.viewport, projection.padding, keyboard_offset_px(input));
    if input.keyboard_open && input.avoid_keyboard {
        projection.kind = PrimitiveKind::KeyboardAvoidingView;
        projection.state_label = STATE_KEYBOARD.to_string();
    }
    projection
}

#[must_use]
pub fn project_app_bar(input: &AppBarInput) -> Projection {
    let mut projection = Projection::new(PrimitiveKind::AppBar, STATE_READY, Bounds {
        x_px: u32::default(),
        y_px: u32::default(),
        width_px: input.viewport_width_px,
        height_px: touch_target_px().saturating_add(input.safe_top_px),
    });
    validate_app_bar(input, &mut projection);
    if input.wants_back && input.can_go_back {
        let back = ActionSpec::new(BACK_ID, BACK_LABEL, ActionRole::Navigation);
        projection.items.push(action_item(&back, false));
        projection.intents.push(Intent::Navigate(BACK_ID.to_string()));
    }
    projection.items.extend(input.actions.iter().map(|action| action_item(action, false)));
    let enabled_actions = input.actions.iter().filter(|action| !action.disabled);
    projection.intents.extend(enabled_actions.map(|action| Intent::Activate(action.id.clone())));
    projection
}

#[must_use]
pub fn project_bottom_navigation(input: &BottomNavigationInput) -> Projection {
    let mut projection = Projection::new(PrimitiveKind::BottomNavigation, STATE_READY, Bounds {
        x_px: u32::default(),
        y_px: u32::default(),
        width_px: input.viewport_width_px,
        height_px: touch_target_px().saturating_add(input.safe_bottom_px),
    });
    validate_navigation(input, &mut projection);
    projection.items = input.routes.iter().map(|route| option_item(route, route.id == input.selected_id)).collect();
    projection.intents = projection
        .items
        .iter()
        .filter(|item| !item.disabled && !item.hidden)
        .map(|item| Intent::Navigate(item.id.clone()))
        .collect();
    projection
}

fn validate_safe_area(input: &SafeAreaInput, projection: &mut Projection) {
    if input.viewport.width_px == u32::default() || input.viewport.height_px == u32::default() {
        projection.state_label = STATE_INVALID.to_string();
        projection.diagnostics.push(diagnostic(DiagnosticCode::TinyViewport, DIAG_ZERO_VIEWPORT, None));
    }
    if inset_is_negative(input.insets) {
        projection.diagnostics.push(diagnostic(DiagnosticCode::InvalidGeometry, DIAG_NEGATIVE_INSET, None));
    }
    if inset_exceeds_viewport(input.insets, input.viewport) {
        projection.diagnostics.push(diagnostic(DiagnosticCode::OutOfBounds, DIAG_INSET_OUT_OF_BOUNDS, None));
    }
    if keyboard_occludes_focus(input) {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::KeyboardOccludesContent, DIAG_KEYBOARD_OCCLUSION, None));
    }
}

fn validate_app_bar(input: &AppBarInput, projection: &mut Projection) {
    if input.title.trim().is_empty() {
        projection.diagnostics.push(diagnostic(DiagnosticCode::MissingTitle, DIAG_MISSING_TITLE, None));
    }
    if duplicate_ids(input.actions.iter().map(|action| action.id.as_str())) {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::DuplicateIdentifier, DIAG_DUPLICATE_ACTION, None));
    }
    if input.wants_back && !input.can_go_back {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::CannotNavigateBack, DIAG_CANNOT_GO_BACK, None));
    }
    if input.viewport_width_px < MIN_APPBAR_WIDTH_PX {
        projection.diagnostics.push(diagnostic(DiagnosticCode::TinyViewport, DIAG_NARROW_APPBAR, None));
    }
}

fn validate_navigation(input: &BottomNavigationInput, projection: &mut Projection) {
    let visible_count = visible_count(&input.routes);
    if visible_count == u32::default() {
        projection.diagnostics.push(diagnostic(DiagnosticCode::EmptyItems, DIAG_EMPTY_ROUTES, None));
    }
    if duplicate_ids(input.routes.iter().map(|route| route.id.as_str())) {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::DuplicateIdentifier, DIAG_DUPLICATE_ROUTE, None));
    }
    match input.routes.iter().find(|route| route.id == input.selected_id) {
        Some(route) if route.hidden => projection.diagnostics.push(diagnostic(
            DiagnosticCode::MissingSelectedIdentifier,
            DIAG_HIDDEN_ROUTE,
            Some(route.id.clone()),
        )),
        Some(_) => {}
        None => projection.diagnostics.push(diagnostic(
            DiagnosticCode::MissingSelectedIdentifier,
            DIAG_MISSING_ROUTE,
            Some(input.selected_id.clone()),
        )),
    }
    if !has_visible_capacity(visible_count, NAV_ITEM_WIDTH_PX, input.viewport_width_px) {
        projection.diagnostics.push(diagnostic(DiagnosticCode::Overflow, DIAG_LABEL_OVERFLOW, None));
    }
}

fn viewport_bounds(viewport: Viewport) -> Bounds {
    Bounds {
        x_px: u32::default(),
        y_px: u32::default(),
        width_px: viewport.width_px,
        height_px: viewport.height_px,
    }
}

fn protected_insets(input: &SafeAreaInput) -> Insets {
    let normalized = normalize_insets(input.insets);
    Insets {
        top_px: if input.protect_top {
            normalized.top_px
        } else {
            u32::default()
        },
        right_px: if input.protect_right {
            normalized.right_px
        } else {
            u32::default()
        },
        bottom_px: if input.protect_bottom {
            normalized.bottom_px
        } else {
            u32::default()
        },
        left_px: if input.protect_left {
            normalized.left_px
        } else {
            u32::default()
        },
    }
}

fn normalize_insets(insets: SignedInsets) -> Insets {
    Insets {
        top_px: non_negative_px(insets.top_px),
        right_px: non_negative_px(insets.right_px),
        bottom_px: non_negative_px(insets.bottom_px),
        left_px: non_negative_px(insets.left_px),
    }
}

fn non_negative_px(value_px: i32) -> u32 {
    u32::try_from(value_px).unwrap_or_default()
}

fn inset_is_negative(insets: SignedInsets) -> bool {
    insets.top_px < i32::default()
        || insets.right_px < i32::default()
        || insets.bottom_px < i32::default()
        || insets.left_px < i32::default()
}

fn inset_exceeds_viewport(insets: SignedInsets, viewport: Viewport) -> bool {
    let normalized = normalize_insets(insets);
    normalized.left_px.saturating_add(normalized.right_px) > viewport.width_px
        || normalized.top_px.saturating_add(normalized.bottom_px) > viewport.height_px
}

fn keyboard_offset_px(input: &SafeAreaInput) -> u32 {
    if input.keyboard_open && input.avoid_keyboard {
        input.keyboard_height_px
    } else {
        u32::default()
    }
}

fn keyboard_occludes_focus(input: &SafeAreaInput) -> bool {
    input.keyboard_open
        && input.avoid_keyboard
        && input.focused_bottom_px > input.viewport.height_px.saturating_sub(input.keyboard_height_px)
}

fn safe_bounds(viewport: Viewport, padding: Insets, keyboard_offset_px: u32) -> Bounds {
    Bounds {
        x_px: padding.left_px,
        y_px: padding.top_px,
        width_px: viewport.width_px.saturating_sub(padding.left_px.saturating_add(padding.right_px)),
        height_px: viewport
            .height_px
            .saturating_sub(padding.top_px.saturating_add(padding.bottom_px))
            .saturating_sub(keyboard_offset_px),
    }
}

fn visible_count(routes: &[OptionSpec]) -> u32 {
    routes.iter().filter(|route| !route.hidden).count().try_into().unwrap_or(u32::MAX)
}
