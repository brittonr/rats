//! Private retained interaction-surface pilot for the Subwayrat showcase.
//!
//! One successful draw commits one immutable renderer-owned surface: a
//! generation, viewport facts, an immutable hit map built from Ratcore
//! pointer-routing regions, a focus projection, a modal projection, and
//! bounded diagnostics. Normalized pointer input routes only through the
//! last committed surface; a candidate built during a failed or invalid
//! draw is never routable. Routed proposals carry the observed surface
//! generation and typed target facts, and the application revalidates
//! current authority before any message or effect.
//!
//! The surface stores renderer facts only — no component instances,
//! callbacks, payloads, effects, terminal handles, physical events, clocks,
//! executors, or application state. The pilot stays private to
//! `rat-showcase` and introduces no universal component trait, retained
//! callback tree, or shared executor.

use std::collections::BTreeSet;

use ratatui::layout::Rect;
use ratcore::pointer_input_routing::{
    HitCapturePolicy, HitMap, HitRegion, PointerActionId, PointerButton, PointerCaptureTransition,
    PointerDiagnostic, PointerEvent, PointerInteractionClass, PointerPhase, PointerPoint,
    PointerRect, PointerRoute, PointerRouteOutcome, PointerSource, PointerTargetId,
    route_pointer_event,
};

/// Maximum hit regions in one committed surface.
pub(crate) const MAX_SURFACE_REGIONS: usize = 4_096;
/// Maximum diagnostics retained by one committed surface.
pub(crate) const MAX_SURFACE_DIAGNOSTICS: usize = 64;
/// Highest accepted z-order value.
pub(crate) const MAX_SURFACE_Z_ORDER: i32 = 4_096;
/// Z-order of the tab bar region.
const TAB_BAR_Z_ORDER: i32 = 100;
/// Z-order of regular widget regions.
const WIDGET_Z_ORDER: i32 = 10;

/// Monotonic generation of one committed surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct SurfaceGeneration(u32);

impl SurfaceGeneration {
    /// Generation of the first committed surface.
    pub(crate) const INITIAL: Self = Self(1);

    /// Returns the raw generation counter.
    pub(crate) const fn value(self) -> u32 {
        self.0
    }

    fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

impl Default for SurfaceGeneration {
    fn default() -> Self {
        Self::INITIAL
    }
}

/// Viewport facts captured with one committed surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct ViewportFacts {
    /// Viewport width in terminal cells.
    pub(crate) width: u16,
    /// Viewport height in terminal rows.
    pub(crate) height: u16,
}

/// Focus facts retained from one successful draw.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct FocusProjection {
    /// Focused target in push order.
    pub(crate) focused: Option<PointerTargetId>,
    /// Focusable widget targets in draw order.
    pub(crate) order: Vec<PointerTargetId>,
}

/// Modal facts retained from one successful draw.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModalProjection {
    /// Open modal roots in bottom-first order.
    pub(crate) roots: Vec<PointerTargetId>,
    /// Top modal trap, the only active trapping layer.
    pub(crate) top_trap: Option<PointerTargetId>,
}

/// Why a candidate surface was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SurfaceDiagnosticCode {
    /// Two regions declared the same target identity.
    DuplicateTarget,
    /// A region's bounds fall outside the viewport.
    RegionBoundsOutsideViewport,
    /// A z-order violated the declared layering policy.
    InvalidZOrder,
    /// A modal capture region has no declared modal root.
    ModalCaptureWithoutRoot,
    /// A declared modal root has no modal capture region.
    ModalRootWithoutRegion,
    /// The top trap does not match the last declared root.
    TopTrapMismatch,
    /// The candidate exceeded the region bound.
    RegionOverflow,
    /// The candidate exceeded the diagnostic bound.
    DiagnosticOverflow,
}

/// One candidate or surface diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SurfaceDiagnostic {
    /// Machine-readable diagnostic code.
    pub(crate) code: SurfaceDiagnosticCode,
    /// Target associated with the diagnostic when available.
    pub(crate) target: Option<PointerTargetId>,
    /// Human-readable message.
    pub(crate) message: String,
}

impl SurfaceDiagnostic {
    fn new(
        code: SurfaceDiagnosticCode,
        target: Option<&PointerTargetId>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            target: target.cloned(),
            message: message.into(),
        }
    }
}

/// An immutable renderer-owned interaction surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InteractionSurface {
    generation: SurfaceGeneration,
    viewport: ViewportFacts,
    hit_map: HitMap,
    focus: FocusProjection,
    modal: ModalProjection,
    diagnostics: Vec<SurfaceDiagnostic>,
}

impl InteractionSurface {
    /// Generation of this surface.
    pub(crate) const fn generation(&self) -> SurfaceGeneration {
        self.generation
    }

    /// Viewport facts captured with this surface.
    pub(crate) const fn viewport(&self) -> ViewportFacts {
        self.viewport
    }

    /// Immutable hit map of this surface.
    pub(crate) fn hit_map(&self) -> &HitMap {
        &self.hit_map
    }

    /// Focus projection of this surface.
    pub(crate) fn focus(&self) -> &FocusProjection {
        &self.focus
    }

    /// Modal projection of this surface.
    pub(crate) fn modal(&self) -> &ModalProjection {
        &self.modal
    }

    /// Bounded diagnostics of this surface.
    pub(crate) fn diagnostics(&self) -> &[SurfaceDiagnostic] {
        &self.diagnostics
    }
}

/// Building state for one draw pass. Never routable before validation and
/// commit.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SurfaceCandidate {
    viewport: ViewportFacts,
    regions: Vec<HitRegion>,
    focus_order: Vec<PointerTargetId>,
    focused_index: Option<usize>,
    modal_roots: Vec<PointerTargetId>,
    top_trap: Option<PointerTargetId>,
    diagnostics: Vec<SurfaceDiagnostic>,
}

impl SurfaceCandidate {
    /// Creates an empty candidate for one viewport.
    pub(crate) fn new(viewport: ViewportFacts) -> Self {
        Self {
            viewport,
            ..Self::default()
        }
    }

    /// Records one hit region during the draw pass.
    pub(crate) fn push_region(&mut self, region: HitRegion) {
        self.regions.push(region);
    }

    /// Records one focusable widget target in draw order.
    pub(crate) fn push_focus_target(&mut self, target: impl Into<PointerTargetId>) {
        self.focus_order.push(target.into());
    }

    /// Records the currently focused widget index.
    pub(crate) fn set_focus_index(&mut self, index: usize) {
        self.focused_index = Some(index);
    }

    /// Declares one open modal root.
    pub(crate) fn push_modal_root(&mut self, target: impl Into<PointerTargetId>) {
        self.modal_roots.push(target.into());
    }

    /// Declares the top modal trap.
    pub(crate) fn set_top_trap(&mut self, target: impl Into<PointerTargetId>) {
        self.top_trap = Some(target.into());
    }

    /// Records one candidate diagnostic.
    pub(crate) fn push_diagnostic(&mut self, diagnostic: SurfaceDiagnostic) {
        self.diagnostics.push(diagnostic);
    }
}

/// A generation-bound routed pointer proposal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RoutedProposal {
    /// Surface generation observed when the event routed.
    pub(crate) observed_generation: SurfaceGeneration,
    /// Routed target identity.
    pub(crate) target_id: PointerTargetId,
    /// Optional action emitted by the routed region.
    pub(crate) action_id: Option<PointerActionId>,
    /// Interaction class inferred from the event.
    pub(crate) interaction: PointerInteractionClass,
    /// Capture lifecycle transition for the routed event.
    pub(crate) capture: PointerCaptureTransition,
    /// Renderer geometry of the routed region.
    pub(crate) bounds: PointerRect,
}

/// Why a previously routed proposal is no longer current.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SurfaceProposalStale {
    /// The surface generation advanced past the proposal.
    Generation,
    /// The proposal's target is absent from the current surface.
    Target,
    /// The proposal's target is hidden or disabled in the current surface.
    Disabled,
}

/// Outcome of committing a candidate after a successful draw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CommitOutcome {
    /// The candidate replaced the committed surface.
    Committed {
        /// Generation of the new surface.
        generation: SurfaceGeneration,
        /// Capture was cancelled because its target left the new surface.
        capture_cancelled: bool,
    },
    /// The candidate was invalid; the previous surface remains committed.
    Rejected(Vec<SurfaceDiagnostic>),
}

/// Pointer capture bound to a target and the generation it observed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CapturedPointer {
    /// Captured target identity.
    pub(crate) target: PointerTargetId,
    /// Surface generation observed when capture started.
    pub(crate) observed_generation: SurfaceGeneration,
}

/// Typed routing outcome against the retained surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum SurfaceRouteOutcome {
    /// No surface has been committed yet; input is harmlessly unavailable.
    Unavailable,
    /// Event routed through the committed surface.
    Routed(RoutedProposal),
    /// A release or move after capture cancellation was swallowed so it
    /// cannot activate another region.
    SwallowedAfterCaptureCancel,
    /// The pointer router failed closed with a diagnostic.
    Diagnosed(PointerDiagnostic),
}

/// Shell-owned retained-surface state machine.
#[derive(Debug, Clone, Default)]
pub(crate) struct RetainedSurfaceState {
    committed: Option<InteractionSurface>,
    candidate: Option<SurfaceCandidate>,
    next_generation: SurfaceGeneration,
    capture: Option<CapturedPointer>,
    capture_cancelled: bool,
}

impl RetainedSurfaceState {
    /// Creates state without a committed surface.
    pub(crate) fn new() -> Self {
        Self {
            committed: None,
            candidate: None,
            next_generation: SurfaceGeneration::INITIAL,
            capture: None,
            capture_cancelled: false,
        }
    }

    /// Begins a candidate for the current viewport. The previous committed
    /// surface stays routable until a successful draw commits.
    pub(crate) fn begin_candidate(&mut self, viewport: ViewportFacts) {
        self.candidate = Some(SurfaceCandidate::new(viewport));
    }

    /// Bounds of one region in the last committed surface.
    ///
    /// Hosts use this to read renderer-owned geometry (a pane's painted area)
    /// when an action needs it; a new candidate never answers before it commits.
    pub(crate) fn target_bounds(&self, target: &str) -> Option<Rect> {
        let region = self
            .committed
            .as_ref()?
            .hit_map()
            .target(&PointerTargetId::new(target))?;
        Some(Rect::new(
            u16::try_from(region.bounds.x.max(0)).unwrap_or(0),
            u16::try_from(region.bounds.y.max(0)).unwrap_or(0),
            u16::try_from(region.bounds.width.max(0)).unwrap_or(0),
            u16::try_from(region.bounds.height.max(0)).unwrap_or(0),
        ))
    }

    /// Records one hit region into the open candidate.
    pub(crate) fn push_region(&mut self, region: HitRegion) {
        if let Some(candidate) = self.candidate.as_mut() {
            candidate.push_region(region);
        }
    }

    /// Records one widget region plus its focus order entry.
    pub(crate) fn push_widget_region(&mut self, target: &str, bounds: Rect) {
        let Some(candidate) = self.candidate.as_mut() else {
            return;
        };
        candidate.push_region(HitRegion::new(
            PointerTargetId::new(target),
            pointer_rect(bounds),
            WIDGET_Z_ORDER,
        ));
        candidate.push_focus_target(PointerTargetId::new(target));
    }

    /// Records the tab bar region above widget regions.
    pub(crate) fn push_tab_bar_region(&mut self, bounds: Rect) {
        self.push_region(HitRegion::new(
            PointerTargetId::new(super::TAB_BAR_TARGET_ID),
            pointer_rect(bounds),
            TAB_BAR_Z_ORDER,
        ));
    }

    /// Records the currently focused widget index into the open candidate.
    pub(crate) fn set_focus_index(&mut self, index: usize) {
        if let Some(candidate) = self.candidate.as_mut() {
            candidate.set_focus_index(index);
        }
    }

    /// Declares the top modal trap.
    pub(crate) fn set_top_trap(&mut self, target: impl Into<PointerTargetId>) {
        if let Some(candidate) = self.candidate.as_mut() {
            candidate.set_top_trap(target);
        }
    }

    /// Declares one open modal root in the open candidate.
    pub(crate) fn push_modal_root(&mut self, target: impl Into<PointerTargetId>) {
        if let Some(candidate) = self.candidate.as_mut() {
            candidate.push_modal_root(target);
        }
    }

    /// Records one candidate diagnostic.
    pub(crate) fn push_diagnostic(&mut self, diagnostic: SurfaceDiagnostic) {
        if let Some(candidate) = self.candidate.as_mut() {
            candidate.push_diagnostic(diagnostic);
        }
    }

    /// Commits the candidate after a successful draw. An invalid candidate
    /// is rejected and the previous surface remains committed and routable.
    pub(crate) fn commit_successful_draw(&mut self) -> CommitOutcome {
        let Some(candidate) = self.candidate.take() else {
            return CommitOutcome::Rejected(vec![SurfaceDiagnostic {
                code: SurfaceDiagnosticCode::RegionOverflow,
                target: None,
                message: "commit ran without an open candidate".to_string(),
            }]);
        };
        match validate_candidate(candidate, self.next_generation) {
            Ok(surface) => {
                let generation = surface.generation();
                let capture_cancelled = match &self.capture {
                    Some(captured) => surface.hit_map.target(&captured.target).is_none(),
                    None => false,
                };
                if capture_cancelled {
                    // A committed surface that removes the captured target
                    // cancels capture; later moves and releases are
                    // swallowed so they cannot activate another region.
                    self.capture = None;
                    self.capture_cancelled = true;
                }
                self.committed = Some(surface);
                self.next_generation = self.next_generation.next();
                CommitOutcome::Committed {
                    generation,
                    capture_cancelled,
                }
            }
            Err(diagnostics) => CommitOutcome::Rejected(diagnostics),
        }
    }

    /// Discards the candidate after a failed draw. The previous surface
    /// stays committed and routable.
    pub(crate) fn discard_failed_draw(&mut self) {
        self.candidate = None;
    }

    /// Returns the committed surface, if any draw has succeeded.
    pub(crate) fn committed(&self) -> Option<&InteractionSurface> {
        self.committed.as_ref()
    }

    /// Starts pointer capture for a target and generation.
    pub(crate) fn start_capture(
        &mut self,
        target: PointerTargetId,
        observed_generation: SurfaceGeneration,
    ) {
        self.capture_cancelled = false;
        self.capture = Some(CapturedPointer {
            target,
            observed_generation,
        });
    }

    /// Releases pointer capture without activating anything else.
    pub(crate) fn release_capture(&mut self) {
        self.capture = None;
    }

    /// Current pointer capture, if any.
    pub(crate) fn capture(&self) -> Option<&CapturedPointer> {
        self.capture.as_ref()
    }

    /// Validates that a previously routed proposal is still current for the
    /// committed surface. Stale proposals produce a typed rejection and no
    /// application message or effect.
    pub(crate) fn validate_proposal(
        &self,
        proposal: &RoutedProposal,
    ) -> Result<(), SurfaceProposalStale> {
        let Some(surface) = &self.committed else {
            return Err(SurfaceProposalStale::Generation);
        };
        if surface.generation() != proposal.observed_generation {
            return Err(SurfaceProposalStale::Generation);
        }
        let Some(region) = surface.hit_map.target(&proposal.target_id) else {
            return Err(SurfaceProposalStale::Target);
        };
        if !region.visible || !region.enabled {
            return Err(SurfaceProposalStale::Disabled);
        }
        Ok(())
    }

    /// Routes a primary press through the committed surface.
    pub(crate) fn route_activation(&mut self, column: u16, row: u16) -> SurfaceRouteOutcome {
        // A fresh press begins a new gesture after a cancelled capture.
        self.capture_cancelled = false;
        let captured = self
            .capture
            .as_ref()
            .map(|captured| captured.target.clone());
        self.route_phase(PointerPhase::Down, column, row, captured)
    }

    /// Routes a drag move. While capture is active the move routes to the
    /// captured target only.
    pub(crate) fn route_drag_update(&mut self, column: u16, row: u16) -> SurfaceRouteOutcome {
        if self.capture_cancelled {
            return SurfaceRouteOutcome::SwallowedAfterCaptureCancel;
        }
        let captured = self
            .capture
            .as_ref()
            .map(|captured| captured.target.clone());
        let phase = if captured.is_some() {
            PointerPhase::DragUpdate
        } else {
            PointerPhase::Move
        };
        self.route_phase(phase, column, row, captured)
    }

    /// Routes a release. While capture is active the release routes to the
    /// captured target and ends the capture.
    pub(crate) fn route_release(&mut self, column: u16, row: u16) -> SurfaceRouteOutcome {
        if self.capture_cancelled {
            self.capture_cancelled = false;
            return SurfaceRouteOutcome::SwallowedAfterCaptureCancel;
        }
        let captured = self
            .capture
            .as_ref()
            .map(|captured| captured.target.clone());
        let outcome = self.route_phase(PointerPhase::Up, column, row, captured);
        self.capture = None;
        outcome
    }

    fn route_phase(
        &mut self,
        phase: PointerPhase,
        column: u16,
        row: u16,
        captured: Option<PointerTargetId>,
    ) -> SurfaceRouteOutcome {
        let routed = {
            let Some(surface) = self.committed.as_ref() else {
                return SurfaceRouteOutcome::Unavailable;
            };
            let mut event = pointer_event(phase, column, row);
            if let Some(target) = captured {
                event = event.with_captured_target(target);
            }
            match route_pointer_event(&event, surface.hit_map()) {
                PointerRouteOutcome::Routed(route) => {
                    let bounds = surface
                        .hit_map
                        .target(&route.target_id)
                        .map(|region| region.bounds)
                        .unwrap_or_else(|| PointerRect::new(0, 0, 0, 0));
                    Some((surface.generation(), route, bounds))
                }
                PointerRouteOutcome::Diagnostic(diagnostic) => {
                    return SurfaceRouteOutcome::Diagnosed(diagnostic);
                }
            }
        };
        let Some((generation, route, bounds)) = routed else {
            return SurfaceRouteOutcome::Unavailable;
        };
        if route.capture == PointerCaptureTransition::Start {
            self.start_capture(route.target_id.clone(), generation);
        }
        SurfaceRouteOutcome::Routed(RoutedProposal {
            observed_generation: generation,
            target_id: route.target_id,
            action_id: route.action_id,
            interaction: route.interaction,
            capture: route.capture,
            bounds,
        })
    }
}

fn pointer_rect(rect: Rect) -> PointerRect {
    PointerRect::new(
        i32::from(rect.x),
        i32::from(rect.y),
        i32::from(rect.width),
        i32::from(rect.height),
    )
}

fn pointer_event(phase: PointerPhase, column: u16, row: u16) -> PointerEvent {
    PointerEvent::new(
        PointerPoint::new(i32::from(column), i32::from(row)),
        PointerButton::Primary,
        phase,
        PointerSource::Terminal,
    )
}

fn validate_candidate(
    candidate: SurfaceCandidate,
    generation: SurfaceGeneration,
) -> Result<InteractionSurface, Vec<SurfaceDiagnostic>> {
    let mut diagnostics = Vec::new();

    if candidate.regions.len() > MAX_SURFACE_REGIONS {
        diagnostics.push(SurfaceDiagnostic::new(
            SurfaceDiagnosticCode::RegionOverflow,
            None,
            format!(
                "candidate holds {} regions above the bound {MAX_SURFACE_REGIONS}",
                candidate.regions.len()
            ),
        ));
    }
    if candidate.diagnostics.len() > MAX_SURFACE_DIAGNOSTICS {
        diagnostics.push(SurfaceDiagnostic::new(
            SurfaceDiagnosticCode::DiagnosticOverflow,
            None,
            format!(
                "candidate holds {} diagnostics above the bound {MAX_SURFACE_DIAGNOSTICS}",
                candidate.diagnostics.len()
            ),
        ));
    }

    let mut seen_targets = BTreeSet::new();
    for region in &candidate.regions {
        if !seen_targets.insert(region.target_id.clone()) {
            diagnostics.push(SurfaceDiagnostic::new(
                SurfaceDiagnosticCode::DuplicateTarget,
                Some(&region.target_id),
                "candidate declared the same target twice",
            ));
        }
        let bounds = region.bounds;
        if bounds.x < 0
            || bounds.y < 0
            || bounds.width < 0
            || bounds.height < 0
            || bounds.x.saturating_add(bounds.width) > i32::from(candidate.viewport.width)
            || bounds.y.saturating_add(bounds.height) > i32::from(candidate.viewport.height)
        {
            diagnostics.push(SurfaceDiagnostic::new(
                SurfaceDiagnosticCode::RegionBoundsOutsideViewport,
                Some(&region.target_id),
                "region bounds fall outside the viewport",
            ));
        }
        if region.z_order < 0 || region.z_order > MAX_SURFACE_Z_ORDER {
            diagnostics.push(SurfaceDiagnostic::new(
                SurfaceDiagnosticCode::InvalidZOrder,
                Some(&region.target_id),
                "region z-order is outside the declared range",
            ));
        }
    }

    validate_modal_policy(&candidate, &mut diagnostics);

    if diagnostics.is_empty() {
        let focused = candidate
            .focused_index
            .and_then(|index| candidate.focus_order.get(index))
            .cloned();
        Ok(InteractionSurface {
            generation,
            viewport: candidate.viewport,
            hit_map: HitMap::new(candidate.regions),
            focus: FocusProjection {
                focused,
                order: candidate.focus_order,
            },
            modal: ModalProjection {
                roots: candidate.modal_roots.clone(),
                top_trap: candidate.top_trap.clone(),
            },
            diagnostics: candidate.diagnostics,
        })
    } else {
        Err(diagnostics)
    }
}

fn validate_modal_policy(candidate: &SurfaceCandidate, diagnostics: &mut Vec<SurfaceDiagnostic>) {
    let modal_targets: Vec<&HitRegion> = candidate
        .regions
        .iter()
        .filter(|region| region.capture == HitCapturePolicy::ModalCapture)
        .collect();
    let max_non_modal_z = candidate
        .regions
        .iter()
        .filter(|region| region.capture != HitCapturePolicy::ModalCapture)
        .map(|region| region.z_order)
        .max();

    for region in &modal_targets {
        if !candidate
            .modal_roots
            .iter()
            .any(|root| root == &region.target_id)
        {
            diagnostics.push(SurfaceDiagnostic::new(
                SurfaceDiagnosticCode::ModalCaptureWithoutRoot,
                Some(&region.target_id),
                "modal capture region has no declared modal root",
            ));
        }
        if let Some(max_z) = max_non_modal_z
            && region.z_order <= max_z
        {
            diagnostics.push(SurfaceDiagnostic::new(
                SurfaceDiagnosticCode::InvalidZOrder,
                Some(&region.target_id),
                "modal capture region must sit above every non-modal region",
            ));
        }
    }
    for root in &candidate.modal_roots {
        if !modal_targets.iter().any(|region| &region.target_id == root) {
            diagnostics.push(SurfaceDiagnostic::new(
                SurfaceDiagnosticCode::ModalRootWithoutRegion,
                Some(root),
                "declared modal root has no modal capture region",
            ));
        }
    }
    let expected_trap = candidate.modal_roots.last().cloned();
    if expected_trap != candidate.top_trap {
        diagnostics.push(SurfaceDiagnostic::new(
            SurfaceDiagnosticCode::TopTrapMismatch,
            candidate.top_trap.as_ref(),
            "top trap must be the last declared modal root",
        ));
    }
}

#[cfg(test)]
#[path = "interaction_surface/tests.rs"]
mod tests;
