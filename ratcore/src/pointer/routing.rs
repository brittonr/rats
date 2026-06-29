//! Renderer-neutral pointer hit testing and route selection.
//!
//! The pointer routing core consumes already-normalized pointer events and
//! immutable hit maps. DOM, terminal, and backend event lifetimes stay in
//! renderer adapters; this module returns deterministic route outcomes and
//! diagnostics that tests can exercise without a browser or terminal.

const EMPTY_LABEL: &str = "";
const DEFAULT_DIAGNOSTIC_MESSAGE: &str = "pointer route rejected";

/// Stable target identifier for a hit region.
pub type PointerTargetId = String;

/// Stable action identifier associated with a pointer route.
pub type PointerActionId = String;

/// Integer pointer coordinate in renderer-neutral viewport space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PointerPoint {
    /// Horizontal coordinate.
    pub x: i32,
    /// Vertical coordinate.
    pub y: i32,
}

impl PointerPoint {
    /// Creates a point.
    #[must_use]
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Integer rectangle used for hit regions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointerRect {
    /// Left coordinate.
    pub x: i32,
    /// Top coordinate.
    pub y: i32,
    /// Width in logical cells or pixels.
    pub width: i32,
    /// Height in logical cells or pixels.
    pub height: i32,
}

impl PointerRect {
    /// Creates a rectangle.
    #[must_use]
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Returns true when the point is inside the half-open rectangle.
    #[must_use]
    pub const fn contains(self, point: PointerPoint) -> bool {
        if self.width <= 0 || self.height <= 0 {
            return false;
        }
        let right = self.x.saturating_add(self.width);
        let bottom = self.y.saturating_add(self.height);
        self.x <= point.x && point.x < right && self.y <= point.y && point.y < bottom
    }
}

/// Pointer button after renderer normalization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PointerButton {
    /// Primary pointer button.
    Primary,
    /// Secondary pointer button.
    Secondary,
    /// Middle pointer button.
    Middle,
    /// No button is associated with the event.
    None,
    /// Renderer reported a button the shared router does not understand.
    Unsupported(String),
}

/// Pointer phase after renderer normalization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PointerPhase {
    /// Pointer was pressed.
    Down,
    /// Pointer moved.
    Move,
    /// Pointer was released.
    Up,
    /// Pointer interaction was canceled.
    Cancel,
    /// Renderer reported a phase the shared router does not understand.
    Unsupported(String),
}

/// Pointer source after renderer normalization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PointerSource {
    /// Mouse source.
    Mouse,
    /// Touch source.
    Touch,
    /// Pen or stylus source.
    Pen,
    /// Terminal mouse source.
    Terminal,
    /// Renderer reported a source the shared router does not understand.
    Unsupported(String),
}

/// Keyboard modifiers active for a pointer event.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PointerModifiers {
    /// Control modifier.
    pub ctrl: bool,
    /// Alt or option modifier.
    pub alt: bool,
    /// Shift modifier.
    pub shift: bool,
    /// Meta, command, or super modifier.
    pub meta: bool,
}

/// Renderer-neutral pointer event.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointerEvent {
    /// Pointer coordinate.
    pub position: PointerPoint,
    /// Pointer button.
    pub button: PointerButton,
    /// Pointer phase.
    pub phase: PointerPhase,
    /// Pointer source.
    pub source: PointerSource,
    /// Active modifiers.
    pub modifiers: PointerModifiers,
    /// Optional captured target from a prior route.
    pub captured_target: Option<PointerTargetId>,
}

impl PointerEvent {
    /// Creates a pointer event.
    #[must_use]
    pub fn new(
        position: PointerPoint,
        button: PointerButton,
        phase: PointerPhase,
        source: PointerSource,
    ) -> Self {
        Self {
            position,
            button,
            phase,
            source,
            modifiers: PointerModifiers::default(),
            captured_target: None,
        }
    }

    /// Adds modifier metadata.
    #[must_use]
    pub const fn with_modifiers(mut self, modifiers: PointerModifiers) -> Self {
        self.modifiers = modifiers;
        self
    }

    /// Adds an already captured target.
    #[must_use]
    pub fn with_captured_target(mut self, target: impl Into<PointerTargetId>) -> Self {
        self.captured_target = Some(target.into());
        self
    }
}

/// Hit-region capture behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HitCapturePolicy {
    /// Region captures matching events.
    Capture,
    /// Region is transparent and allows lower regions to be considered.
    PassThrough,
    /// Region captures events as a modal layer even when no child is hit.
    ModalCapture,
}

/// Immutable hit-testable region.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HitRegion {
    /// Stable target identifier.
    pub target_id: PointerTargetId,
    /// Region bounds.
    pub bounds: PointerRect,
    /// Higher values win when regions overlap.
    pub z_order: i32,
    /// Whether the region participates in hit testing.
    pub visible: bool,
    /// Whether the region can emit an action.
    pub enabled: bool,
    /// Capture behavior.
    pub capture: HitCapturePolicy,
    /// Optional action emitted by successful routes.
    pub action_id: Option<PointerActionId>,
    /// Optional diagnostic metadata supplied by the renderer.
    pub diagnostic: Option<String>,
}

impl HitRegion {
    /// Creates an enabled visible capturing hit region.
    #[must_use]
    pub fn new(target_id: impl Into<PointerTargetId>, bounds: PointerRect, z_order: i32) -> Self {
        Self {
            target_id: target_id.into(),
            bounds,
            z_order,
            visible: true,
            enabled: true,
            capture: HitCapturePolicy::Capture,
            action_id: None,
            diagnostic: None,
        }
    }

    /// Sets region visibility.
    #[must_use]
    pub const fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }

    /// Sets region enablement.
    #[must_use]
    pub const fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Sets capture policy.
    #[must_use]
    pub const fn with_capture(mut self, capture: HitCapturePolicy) -> Self {
        self.capture = capture;
        self
    }

    /// Sets the associated action ID.
    #[must_use]
    pub fn with_action(mut self, action_id: impl Into<PointerActionId>) -> Self {
        self.action_id = Some(action_id.into());
        self
    }

    /// Sets diagnostic metadata.
    #[must_use]
    pub fn with_diagnostic(mut self, diagnostic: impl Into<String>) -> Self {
        self.diagnostic = Some(diagnostic.into());
        self
    }
}

/// Immutable collection of hit regions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HitMap {
    /// Regions in renderer-supplied order.
    pub regions: Vec<HitRegion>,
}

impl HitMap {
    /// Creates a hit map.
    #[must_use]
    pub fn new(regions: Vec<HitRegion>) -> Self {
        Self { regions }
    }

    /// Finds a region by target identifier.
    #[must_use]
    pub fn target(&self, target_id: &str) -> Option<&HitRegion> {
        self.regions
            .iter()
            .find(|region| region.target_id == target_id)
    }
}

/// Diagnostic code for pointer route failures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerDiagnosticCode {
    /// No routeable target contains the event coordinate.
    NoTarget,
    /// The selected target is hidden.
    HiddenTarget,
    /// The selected target is disabled.
    DisabledTarget,
    /// The renderer supplied an unsupported source, phase, or button.
    UnsupportedKind,
    /// A captured target no longer exists in the hit map.
    StaleTarget,
}

/// Pointer route diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointerDiagnostic {
    /// Machine-readable diagnostic code.
    pub code: PointerDiagnosticCode,
    /// Target associated with the diagnostic when available.
    pub target_id: Option<PointerTargetId>,
    /// Human-readable message.
    pub message: String,
}

impl PointerDiagnostic {
    /// Creates a diagnostic.
    #[must_use]
    pub fn new(
        code: PointerDiagnosticCode,
        target_id: Option<PointerTargetId>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            target_id,
            message: message.into(),
        }
    }
}

/// Successful pointer route.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointerRoute {
    /// Routed target identifier.
    pub target_id: PointerTargetId,
    /// Optional associated action identifier.
    pub action_id: Option<PointerActionId>,
    /// Whether the target captured the event as a modal layer.
    pub modal_capture: bool,
}

/// Route selection outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PointerRouteOutcome {
    /// Event routed to a target.
    Routed(PointerRoute),
    /// Event failed closed with a diagnostic.
    Diagnostic(PointerDiagnostic),
}

/// Renderer family normalizing events into the pointer router.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerRenderer {
    /// Meteorite or other web renderer.
    Meteorite,
    /// Subwayrat or other terminal renderer.
    Subwayrat,
}

/// Renderer adapter projection for pointer routes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PointerAdapterProjection {
    /// Renderer that supplied the event.
    pub renderer: PointerRenderer,
    /// Shared route selection outcome.
    pub outcome: PointerRouteOutcome,
}

/// Normalizes a pointer event or reports unsupported input.
///
/// # Errors
///
/// Returns a deterministic diagnostic when source, phase, or button is unsupported.
pub fn normalize_pointer_event(event: PointerEvent) -> Result<PointerEvent, PointerDiagnostic> {
    if let PointerSource::Unsupported(source) = &event.source {
        return Err(unsupported_diagnostic(source));
    }
    if let PointerPhase::Unsupported(phase) = &event.phase {
        return Err(unsupported_diagnostic(phase));
    }
    if let PointerButton::Unsupported(button) = &event.button {
        return Err(unsupported_diagnostic(button));
    }
    Ok(event)
}

/// Selects a route from a pointer event and immutable hit map.
#[must_use]
pub fn route_pointer_event(event: &PointerEvent, hit_map: &HitMap) -> PointerRouteOutcome {
    if let Err(diagnostic) = normalize_pointer_event(event.clone()) {
        return PointerRouteOutcome::Diagnostic(diagnostic);
    }
    if let Some(target_id) = &event.captured_target {
        return route_captured_target(target_id, hit_map);
    }
    route_position(event.position, hit_map)
}

/// Projects a renderer-specific pointer event into the shared route outcome.
#[must_use]
pub fn project_renderer_pointer_route(
    renderer: PointerRenderer,
    event: &PointerEvent,
    hit_map: &HitMap,
) -> PointerAdapterProjection {
    PointerAdapterProjection {
        renderer,
        outcome: route_pointer_event(event, hit_map),
    }
}

fn route_captured_target(target_id: &str, hit_map: &HitMap) -> PointerRouteOutcome {
    let Some(region) = hit_map.target(target_id) else {
        return PointerRouteOutcome::Diagnostic(PointerDiagnostic::new(
            PointerDiagnosticCode::StaleTarget,
            Some(target_id.to_string()),
            "captured target is no longer present",
        ));
    };
    route_region(region)
}

fn route_position(position: PointerPoint, hit_map: &HitMap) -> PointerRouteOutcome {
    let mut candidates = matching_regions(position, hit_map);
    candidates.sort_by(|left, right| right.z_order.cmp(&left.z_order));
    let mut deferred_disabled = None;
    let mut deferred_hidden = None;
    for region in candidates {
        if !region.visible {
            deferred_hidden = Some(region);
            continue;
        }
        if region.capture == HitCapturePolicy::PassThrough {
            continue;
        }
        if !region.enabled {
            deferred_disabled = Some(region);
            continue;
        }
        return route_region(region);
    }
    if let Some(region) = deferred_disabled {
        return disabled_diagnostic(region);
    }
    if let Some(region) = deferred_hidden {
        return hidden_diagnostic(region);
    }
    PointerRouteOutcome::Diagnostic(PointerDiagnostic::new(
        PointerDiagnosticCode::NoTarget,
        None,
        "no hit region contains the pointer event",
    ))
}

fn route_region(region: &HitRegion) -> PointerRouteOutcome {
    if !region.visible {
        return hidden_diagnostic(region);
    }
    if !region.enabled {
        return disabled_diagnostic(region);
    }
    PointerRouteOutcome::Routed(PointerRoute {
        target_id: region.target_id.clone(),
        action_id: region.action_id.clone(),
        modal_capture: region.capture == HitCapturePolicy::ModalCapture,
    })
}

fn matching_regions(position: PointerPoint, hit_map: &HitMap) -> Vec<&HitRegion> {
    hit_map
        .regions
        .iter()
        .filter(|region| region.bounds.contains(position))
        .collect()
}

fn unsupported_diagnostic(kind: &str) -> PointerDiagnostic {
    let message = if kind == EMPTY_LABEL {
        DEFAULT_DIAGNOSTIC_MESSAGE.to_string()
    } else {
        format!("unsupported pointer input: {kind}")
    };
    PointerDiagnostic::new(PointerDiagnosticCode::UnsupportedKind, None, message)
}

fn disabled_diagnostic(region: &HitRegion) -> PointerRouteOutcome {
    PointerRouteOutcome::Diagnostic(PointerDiagnostic::new(
        PointerDiagnosticCode::DisabledTarget,
        Some(region.target_id.clone()),
        region
            .diagnostic
            .clone()
            .unwrap_or_else(|| "target is disabled".to_string()),
    ))
}

fn hidden_diagnostic(region: &HitRegion) -> PointerRouteOutcome {
    PointerRouteOutcome::Diagnostic(PointerDiagnostic::new(
        PointerDiagnosticCode::HiddenTarget,
        Some(region.target_id.clone()),
        region
            .diagnostic
            .clone()
            .unwrap_or_else(|| "target is hidden".to_string()),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOW_Z: i32 = 1;
    const HIGH_Z: i32 = 10;
    const POINT_X: i32 = 4;
    const POINT_Y: i32 = 4;
    const ORIGIN: i32 = 0;
    const REGION_SIZE: i32 = 8;

    fn click_event() -> PointerEvent {
        PointerEvent::new(
            PointerPoint::new(POINT_X, POINT_Y),
            PointerButton::Primary,
            PointerPhase::Down,
            PointerSource::Mouse,
        )
    }

    fn region(id: &str, z_order: i32) -> HitRegion {
        HitRegion::new(
            id,
            PointerRect::new(ORIGIN, ORIGIN, REGION_SIZE, REGION_SIZE),
            z_order,
        )
    }

    #[test]
    fn overlapping_regions_route_to_top_enabled_target() {
        let hit_map = HitMap::new(vec![
            region("background", LOW_Z).with_action("open.background"),
            region("toolbar", HIGH_Z).with_action("toolbar.open"),
        ]);

        let outcome = route_pointer_event(&click_event(), &hit_map);

        assert_eq!(
            outcome,
            PointerRouteOutcome::Routed(PointerRoute {
                target_id: "toolbar".to_string(),
                action_id: Some("toolbar.open".to_string()),
                modal_capture: false,
            })
        );
    }

    #[test]
    fn hidden_disabled_stale_and_empty_maps_fail_closed() {
        let hidden_map = HitMap::new(vec![region("hidden", HIGH_Z).with_visible(false)]);
        let disabled_map = HitMap::new(vec![region("disabled", HIGH_Z).with_enabled(false)]);
        let stale_event = click_event().with_captured_target("stale");

        let hidden = route_pointer_event(&click_event(), &hidden_map);
        let disabled = route_pointer_event(&click_event(), &disabled_map);
        let stale = route_pointer_event(&stale_event, &HitMap::default());
        let empty = route_pointer_event(&click_event(), &HitMap::default());

        assert!(matches!(
            hidden,
            PointerRouteOutcome::Diagnostic(PointerDiagnostic {
                code: PointerDiagnosticCode::HiddenTarget,
                ..
            })
        ));
        assert!(matches!(
            disabled,
            PointerRouteOutcome::Diagnostic(PointerDiagnostic {
                code: PointerDiagnosticCode::DisabledTarget,
                ..
            })
        ));
        assert!(matches!(
            stale,
            PointerRouteOutcome::Diagnostic(PointerDiagnostic {
                code: PointerDiagnosticCode::StaleTarget,
                ..
            })
        ));
        assert!(matches!(
            empty,
            PointerRouteOutcome::Diagnostic(PointerDiagnostic {
                code: PointerDiagnosticCode::NoTarget,
                ..
            })
        ));
    }

    #[test]
    fn modal_capture_and_pass_through_are_deterministic() {
        let hit_map = HitMap::new(vec![
            region("panel", LOW_Z).with_action("panel.focus"),
            region("glass", HIGH_Z).with_capture(HitCapturePolicy::PassThrough),
            region("modal", HIGH_Z + LOW_Z)
                .with_capture(HitCapturePolicy::ModalCapture)
                .with_action("modal.dismiss"),
        ]);

        let outcome = route_pointer_event(&click_event(), &hit_map);

        assert_eq!(
            outcome,
            PointerRouteOutcome::Routed(PointerRoute {
                target_id: "modal".to_string(),
                action_id: Some("modal.dismiss".to_string()),
                modal_capture: true,
            })
        );
    }

    #[test]
    fn unsupported_pointer_kind_reports_diagnostic() {
        let event = PointerEvent::new(
            PointerPoint::new(POINT_X, POINT_Y),
            PointerButton::Unsupported("tilt-wheel".to_string()),
            PointerPhase::Down,
            PointerSource::Mouse,
        );

        let outcome = route_pointer_event(&event, &HitMap::default());

        assert!(matches!(
            outcome,
            PointerRouteOutcome::Diagnostic(PointerDiagnostic {
                code: PointerDiagnosticCode::UnsupportedKind,
                ..
            })
        ));
    }

    #[test]
    fn meteorite_and_subwayrat_adapters_share_route_semantics() {
        let hit_map = HitMap::new(vec![
            region("button", HIGH_Z).with_action("button.activate"),
        ]);
        let event = click_event();

        let web = project_renderer_pointer_route(PointerRenderer::Meteorite, &event, &hit_map);
        let tui = project_renderer_pointer_route(PointerRenderer::Subwayrat, &event, &hit_map);

        assert_eq!(web.outcome, tui.outcome);
    }
}
