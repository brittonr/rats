//! Pure gesture projections for pull-to-refresh and swipeable rows.

use super::base::*;

const STATE_IDLE: &str = "idle";
const STATE_PULLING: &str = "pulling";
const STATE_ARMED: &str = "armed";
const STATE_TRAILING: &str = "trailing";
const STATE_LEADING: &str = "leading";
const DIAG_REFRESH_DISABLED: &str = "refresh is disabled";
const DIAG_NOT_AT_START: &str = "nested scroller is not at the start edge";
const DIAG_NON_PRIMARY_POINTER: &str = "non-primary pointer cannot refresh";
const DIAG_IN_FLIGHT: &str = "refresh is already in flight";
const DIAG_GESTURE_CANCELED: &str = "gesture canceled before arming";
const DIAG_ROW_DISABLED: &str = "swipeable row is disabled";
const DIAG_STALE_CAPTURE: &str = "pointer capture is stale";
const DIAG_NO_SIDE_ACTIONS: &str = "no actions exist on revealed side";
const DIAG_TRAVEL_BOUNDS: &str = "swipe travel exceeds configured bounds";
const DIAG_ACTION_MISSING: &str = "commit action disappeared before commit";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshInput {
    pub enabled: bool,
    pub at_start_edge: bool,
    pub primary_pointer: bool,
    pub refresh_in_flight: bool,
    pub canceled: bool,
    pub pull_distance_px: u32,
    pub threshold_px: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwipeInput {
    pub disabled: bool,
    pub pointer_active: bool,
    pub stale_capture: bool,
    pub travel_px: i32,
    pub max_travel_px: u32,
    pub threshold_px: u32,
    pub leading_actions: Vec<ActionSpec>,
    pub trailing_actions: Vec<ActionSpec>,
    pub commit_action_id: Option<String>,
}

#[must_use]
pub fn project_refresh(input: &RefreshInput) -> Projection {
    let mut projection = Projection::new(PrimitiveKind::PullToRefresh, refresh_state(input), Bounds {
        x_px: u32::default(),
        y_px: u32::default(),
        width_px: u32::default(),
        height_px: input.pull_distance_px,
    });
    validate_refresh(input, &mut projection);
    projection.progress_per_mille = progress_per_mille(input.pull_distance_px, input.threshold_px);
    if refresh_is_armed(input) {
        projection.intents.push(Intent::Refresh);
    } else {
        projection.intents.push(Intent::Cancel);
    }
    projection
}

#[must_use]
pub fn project_swipe(input: &SwipeInput) -> Projection {
    let side = swipe_side(input.travel_px);
    let mut projection = Projection::new(PrimitiveKind::SwipeableListItem, side.state_label(), Bounds {
        x_px: u32::default(),
        y_px: u32::default(),
        width_px: travel_abs_px(input.travel_px),
        height_px: touch_target_px(),
    });
    validate_swipe(input, side, &mut projection);
    projection.progress_per_mille = progress_per_mille(travel_abs_px(input.travel_px), input.threshold_px);
    projection.items = actions_for_side(input, side).iter().map(|action| action_item(action, false)).collect();
    if let Some(action_id) = commit_intent_id(input, side) {
        projection.intents.push(Intent::Commit(action_id));
    } else {
        projection.intents.push(Intent::Cancel);
    }
    projection
}

fn validate_refresh(input: &RefreshInput, projection: &mut Projection) {
    if !input.enabled {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::DisabledInteraction, DIAG_REFRESH_DISABLED, None));
    }
    if !input.at_start_edge {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::UnsupportedInteraction, DIAG_NOT_AT_START, None));
    }
    if !input.primary_pointer {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::UnsupportedInteraction, DIAG_NON_PRIMARY_POINTER, None));
    }
    if input.refresh_in_flight {
        projection.diagnostics.push(diagnostic(DiagnosticCode::InFlight, DIAG_IN_FLIGHT, None));
    }
    if input.canceled && !refresh_is_armed(input) {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::StaleInteraction, DIAG_GESTURE_CANCELED, None));
    }
}

fn validate_swipe(input: &SwipeInput, side: SwipeSide, projection: &mut Projection) {
    if input.disabled {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::DisabledInteraction, DIAG_ROW_DISABLED, None));
    }
    if input.stale_capture || (input.travel_px != i32::default() && !input.pointer_active) {
        projection.diagnostics.push(diagnostic(DiagnosticCode::StaleInteraction, DIAG_STALE_CAPTURE, None));
    }
    if side != SwipeSide::None && actions_for_side(input, side).is_empty() {
        projection
            .diagnostics
            .push(diagnostic(DiagnosticCode::MissingRequiredSelection, DIAG_NO_SIDE_ACTIONS, None));
    }
    if travel_abs_px(input.travel_px) > input.max_travel_px {
        projection.diagnostics.push(diagnostic(DiagnosticCode::OutOfBounds, DIAG_TRAVEL_BOUNDS, None));
    }
    if let Some(action_id) = &input.commit_action_id
        && !all_actions(input).iter().any(|action| action.id == *action_id)
    {
        projection.diagnostics.push(diagnostic(
            DiagnosticCode::MissingSelectedIdentifier,
            DIAG_ACTION_MISSING,
            Some(action_id.clone()),
        ));
    }
}

fn refresh_state(input: &RefreshInput) -> &'static str {
    if refresh_is_armed(input) {
        STATE_ARMED
    } else if input.pull_distance_px == u32::default() {
        STATE_IDLE
    } else {
        STATE_PULLING
    }
}

fn refresh_is_armed(input: &RefreshInput) -> bool {
    input.enabled
        && input.at_start_edge
        && input.primary_pointer
        && !input.refresh_in_flight
        && !input.canceled
        && input.pull_distance_px >= input.threshold_px
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SwipeSide {
    None,
    Leading,
    Trailing,
}

impl SwipeSide {
    fn state_label(self) -> &'static str {
        match self {
            Self::None => STATE_IDLE,
            Self::Leading => STATE_LEADING,
            Self::Trailing => STATE_TRAILING,
        }
    }
}

fn swipe_side(travel_px: i32) -> SwipeSide {
    if travel_px > i32::default() {
        SwipeSide::Leading
    } else if travel_px < i32::default() {
        SwipeSide::Trailing
    } else {
        SwipeSide::None
    }
}

fn actions_for_side(input: &SwipeInput, side: SwipeSide) -> &[ActionSpec] {
    match side {
        SwipeSide::Leading => &input.leading_actions,
        SwipeSide::Trailing => &input.trailing_actions,
        SwipeSide::None => &[],
    }
}

fn commit_intent_id(input: &SwipeInput, side: SwipeSide) -> Option<String> {
    if travel_abs_px(input.travel_px) < input.threshold_px || input.disabled {
        return None;
    }
    // `validate_swipe` reports a lost capture and travel beyond the row's bounds; a malformed
    // swipe must not also commit (the model spec: a diagnostic or no-op intent, accepted state
    // unchanged). Refresh already refuses to arm on its diagnostics.
    if input.stale_capture || travel_abs_px(input.travel_px) > input.max_travel_px {
        return None;
    }
    if let Some(action_id) = &input.commit_action_id {
        return actions_for_side(input, side)
            .iter()
            .any(|action| action.id == *action_id && !action.disabled)
            .then(|| action_id.clone());
    }
    actions_for_side(input, side).iter().find(|action| !action.disabled).map(|action| action.id.clone())
}

fn all_actions(input: &SwipeInput) -> Vec<ActionSpec> {
    input.leading_actions.iter().chain(input.trailing_actions.iter()).cloned().collect()
}

fn travel_abs_px(travel_px: i32) -> u32 {
    travel_px.unsigned_abs()
}
