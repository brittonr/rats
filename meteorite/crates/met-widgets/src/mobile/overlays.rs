//! Pure overlay projections for action sheets, bottom sheets, and FAB speed dials.

use super::base::*;

const STATE_READY: &str = "ready";
const STATE_EXPANDED: &str = "expanded";
const STATE_DRAGGING: &str = "dragging";
const DELETE_ID_MARKER: &str = "delete";
const DIAG_DUPLICATE_ACTION: &str = "action identifiers are duplicated";
const DIAG_ALL_DISABLED: &str = "all actions are disabled";
const DIAG_MISSING_CANCEL: &str = "required cancel action is missing";
const DIAG_MISSING_ROLE: &str = "destructive action lacks explicit role metadata";
const DIAG_SELECTED_MISSING: &str = "selected action is no longer present";
const DIAG_DETENT_ORDER: &str = "sheet detents must be sorted and unique";
const DIAG_DETENT_OUT_OF_BOUNDS: &str = "sheet detent is outside viewport";
const DIAG_CONTENT_MINIMUM: &str = "sheet detent is below content minimum";
const DIAG_STALE_POINTER: &str = "sheet drag has stale pointer capture";
const DIAG_TINY_VIEWPORT: &str = "viewport is too small for requested sheet";
const DIAG_PRIMARY_DISABLED: &str = "primary action is disabled";
const DIAG_NO_SECONDARY: &str = "expanded speed dial has no visible secondary actions";
const DIAG_ANCHOR_OFFSCREEN: &str = "floating action anchor is offscreen";
const DIAG_COLLISION: &str = "floating action collides with bottom sheet";
const MIN_SHEET_VIEWPORT_HEIGHT_PX: u32 = 160;
const MIN_DETENT_PX: u32 = 48;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionSheetInput {
    pub groups: Vec<Vec<ActionSpec>>,
    pub selected_id: Option<String>,
    pub require_cancel: bool,
    pub safe_bottom_px: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BottomSheetInput {
    pub viewport_height_px: u32,
    pub detents_px: Vec<u32>,
    pub current_detent_px: u32,
    pub content_min_px: u32,
    pub pointer_active: bool,
    pub drag_delta_px: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FloatingActionInput {
    pub viewport: Viewport,
    pub primary: ActionSpec,
    pub secondary: Vec<ActionSpec>,
    pub expanded: bool,
    pub safe_bottom_px: u32,
    pub bottom_navigation_height_px: u32,
    pub bottom_sheet_top_px: Option<u32>,
}

#[must_use]
pub fn project_action_sheet(input: &ActionSheetInput) -> Projection {
    let mut projection = Projection::new(PrimitiveKind::ActionSheet, STATE_READY, Bounds {
        x_px: u32::default(),
        y_px: u32::default(),
        width_px: u32::default(),
        height_px: input.safe_bottom_px,
    });
    let actions = flattened_actions(&input.groups);
    validate_actions(input, &actions, &mut projection);
    projection.items = actions
        .iter()
        .map(|action| action_item(action, input.selected_id.as_deref() == Some(action.id.as_str())))
        .collect();
    projection.intents = projection
        .items
        .iter()
        .filter(|item| !item.disabled)
        .map(|item| intent_for_action_item(item))
        .collect();
    projection
}

#[must_use]
pub fn project_bottom_sheet(input: &BottomSheetInput) -> Projection {
    let mut projection = Projection::new(
        PrimitiveKind::BottomSheet,
        if input.drag_delta_px == i32::default() {
            STATE_READY
        } else {
            STATE_DRAGGING
        },
        Bounds {
            x_px: u32::default(),
            y_px: input.viewport_height_px.saturating_sub(input.current_detent_px),
            width_px: u32::default(),
            height_px: input.current_detent_px,
        },
    );
    validate_sheet(input, &mut projection);
    projection.progress_per_mille = progress_per_mille(input.current_detent_px, input.viewport_height_px);
    projection.intents.push(Intent::Dismiss);
    if let Some(next_detent_px) = nearest_detent(input) {
        projection.intents.push(Intent::DragTo(next_detent_px));
    }
    projection
}

#[must_use]
pub fn project_floating_action(input: &FloatingActionInput) -> Projection {
    let anchor_y_px = anchor_y(input);
    let mut projection = Projection::new(
        PrimitiveKind::FloatingActionButton,
        if input.expanded { STATE_EXPANDED } else { STATE_READY },
        Bounds {
            x_px: input.viewport.width_px.saturating_sub(touch_target_px()),
            y_px: anchor_y_px,
            width_px: touch_target_px(),
            height_px: touch_target_px(),
        },
    );
    validate_floating(input, anchor_y_px, &mut projection);
    projection.items.push(action_item(&input.primary, true));
    if input.expanded {
        projection.items.extend(input.secondary.iter().map(|action| action_item(action, false)));
    }
    projection.intents = projection
        .items
        .iter()
        .filter(|item| !item.disabled)
        .map(|item| Intent::Activate(item.id.clone()))
        .collect();
    projection
}

fn validate_actions(input: &ActionSheetInput, actions: &[ActionSpec], projection: &mut Projection) {
    if duplicate_ids(actions.iter().map(|action| action.id.as_str())) {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::DuplicateIdentifier, DIAG_DUPLICATE_ACTION, None));
    }
    if !actions.is_empty() && actions.iter().all(|action| action.disabled) {
        projection.diagnostics.push(diagnostic(DiagnosticCode::EmptyItems, DIAG_ALL_DISABLED, None));
    }
    if input.require_cancel && !actions.iter().any(|action| action.role == ActionRole::Cancel) {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::MissingCancelAction, DIAG_MISSING_CANCEL, None));
    }
    if actions.iter().any(needs_destructive_role) {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::MissingRoleMetadata, DIAG_MISSING_ROLE, None));
    }
    if let Some(selected_id) = &input.selected_id
        && !actions.iter().any(|action| action.id == *selected_id)
    {
        projection.diagnostics.push(diagnostic(
            DiagnosticCode::MissingSelectedIdentifier,
            DIAG_SELECTED_MISSING,
            Some(selected_id.clone()),
        ));
    }
}

fn validate_sheet(input: &BottomSheetInput, projection: &mut Projection) {
    if !detents_are_ordered_unique(&input.detents_px) {
        projection.diagnostics.push(diagnostic(DiagnosticCode::InvalidGeometry, DIAG_DETENT_ORDER, None));
    }
    if input.detents_px.iter().any(|detent_px| *detent_px > input.viewport_height_px) {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::OutOfBounds, DIAG_DETENT_OUT_OF_BOUNDS, None));
    }
    if input.detents_px.iter().any(|detent_px| *detent_px < input.content_min_px) {
        projection.diagnostics.push(diagnostic(DiagnosticCode::InvalidGeometry, DIAG_CONTENT_MINIMUM, None));
    }
    if input.drag_delta_px != i32::default() && !input.pointer_active {
        projection.diagnostics.push(diagnostic(DiagnosticCode::StaleInteraction, DIAG_STALE_POINTER, None));
    }
    if input.viewport_height_px < MIN_SHEET_VIEWPORT_HEIGHT_PX || input.current_detent_px < MIN_DETENT_PX {
        projection.diagnostics.push(diagnostic(DiagnosticCode::TinyViewport, DIAG_TINY_VIEWPORT, None));
    }
}

fn validate_floating(input: &FloatingActionInput, anchor_y_px: u32, projection: &mut Projection) {
    if input.primary.disabled {
        projection.diagnostics.push(diagnostic(
            DiagnosticCode::DisabledInteraction,
            DIAG_PRIMARY_DISABLED,
            Some(input.primary.id.clone()),
        ));
    }
    if duplicate_ids(input.secondary.iter().map(|action| action.id.as_str())) {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::DuplicateIdentifier, DIAG_DUPLICATE_ACTION, None));
    }
    if input.expanded && input.secondary.iter().all(|action| action.disabled) {
        projection.diagnostics.push(diagnostic(DiagnosticCode::EmptyItems, DIAG_NO_SECONDARY, None));
    }
    if anchor_y_px == u32::default() && input.viewport.height_px <= touch_target_px() {
        projection.diagnostics.push(diagnostic(DiagnosticCode::OutOfBounds, DIAG_ANCHOR_OFFSCREEN, None));
    }
    if let Some(sheet_top_px) = input.bottom_sheet_top_px
        && sheet_top_px <= anchor_y_px.saturating_add(touch_target_px())
    {
        projection.diagnostics.push(diagnostic(DiagnosticCode::Overflow, DIAG_COLLISION, None));
    }
}

fn flattened_actions(groups: &[Vec<ActionSpec>]) -> Vec<ActionSpec> {
    groups.iter().flat_map(|group| group.iter().cloned()).collect()
}

fn intent_for_action_item(item: &ItemProjection) -> Intent {
    match item.role {
        ActionRole::Cancel => Intent::Cancel,
        _ => Intent::Activate(item.id.clone()),
    }
}

fn needs_destructive_role(action: &ActionSpec) -> bool {
    action.id.contains(DELETE_ID_MARKER) && action.role != ActionRole::Destructive
}

fn detents_are_ordered_unique(detents_px: &[u32]) -> bool {
    detents_px.windows(2).all(|window| window[0] < window[1])
}

fn nearest_detent(input: &BottomSheetInput) -> Option<u32> {
    debug_assert!(input.detents_px.len() <= usize::from(u16::MAX));
    input.detents_px.iter().copied().min_by_key(|detent_px| detent_px.abs_diff(input.current_detent_px))
}

fn anchor_y(input: &FloatingActionInput) -> u32 {
    input
        .viewport
        .height_px
        .saturating_sub(input.safe_bottom_px)
        .saturating_sub(input.bottom_navigation_height_px)
        .saturating_sub(touch_target_px())
}
