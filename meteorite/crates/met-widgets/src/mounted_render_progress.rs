//! Mounted-browser fixture for the controlled tiled-render progress surface.
//!
//! The fixture owns every fold: it builds snapshots, applies admitted events,
//! replays a snapshot plus watermark, and records the resulting projections.
//! The view never fetches, stores, cancels, exports or paints backend content;
//! the only downstream channel is the typed intent count exposed as a fact.

use dioxus::prelude::*;
use ratcore::render_progress::ApplyOutcome;
use ratcore::render_progress::ArtifactId;
use ratcore::render_progress::ArtifactState;
use ratcore::render_progress::ImageGeometry;
use ratcore::render_progress::RegionArtifact;
use ratcore::render_progress::RegionId;
use ratcore::render_progress::RegionRect;
use ratcore::render_progress::RegionUpdate;
use ratcore::render_progress::RenderEvent;
use ratcore::render_progress::RenderEventPayload;
use ratcore::render_progress::RenderGeneration;
use ratcore::render_progress::RenderId;
use ratcore::render_progress::RenderIntent;
use ratcore::render_progress::RenderLimits;
use ratcore::render_progress::RenderPhase;
use ratcore::render_progress::RenderProgress;
use ratcore::render_progress::RenderProgressProjection;
use ratcore::render_progress::RenderSnapshot;
use ratcore::render_progress::SceneGeneration;

use crate::RenderProgressView;

const FIXTURE_ID: &str = "mounted-render-progress.meteorite.v1";
const RENDER_ID: &str = "render-primary";
const GENERATION: u64 = 1;
const SCENE_GENERATION: u64 = 2;
const WIDTH: u32 = 320;
const HEIGHT: u32 = 180;
const TOTAL_PIXELS: u64 = 57_600;

/// Mounts the caller-folded render progress fixture used by Chromium evidence.
#[component]
pub fn BrowserMountedRenderProgressFixture() -> Element {
    let mut progress = use_signal(primary_state);
    let mut intent_count = use_signal(|| 0_u32);
    let mut last_intent = use_signal(|| "none");
    let facts = use_signal(fixture_facts);
    let projection = progress.read().projection();
    let facts = facts();

    rsx! {
        section {
            id: "mounted-render-progress-runtime-fixture",
            "data-mounted-render-progress-fixture": FIXTURE_ID,
            "data-mounted-render-progress-ready": "true",
            "data-intent-count": "{intent_count}",
            "data-last-intent": last_intent(),
            "data-replay-equal": if facts.replay_equal { "true" } else { "false" },
            "data-replay-covered": "{facts.replay_covered}",
            "data-replay-watermark": "{facts.replay_watermark}",
            "data-stale-outcome": facts.stale_outcome,
            "data-stale-watermark": "{facts.stale_watermark}",
            "data-duplicate-union": "{facts.duplicate_union}",
            "data-total-pixels": "{TOTAL_PIXELS}",

            h2 { "Mounted render progress" }

            div { id: "mounted-render-primary", "data-render-scenario": "primary",
                RenderProgressView {
                    projection,
                    on_intent: move |intent: RenderIntent| {
                        intent_count += 1;
                        last_intent.set(intent_label(&intent));
                    },
                }
            }

            div { id: "mounted-render-controls", role: "group", "aria-label": "Mounted render fixtures",
                button {
                    id: "mounted-render-duplicate",
                    r#type: "button",
                    onclick: move |_| {
                        let mut value = progress.write();
                        let update = region("tile-a", 0, 0, 160, 90, ArtifactState::Available);
                        let sequence = value.watermark() + 1;
                        let _ = value.apply(event(
                            sequence,
                            SCENE_GENERATION,
                            40,
                            RenderEventPayload::RegionAccepted(update),
                        ));
                    },
                    "Deliver duplicate region"
                }
                button {
                    id: "mounted-render-duplicate-event",
                    r#type: "button",
                    onclick: move |_| {
                        let mut value = progress.write();
                        let _ = value.apply(event(
                            1,
                            SCENE_GENERATION,
                            10,
                            RenderEventPayload::RegionAccepted(region(
                                "tile-b",
                                160,
                                0,
                                160,
                                90,
                                ArtifactState::Available,
                            )),
                        ));
                    },
                    "Deliver duplicate event"
                }
                button {
                    id: "mounted-render-stale",
                    r#type: "button",
                    onclick: move |_| {
                        let mut value = progress.write();
                        let sequence = value.watermark() + 1;
                        let _ = value.apply(event(
                            sequence,
                            SCENE_GENERATION + 1,
                            50,
                            RenderEventPayload::RegionAccepted(region(
                                "tile-late",
                                0,
                                90,
                                160,
                                90,
                                ArtifactState::Available,
                            )),
                        ));
                    },
                    "Deliver superseded scene pixels"
                }
                for phase in [
                    ("rendering", RenderPhase::Rendering),
                    ("cancelling", RenderPhase::Cancelling),
                    ("acknowledged", RenderPhase::CancelAcknowledged),
                    ("failed", RenderPhase::Failed),
                    ("uncertain", RenderPhase::Uncertain),
                    ("confirmed", RenderPhase::CancelConfirmed),
                    ("completed", RenderPhase::Completed),
                ] {
                    button {
                        key: "{phase.0}",
                        id: "mounted-render-phase-{phase.0}",
                        r#type: "button",
                        "data-render-phase-target": phase.1.label(),
                        onclick: {
                            let phase = phase.1;
                            move |_| progress.write().observe_phase(phase)
                        },
                        "Phase {phase.0}"
                    }
                }
                button {
                    id: "mounted-render-reset",
                    r#type: "button",
                    onclick: move |_| progress.set(primary_state()),
                    "Reset primary fold"
                }
            }

            div { id: "mounted-render-gap", "data-render-scenario": "retention-gap",
                RenderProgressView {
                    projection: gap_projection(),
                    on_intent: move |intent: RenderIntent| {
                        intent_count += 1;
                        last_intent.set(intent_label(&intent));
                    },
                }
            }

            div { id: "mounted-render-artifact", "data-render-scenario": "artifact-missing",
                RenderProgressView {
                    projection: artifact_projection(),
                    on_intent: move |intent: RenderIntent| {
                        intent_count += 1;
                        last_intent.set(intent_label(&intent));
                    },
                }
            }

            div { id: "mounted-render-coverage", "data-render-scenario": "coverage-full",
                RenderProgressView {
                    projection: coverage_only_projection(),
                    on_intent: move |intent: RenderIntent| {
                        intent_count += 1;
                        last_intent.set(intent_label(&intent));
                    },
                }
            }

            div { id: "mounted-render-completion", "data-render-scenario": "completion-missing",
                RenderProgressView {
                    projection: completion_missing_projection(),
                    on_intent: move |intent: RenderIntent| {
                        intent_count += 1;
                        last_intent.set(intent_label(&intent));
                    },
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
struct FixtureFacts {
    replay_equal: bool,
    replay_covered: u64,
    replay_watermark: u64,
    stale_outcome: &'static str,
    stale_watermark: u64,
    duplicate_union: u64,
}

fn fixture_facts() -> FixtureFacts {
    let mut uninterrupted = base_state();
    apply_primary_history(&mut uninterrupted);
    apply_phase(&mut uninterrupted, 3, 30, RenderPhase::Retrying);
    let replay_equal_to_uninterrupted = uninterrupted.projection();

    let mut snapshot_source = base_state();
    apply_region(&mut snapshot_source, 1, 10, "tile-b", 160, 0, 160, 90, ArtifactState::Available);
    apply_region(&mut snapshot_source, 2, 20, "tile-a", 0, 0, 160, 90, ArtifactState::Available);
    let restored = RenderProgress::from_snapshot(
        snapshot_source.snapshot(),
        RenderLimits::default(),
    )
    .expect("checked replay snapshot");
    let mut replayed = restored;
    let _ = replayed.apply(event(
        3,
        SCENE_GENERATION,
        30,
        RenderEventPayload::Phase(RenderPhase::Retrying),
    ));
    let replay_projection = replayed.projection();
    let replay_equal = replay_projection == replay_equal_to_uninterrupted;

    let mut duplicate_probe = base_state();
    apply_primary_history(&mut duplicate_probe);
    let before_duplicate = duplicate_probe.projection().covered_pixels;
    let _ = duplicate_probe.apply(event(
        duplicate_probe.watermark() + 1,
        SCENE_GENERATION,
        40,
        RenderEventPayload::RegionAccepted(region(
            "tile-a",
            0,
            0,
            160,
            90,
            ArtifactState::Available,
        )),
    ));
    let duplicate_union = duplicate_probe.projection().covered_pixels;
    debug_assert_eq!(before_duplicate, duplicate_union);

    let mut stale_probe = base_state();
    apply_primary_history(&mut stale_probe);
    let stale_outcome = stale_probe.apply(event(
        stale_probe.watermark() + 1,
        SCENE_GENERATION + 1,
        50,
        RenderEventPayload::RegionAccepted(region(
            "tile-late",
            0,
            90,
            160,
            90,
            ArtifactState::Available,
        )),
    ));

    FixtureFacts {
        replay_equal,
        replay_covered: replay_equal_to_uninterrupted.covered_pixels,
        replay_watermark: replay_equal_to_uninterrupted.watermark,
        stale_outcome: outcome_label(&stale_outcome),
        stale_watermark: stale_probe.watermark(),
        duplicate_union,
    }
}

fn primary_state() -> RenderProgress {
    let mut progress = base_state();
    apply_primary_history(&mut progress);
    progress
}

fn apply_primary_history(progress: &mut RenderProgress) {
    apply_region(progress, 1, 10, "tile-b", 160, 0, 160, 90, ArtifactState::Available);
    apply_region(progress, 2, 20, "tile-a", 0, 0, 160, 90, ArtifactState::Available);
}

fn base_state() -> RenderProgress {
    RenderProgress::from_snapshot(
        RenderSnapshot {
            render_id: render_id(),
            generation: RenderGeneration::from_wire(GENERATION).expect("checked generation"),
            scene_generation: SceneGeneration::from_wire(SCENE_GENERATION).expect("checked scene"),
            geometry: geometry(),
            watermark: 0,
            regions: Vec::new(),
            events: Vec::new(),
            dropped_events: 0,
            phase: RenderPhase::Rendering,
            completion_observed: false,
        },
        RenderLimits::default(),
    )
    .expect("checked base snapshot")
}

fn gap_projection() -> RenderProgressProjection {
    let mut progress = base_state();
    let _ = progress.apply(event(
        3,
        SCENE_GENERATION,
        10,
        RenderEventPayload::RegionAccepted(region(
            "tile-gap",
            0,
            0,
            160,
            90,
            ArtifactState::Available,
        )),
    ));
    progress.projection()
}

fn artifact_projection() -> RenderProgressProjection {
    let mut progress = base_state();
    apply_region(&mut progress, 1, 10, "tile-b", 160, 0, 160, 90, ArtifactState::Available);
    apply_region(&mut progress, 2, 20, "tile-a", 0, 0, 160, 90, ArtifactState::Missing);
    progress.projection()
}

fn coverage_only_projection() -> RenderProgressProjection {
    let mut progress = base_state();
    apply_region(&mut progress, 1, 10, "tile-all", 0, 0, WIDTH, HEIGHT, ArtifactState::Available);
    progress.projection()
}

fn completion_missing_projection() -> RenderProgressProjection {
    let mut progress = base_state();
    apply_region(&mut progress, 1, 10, "tile-half", 0, 0, 160, 180, ArtifactState::Available);
    let _ = progress.apply(event(
        2,
        SCENE_GENERATION,
        20,
        RenderEventPayload::Completion,
    ));
    progress.projection()
}

fn apply_region(
    progress: &mut RenderProgress,
    sequence: u64,
    at_ms: u64,
    id: &str,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    state: ArtifactState,
) {
    let _ = progress.apply(event(
        sequence,
        SCENE_GENERATION,
        at_ms,
        RenderEventPayload::RegionAccepted(region(id, x, y, width, height, state)),
    ));
}

fn apply_phase(progress: &mut RenderProgress, sequence: u64, at_ms: u64, phase: RenderPhase) {
    let _ = progress.apply(event(
        sequence,
        SCENE_GENERATION,
        at_ms,
        RenderEventPayload::Phase(phase),
    ));
}

fn event(
    sequence: u64,
    scene_generation: u64,
    at_ms: u64,
    payload: RenderEventPayload,
) -> RenderEvent {
    RenderEvent {
        sequence,
        render_id: render_id(),
        generation: RenderGeneration::from_wire(GENERATION).expect("checked generation"),
        scene_generation: SceneGeneration::from_wire(scene_generation).expect("checked scene"),
        at_ms,
        payload,
    }
}

fn region(
    id: &str,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    state: ArtifactState,
) -> RegionUpdate {
    RegionUpdate {
        region_id: RegionId::try_new(id).expect("checked region"),
        rect: RegionRect {
            x,
            y,
            width,
            height,
        },
        artifact: Some(RegionArtifact {
            artifact_id: ArtifactId::try_new(format!("artifact-{id}")).expect("checked artifact"),
            decoded_bytes: u64::from(width) * u64::from(height) * 2,
            state,
        }),
    }
}

fn render_id() -> RenderId {
    RenderId::try_new(RENDER_ID).expect("checked render")
}

fn geometry() -> ImageGeometry {
    ImageGeometry::new(WIDTH, HEIGHT).expect("checked geometry")
}

fn outcome_label(outcome: &ApplyOutcome) -> &'static str {
    match outcome {
        ApplyOutcome::Applied => "applied",
        ApplyOutcome::DuplicateEvent { .. } => "duplicate-event",
        ApplyOutcome::ForeignRender => "foreign-render",
        ApplyOutcome::StaleGeneration => "stale-generation",
        ApplyOutcome::RetentionGap { .. } => "retention-gap",
        ApplyOutcome::ResnapshotRequired => "resnapshot-required",
        ApplyOutcome::DuplicateRegion { .. } => "duplicate-region",
        ApplyOutcome::ConflictingRegion { .. } => "conflicting-region",
        ApplyOutcome::UnknownRegion { .. } => "unknown-region",
        ApplyOutcome::LimitExceeded(_) => "limit-exceeded",
        ApplyOutcome::InvalidRegion(_) => "invalid-region",
        ApplyOutcome::TimestampRegression => "timestamp-regression",
        ApplyOutcome::RateLimited => "rate-limited",
    }
}

fn intent_label(intent: &RenderIntent) -> &'static str {
    intent.kind.label()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_fold_reports_stable_browser_facts() {
        let facts = fixture_facts();
        assert!(facts.replay_equal);
        assert_eq!(facts.replay_covered, 28_800);
        assert_eq!(facts.replay_watermark, 3);
        assert_eq!(facts.stale_outcome, "stale-generation");
        assert_eq!(facts.stale_watermark, 2);
        assert_eq!(facts.duplicate_union, 28_800);
        assert_eq!(primary_state().projection().covered_pixels, 28_800);
        assert_eq!(primary_state().projection().regions.len(), 2);
    }

    #[test]
    fn distinct_completion_states_are_mounted_distinctly() {
        let coverage = coverage_only_projection();
        assert_eq!(coverage.completion.label(), "coverage-full-awaiting-completion");
        assert_eq!(coverage.covered_pixels, TOTAL_PIXELS);
        let completion = completion_missing_projection();
        assert_eq!(
            completion.completion.label(),
            "authoritative-complete-with-missing-regions"
        );
        assert_eq!(completion.covered_pixels, 28_800);
        assert_ne!(coverage.completion, completion.completion);
    }

    #[test]
    fn unavailable_artifact_is_not_painted() {
        let projection = artifact_projection();
        assert_eq!(projection.artifact.label(), "unavailable");
        assert_eq!(projection.covered_pixels, 14_400);
        assert!(projection.regions.iter().any(|region| !region.painted));
    }
}
