//! Retained interaction-surface pilot tests.

use super::*;
use ratatui::layout::Rect;
use ratcore::pointer_input_routing::{
    HitCapturePolicy, HitRegion, PointerCaptureTransition, PointerDiagnostic,
    PointerDiagnosticCode, PointerInteractionClass,
};

const VIEWPORT: ViewportFacts = ViewportFacts {
    width: 80,
    height: 24,
};

fn region(target: &str, x: i32, y: i32, width: i32, height: i32) -> HitRegion {
    HitRegion::new(target, PointerRect::new(x, y, width, height), 10)
}

fn widget_rect(x: i32, y: i32, width: i32, height: i32) -> Rect {
    Rect::new(
        u16::try_from(x.max(0)).unwrap_or(0),
        u16::try_from(y.max(0)).unwrap_or(0),
        u16::try_from(width.max(0)).unwrap_or(0),
        u16::try_from(height.max(0)).unwrap_or(0),
    )
}

fn committed_state_with_two_regions() -> RetainedSurfaceState {
    let mut state = RetainedSurfaceState::new();
    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    candidate.push_region(region("tabs.bar", 0, 1, 80, 1));
    candidate.push_widget_region("widgets.slider", widget_rect(2, 4, 40, 3));
    candidate.set_focus_index(0);
    match state.commit(candidate) {
        CommitOutcome::Committed { .. } => state,
        CommitOutcome::Rejected(diagnostics) => {
            panic!("valid candidate was rejected: {diagnostics:?}")
        }
    }
}

#[test]
fn surface_retains_renderer_facts_only_and_stays_sharable() {
    let state = committed_state_with_two_regions();
    let surface = state.committed().expect("surface committed");

    assert_eq!(surface.generation(), SurfaceGeneration::INITIAL);
    assert_eq!(surface.viewport(), VIEWPORT);
    assert_eq!(surface.hit_map().regions.len(), 2);
    assert_eq!(
        surface
            .focus()
            .focused
            .as_ref()
            .map(|target| target.as_str()),
        Some("widgets.slider")
    );
    assert!(surface.modal().roots.is_empty());
    assert!(surface.diagnostics().is_empty());

    fn assert_sharable<T: Send + Sync>() {}
    assert_sharable::<InteractionSurface>();
    assert_sharable::<RetainedSurfaceState>();
}

#[test]
fn input_before_first_successful_draw_is_typed_unavailable() {
    let mut state = RetainedSurfaceState::new();

    assert_eq!(
        state.route_activation(10, 10),
        SurfaceRouteOutcome::Unavailable
    );
    assert_eq!(
        state.route_drag_update(10, 10),
        SurfaceRouteOutcome::Unavailable
    );
    assert_eq!(
        state.route_release(10, 10),
        SurfaceRouteOutcome::Unavailable
    );
    assert!(state.committed().is_none());
}

#[test]
fn failed_draw_keeps_last_good_surface_and_partial_candidate_is_unroutable() {
    let mut state = committed_state_with_two_regions();
    let before = state.committed().expect("previous surface").clone();

    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    candidate.push_region(region("widgets.partial", 0, 4, 80, 3));
    drop(candidate);

    let surface = state.committed().expect("previous surface preserved");
    assert_eq!(
        surface, &before,
        "failed draw replaced the retained surface"
    );
    match state.route_activation(60, 5) {
        SurfaceRouteOutcome::Diagnosed(diagnostic) => assert_eq!(
            diagnostic.code,
            PointerDiagnosticCode::NoTarget,
            "partial candidate region must not be routable: {diagnostic:?}"
        ),
        other => panic!("partial candidate routed: {other:?}"),
    }
}

#[test]
fn successful_draw_commits_next_generation_and_replaces_geometry() {
    let mut state = committed_state_with_two_regions();

    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    candidate.push_region(region("tabs.bar", 0, 1, 80, 1));
    candidate.push_widget_region("widgets.slider", widget_rect(2, 4, 40, 3));
    let first = state.commit(candidate);
    assert!(matches!(
        first,
        CommitOutcome::Committed {
            generation: SurfaceGeneration(2),
            ..
        }
    ));

    // Replacement moves the widget; old geometry must no longer route there.
    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    candidate.push_widget_region("widgets.slider", widget_rect(2, 20, 40, 3));
    assert!(matches!(
        state.commit(candidate),
        CommitOutcome::Committed {
            generation: SurfaceGeneration(3),
            ..
        }
    ));
    assert!(matches!(
        state.route_activation(5, 5),
        SurfaceRouteOutcome::Diagnosed(PointerDiagnostic {
            code: PointerDiagnosticCode::NoTarget,
            ..
        })
    ));
}

#[test]
fn resize_replacement_advances_generation_and_updates_viewport() {
    let mut state = committed_state_with_two_regions();

    let mut candidate = SurfaceCandidate::new(ViewportFacts {
        width: 40,
        height: 12,
    });
    candidate.push_region(region("tabs.bar", 0, 1, 40, 1));
    match state.commit(candidate) {
        CommitOutcome::Committed { generation, .. } => {
            assert_eq!(generation, SurfaceGeneration(2));
        }
        CommitOutcome::Rejected(diagnostics) => {
            panic!("resized candidate was rejected: {diagnostics:?}")
        }
    }

    let surface = state.committed().expect("resized surface");
    assert_eq!(surface.viewport().width, 40);
    assert_eq!(surface.viewport().height, 12);
    assert_eq!(
        surface.hit_map().regions[0].bounds.width,
        40,
        "old wide geometry survived the resize"
    );
}

#[test]
fn stale_generation_or_identity_is_diagnosed_without_effect() {
    let mut state = committed_state_with_two_regions();
    let proposal = match state.route_activation(5, 5) {
        SurfaceRouteOutcome::Routed(proposal) => proposal,
        other => panic!("expected a routed proposal: {other:?}"),
    };
    assert_eq!(proposal.observed_generation, SurfaceGeneration::INITIAL);
    assert_eq!(proposal.target_id.as_str(), "widgets.slider");
    assert_eq!(proposal.interaction, PointerInteractionClass::Activation);

    // Generation 2 replaces the surface and removes the routed target.
    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    candidate.push_region(region("tabs.bar", 0, 1, 80, 1));
    state.commit(candidate);

    assert_eq!(
        state.validate_proposal(&proposal),
        Err(SurfaceProposalStale::Generation),
        "a generation-1 proposal must not survive a generation-2 surface"
    );

    let current = match state.route_activation(5, 1) {
        SurfaceRouteOutcome::Routed(proposal) => proposal,
        other => panic!("expected a routed proposal: {other:?}"),
    };
    let removed = RoutedProposal {
        observed_generation: current.observed_generation,
        target_id: PointerTargetId::new("widgets.slider"),
        action_id: None,
        interaction: PointerInteractionClass::Activation,
        capture: PointerCaptureTransition::None,
        bounds: PointerRect::new(2, 4, 40, 3),
    };
    assert_eq!(
        state.validate_proposal(&removed),
        Err(SurfaceProposalStale::Target),
        "a removed target must not validate against the current surface"
    );
    assert!(state.validate_proposal(&current).is_ok());
}

#[test]
fn candidate_rejects_duplicate_targets_and_preserves_previous_routing() {
    let mut state = committed_state_with_two_regions();

    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    candidate.push_region(region("widgets.duplicate", 0, 4, 10, 3));
    candidate.push_region(region("widgets.duplicate", 20, 4, 10, 3));

    match state.commit(candidate) {
        CommitOutcome::Rejected(diagnostics) => {
            assert!(
                diagnostics.iter().any(|diagnostic| {
                    diagnostic.code == SurfaceDiagnosticCode::DuplicateTarget
                })
            );
        }
        CommitOutcome::Committed { .. } => {
            panic!("duplicate targets were committed")
        }
    }

    // Previous routing remains unchanged.
    assert!(matches!(
        state.route_activation(5, 5),
        SurfaceRouteOutcome::Routed(_)
    ));
    assert_eq!(
        state.committed().expect("previous surface").generation(),
        SurfaceGeneration::INITIAL
    );
}

#[test]
fn candidate_rejects_out_of_viewport_bounds() {
    let mut state = RetainedSurfaceState::new();
    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    candidate.push_region(region("widgets.overflow", 0, 4, 81, 3));

    match state.commit(candidate) {
        CommitOutcome::Rejected(diagnostics) => assert!(diagnostics.iter().any(|diagnostic| {
            diagnostic.code == SurfaceDiagnosticCode::RegionBoundsOutsideViewport
        })),
        CommitOutcome::Committed { .. } => panic!("out-of-viewport bounds were committed"),
    }
}

#[test]
fn candidate_rejects_invalid_z_order_and_missing_modal_roots() {
    let mut state = RetainedSurfaceState::new();

    // Modal layer under a normal region violates the z-order policy.
    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    candidate.push_region(region("widgets.normal", 0, 4, 10, 3));
    candidate.push_region(
        HitRegion::new("modal.root", PointerRect::new(10, 8, 40, 8), 5)
            .with_capture(HitCapturePolicy::ModalCapture),
    );
    candidate.push_modal_root("modal.root");
    match state.commit(candidate) {
        CommitOutcome::Rejected(diagnostics) => assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == SurfaceDiagnosticCode::InvalidZOrder)
        ),
        CommitOutcome::Committed { .. } => panic!("modal layer under content was committed"),
    }

    // A modal capture region without its declared modal root is invalid.
    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    candidate.push_region(
        HitRegion::new("modal.orphan", PointerRect::new(10, 8, 40, 8), 20)
            .with_capture(HitCapturePolicy::ModalCapture),
    );
    match state.commit(candidate) {
        CommitOutcome::Rejected(diagnostics) => assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == SurfaceDiagnosticCode::ModalCaptureWithoutRoot)
        ),
        CommitOutcome::Committed { .. } => panic!("modal capture without a root was committed"),
    }

    // A declared modal root without a modal capture region is invalid.
    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    candidate.push_region(region("widgets.normal", 0, 4, 10, 3));
    candidate.push_modal_root("modal.missing");
    match state.commit(candidate) {
        CommitOutcome::Rejected(diagnostics) => assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == SurfaceDiagnosticCode::ModalRootWithoutRegion)
        ),
        CommitOutcome::Committed { .. } => panic!("root without a modal region was committed"),
    }

    // A valid modal layer with the top trap declared commits.
    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    candidate.push_region(region("widgets.normal", 0, 4, 10, 3));
    let modal = HitRegion::new("modal.root", PointerRect::new(10, 8, 40, 8), 40)
        .with_capture(HitCapturePolicy::ModalCapture);
    candidate.push_region(modal);
    candidate.push_modal_root("modal.root");
    candidate.set_top_trap("modal.root");
    match state.commit(candidate) {
        CommitOutcome::Committed { .. } => {}
        CommitOutcome::Rejected(diagnostics) => {
            panic!("valid modal candidate was rejected: {diagnostics:?}")
        }
    }
    let surface = state.committed().expect("modal surface");
    assert_eq!(
        surface.modal().top_trap.as_ref().map(|t| t.as_str()),
        Some("modal.root")
    );
}

#[test]
fn candidate_rejects_unbounded_diagnostics() {
    let mut state = RetainedSurfaceState::new();
    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    for index in 0..=MAX_SURFACE_DIAGNOSTICS {
        candidate.push_diagnostic(SurfaceDiagnostic {
            code: SurfaceDiagnosticCode::RegionBoundsOutsideViewport,
            target: None,
            message: format!("diagnostic {index}"),
        });
    }

    match state.commit(candidate) {
        CommitOutcome::Rejected(diagnostics) => assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == SurfaceDiagnosticCode::DiagnosticOverflow)
        ),
        CommitOutcome::Committed { .. } => panic!("unbounded diagnostics were committed"),
    }
}

#[test]
fn capture_binds_target_to_generation_and_cancels_on_removal() {
    let mut state = RetainedSurfaceState::new();
    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    candidate.push_widget_region("widgets.draggable", widget_rect(2, 4, 40, 3));
    candidate.push_widget_region("widgets.bystander", widget_rect(2, 10, 40, 3));
    state.commit(candidate);

    let down = match state.route_activation(5, 5) {
        SurfaceRouteOutcome::Routed(proposal) => proposal,
        other => panic!("expected capture start: {other:?}"),
    };
    assert_eq!(down.capture, PointerCaptureTransition::Start);
    assert_eq!(
        state.capture().map(|captured| captured.target.as_str()),
        Some("widgets.draggable")
    );
    assert_eq!(
        state.capture().map(|captured| captured.observed_generation),
        Some(SurfaceGeneration::INITIAL)
    );

    // A later committed surface removes the drag target.
    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    candidate.push_widget_region("widgets.bystander", widget_rect(2, 10, 40, 3));
    match state.commit(candidate) {
        CommitOutcome::Committed {
            capture_cancelled, ..
        } => assert!(
            capture_cancelled,
            "capture must cancel when its target is removed"
        ),
        CommitOutcome::Rejected(diagnostics) => panic!("valid candidate rejected: {diagnostics:?}"),
    }
    assert!(state.capture().is_none());

    // A stale drag move or release over the bystander must not activate it.
    assert_eq!(
        state.route_drag_update(5, 11),
        SurfaceRouteOutcome::SwallowedAfterCaptureCancel
    );
    assert_eq!(
        state.route_release(5, 11),
        SurfaceRouteOutcome::SwallowedAfterCaptureCancel
    );
    assert!(
        matches!(
            state.route_activation(5, 11),
            SurfaceRouteOutcome::Routed(_)
        ),
        "a fresh press after cancellation routes normally again"
    );
}

#[test]
fn captured_release_routes_to_captured_target_and_releases() {
    let mut state = RetainedSurfaceState::new();
    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    candidate.push_widget_region("widgets.draggable", widget_rect(2, 4, 40, 3));
    candidate.push_widget_region("widgets.bystander", widget_rect(2, 10, 40, 3));
    state.commit(candidate);

    state.route_activation(5, 5);

    // Release over a different region still routes to the captured target.
    let release = match state.route_release(5, 11) {
        SurfaceRouteOutcome::Routed(proposal) => proposal,
        other => panic!("expected captured release: {other:?}"),
    };
    assert_eq!(release.target_id.as_str(), "widgets.draggable");
    assert_eq!(release.interaction, PointerInteractionClass::DragCommit);
    assert!(state.capture().is_none());
}

#[test]
fn hidden_and_disabled_targets_route_to_diagnostics() {
    let mut state = RetainedSurfaceState::new();
    let mut candidate = SurfaceCandidate::new(VIEWPORT);
    candidate.push_region(region("widgets.hidden", 2, 4, 40, 3).with_visible(false));
    candidate.push_region(region("widgets.disabled", 2, 10, 40, 3).with_enabled(false));
    state.commit(candidate);

    assert!(matches!(
        state.route_activation(5, 5),
        SurfaceRouteOutcome::Diagnosed(PointerDiagnostic {
            code: PointerDiagnosticCode::HiddenTarget,
            ..
        })
    ));
    assert!(matches!(
        state.route_activation(5, 11),
        SurfaceRouteOutcome::Diagnosed(PointerDiagnostic {
            code: PointerDiagnosticCode::DisabledTarget,
            ..
        })
    ));
}
