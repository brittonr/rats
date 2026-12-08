//! Controlled tiled-render progress fixtures and stories.
//!
//! The application supplies every snapshot and event. The story folds them
//! through the ratcore projection, mounts the production controlled view, and
//! records the typed intents the view emits. The recorded log is the only
//! adapter execution in the fixture; it performs no backend work.

use dioxus::prelude::*;
use met_widgets::RenderProgressView;
use ratcore::render_progress::ArtifactId;
use ratcore::render_progress::ArtifactState;
use ratcore::render_progress::EventSummary;
use ratcore::render_progress::ImageGeometry;
use ratcore::render_progress::RegionArtifact;
use ratcore::render_progress::RegionId;
use ratcore::render_progress::RegionUpdate;
use ratcore::render_progress::RenderEvent;
use ratcore::render_progress::RenderEventPayload;
use ratcore::render_progress::RenderGeneration;
use ratcore::render_progress::RenderId;
use ratcore::render_progress::RenderLimits;
use ratcore::render_progress::RenderPhase;
use ratcore::render_progress::RenderProgress;
use ratcore::render_progress::RenderProgressProjection;
use ratcore::render_progress::RenderSnapshot;
use ratcore::render_progress::SceneGeneration;

/// Selected render identity shared by every fixture.
pub const RENDER_ID: &str = "tile-render";
/// Fixture image width.
pub const IMAGE_WIDTH: u32 = 320;
/// Fixture image height.
pub const IMAGE_HEIGHT: u32 = 180;

/// One deterministic frame-progress state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FixtureState {
    /// Work in progress with one accepted region.
    Rendering,
    /// A sequence gap blocks contiguous admission until a fresh snapshot.
    RetentionGap,
    /// Authoritative completion with full coverage.
    Completed,
    /// Cancellation confirmed with accepted coverage.
    Cancelled,
    /// One accepted region is unavailable and excluded from coverage.
    ArtifactUnavailable,
}

impl FixtureState {
    /// Every fixture, in story order.
    pub const ALL: [Self; 5] = [
        Self::Rendering,
        Self::RetentionGap,
        Self::Completed,
        Self::Cancelled,
        Self::ArtifactUnavailable,
    ];

    /// Stable fixture label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Rendering => "rendering",
            Self::RetentionGap => "retention-gap",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
            Self::ArtifactUnavailable => "artifact-unavailable",
        }
    }

    /// Parses a routed story state. `default` aliases the rendering fixture.
    #[must_use]
    pub fn from_story_state(state: &str) -> Option<Self> {
        match state {
            "default" | "rendering" => Some(Self::Rendering),
            "retention-gap" => Some(Self::RetentionGap),
            "completed" => Some(Self::Completed),
            "cancelled" => Some(Self::Cancelled),
            "artifact-unavailable" => Some(Self::ArtifactUnavailable),
            _ => None,
        }
    }
}

/// Story states exposed by the `render-progress` story.
pub const STORY_STATES: &[&str] = &[
    "default",
    "rendering",
    "retention-gap",
    "completed",
    "cancelled",
    "artifact-unavailable",
];

fn geometry() -> ImageGeometry {
    ImageGeometry::new(IMAGE_WIDTH, IMAGE_HEIGHT).expect("fixture geometry")
}

fn render_id() -> RenderId {
    RenderId::try_new(RENDER_ID).expect("fixture render id")
}

fn generation() -> RenderGeneration {
    RenderGeneration::from_wire(1).expect("fixture generation")
}

fn scene_generation() -> SceneGeneration {
    SceneGeneration::from_wire(2).expect("fixture scene generation")
}

fn region(region_id: &str, x: u32, y: u32, width: u32, height: u32, state: ArtifactState) -> RegionUpdate {
    RegionUpdate {
        region_id: RegionId::try_new(region_id).expect("fixture region id"),
        rect: geometry().rect(x, y, width, height).expect("fixture rect"),
        artifact: Some(RegionArtifact {
            artifact_id: ArtifactId::try_new(format!("artifact-{region_id}")).expect("fixture artifact id"),
            decoded_bytes: 12_000,
            state,
        }),
    }
}

fn event(sequence: u64, payload: RenderEventPayload) -> RenderEvent {
    RenderEvent {
        sequence,
        render_id: render_id(),
        generation: generation(),
        scene_generation: scene_generation(),
        at_ms: sequence * 40,
        payload,
    }
}

fn summary(sequence: u64, label: &str) -> EventSummary {
    EventSummary {
        sequence,
        at_ms: sequence * 40,
        label: label.to_string(),
    }
}

fn snapshot(
    regions: Vec<RegionUpdate>,
    events: Vec<EventSummary>,
    watermark: u64,
    phase: RenderPhase,
    completion_observed: bool,
) -> RenderSnapshot {
    RenderSnapshot {
        render_id: render_id(),
        generation: generation(),
        scene_generation: scene_generation(),
        geometry: geometry(),
        watermark,
        regions,
        events,
        dropped_events: 0,
        phase,
        completion_observed,
    }
}

fn from_snapshot(snapshot: RenderSnapshot) -> RenderProgressProjection {
    RenderProgress::from_snapshot(snapshot, RenderLimits::default())
        .expect("fixture snapshot")
        .projection()
}

/// Folds one fixture state into its checked projection.
#[must_use]
pub fn projection_for(state: FixtureState) -> RenderProgressProjection {
    match state {
        FixtureState::Rendering => from_snapshot(snapshot(
            vec![region("tile-a", 0, 0, 160, 180, ArtifactState::Available)],
            vec![summary(1, "region-accepted:tile-a")],
            1,
            RenderPhase::Rendering,
            false,
        )),
        FixtureState::RetentionGap => {
            let mut progress = RenderProgress::from_snapshot(
                snapshot(Vec::new(), Vec::new(), 0, RenderPhase::Rendering, false),
                RenderLimits::default(),
            )
            .expect("gap fixture snapshot");
            let _gap = progress.apply(event(
                3,
                RenderEventPayload::RegionAccepted(region("tile-c", 0, 0, 10, 10, ArtifactState::Available)),
            ));
            progress.projection()
        }
        FixtureState::Completed => from_snapshot(snapshot(
            vec![
                region("tile-a", 0, 0, 160, 180, ArtifactState::Available),
                region("tile-b", 160, 0, 160, 180, ArtifactState::Available),
            ],
            vec![
                summary(1, "region-accepted:tile-a"),
                summary(2, "region-accepted:tile-b"),
                summary(3, "completion"),
            ],
            3,
            RenderPhase::Completed,
            true,
        )),
        FixtureState::Cancelled => from_snapshot(snapshot(
            vec![region("tile-a", 0, 0, 160, 180, ArtifactState::Available)],
            vec![
                summary(1, "region-accepted:tile-a"),
                summary(2, "phase:cancellation-confirmed"),
            ],
            2,
            RenderPhase::CancelConfirmed,
            false,
        )),
        FixtureState::ArtifactUnavailable => from_snapshot(snapshot(
            vec![
                region("tile-a", 0, 0, 160, 180, ArtifactState::Available),
                region("tile-b", 160, 0, 160, 180, ArtifactState::Expired),
            ],
            vec![
                summary(1, "region-accepted:tile-a"),
                summary(2, "artifact-expired:tile-b"),
            ],
            2,
            RenderPhase::Rendering,
            false,
        )),
    }
}

/// Checked fixture identity for one frame-progress state.
#[must_use]
pub fn fixture_identity(state: FixtureState) -> String {
    let projection = projection_for(state);
    let intents = projection.allowed_intents.iter().map(|kind| kind.label()).collect::<Vec<_>>().join(",");
    format!(
        "{}|render={}|gen={}|scene={}|watermark={}|regions={}|covered={}/{}|completion={}|phase={}|connection={}|artifact={}|intents={}",
        state.label(),
        projection.render_id,
        projection.generation,
        projection.scene_generation,
        projection.watermark,
        projection.regions.len(),
        projection.covered_pixels,
        projection.total_pixels,
        projection.completion.label(),
        projection.phase.label(),
        projection.connection.label(),
        projection.artifact.label(),
        intents,
    )
}

fn intent_log_entry(intent: ratcore::render_progress::RenderIntent) -> String {
    format!(
        "{:?} render={} gen={} scene={}",
        intent.kind, intent.render_id, intent.generation, intent.scene_generation
    )
}

/// Gallery section for the controlled render-progress view.
#[component]
pub fn Demo() -> Element {
    let mut selected = use_signal(|| FixtureState::Rendering);
    let mut effects = use_signal(Vec::<String>::new);
    let state = selected();
    let projection = projection_for(state);
    let identity = fixture_identity(state);
    let effect_list = effects();

    rsx! {
        div { "data-met-showcase-component": "render-progress",
            p {
                role: "status",
                "The application supplies every snapshot and event. The view paints the supplied projection and emits typed intents; the local log is the only adapter execution."
            }
            div { role: "group", "aria-label": "Render progress fixtures",
                for fixture in FixtureState::ALL {
                    button {
                        r#type: "button",
                        class: "met-button",
                        "data-progress-fixture": "{fixture.label()}",
                        "aria-pressed": if fixture == state { "true" } else { "false" },
                        onclick: move |_| {
                            selected.set(fixture);
                            effects.set(Vec::new());
                        },
                        "{fixture.label()}"
                    }
                }
            }
            p { "Fixture identity: ", code { "{identity}" } }
            RenderProgressView {
                key: "{state.label()}",
                projection,
                on_intent: move |intent| effects.write().push(intent_log_entry(intent)),
            }
            p { "Adapter effects (application-owned): {effect_list.len()}" }
            ul { class: "met-render-progress-effect-log",
                for effect in effect_list {
                    li { "{effect}" }
                }
            }
        }
    }
}

/// One isolated frame-progress story.
#[component]
pub fn StoryDemo(state: String) -> Element {
    let fixture = FixtureState::from_story_state(&state).unwrap_or(FixtureState::Rendering);
    let projection = projection_for(fixture);
    let identity = fixture_identity(fixture);
    let mut effects = use_signal(Vec::<String>::new);
    let effect_list = effects();

    rsx! {
        section {
            "data-met-story": "render-progress",
            "data-progress-state": "{fixture.label()}",
            "aria-label": "Render progress {fixture.label()}",
            header {
                h3 { "render-progress@{fixture.label()}" }
                p { "Fixture state {fixture.label()} · {IMAGE_WIDTH}x{IMAGE_HEIGHT}" }
            }
            p { "Fixture identity: ", code { "{identity}" } }
            RenderProgressView {
                key: "{fixture.label()}",
                projection,
                on_intent: move |intent| effects.write().push(intent_log_entry(intent)),
            }
            p { "Adapter effects: {effect_list.len()}" }
            ul { class: "met-render-progress-effect-log",
                for effect in effect_list {
                    li { "{effect}" }
                }
            }
        }
    }
}

/// Story dispatcher used by `StoryPreset`.
#[must_use]
pub fn story_element(story: &str, state: &str) -> Option<Element> {
    if story != "render-progress" {
        return None;
    }
    FixtureState::from_story_state(state)?;
    Some(rsx! { StoryDemo { state: state.to_string() } })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONTRACT: &str = include_str!("../../../../docs/render-progress-contract.md");

    #[test]
    fn fixture_identities_are_pinned() {
        let expected = [
            (
                FixtureState::Rendering,
                "rendering|render=tile-render|gen=1|scene=2|watermark=1|regions=1|covered=28800/57600|completion=awaiting-completion|phase=rendering|connection=connected|artifact=available|intents=cancel,export",
            ),
            (
                FixtureState::RetentionGap,
                "retention-gap|render=tile-render|gen=1|scene=2|watermark=0|regions=0|covered=0/57600|completion=awaiting-completion|phase=rendering|connection=resnapshot-required|artifact=available|intents=request-resnapshot,cancel",
            ),
            (
                FixtureState::Completed,
                "completed|render=tile-render|gen=1|scene=2|watermark=3|regions=2|covered=57600/57600|completion=authoritative-complete|phase=completed|connection=connected|artifact=available|intents=export",
            ),
            (
                FixtureState::Cancelled,
                "cancelled|render=tile-render|gen=1|scene=2|watermark=2|regions=1|covered=28800/57600|completion=awaiting-completion|phase=cancellation-confirmed|connection=connected|artifact=available|intents=export",
            ),
            (
                FixtureState::ArtifactUnavailable,
                "artifact-unavailable|render=tile-render|gen=1|scene=2|watermark=2|regions=2|covered=28800/57600|completion=awaiting-completion|phase=rendering|connection=connected|artifact=unavailable|intents=cancel,export",
            ),
        ];
        for (state, identity) in expected {
            assert_eq!(fixture_identity(state), identity);
        }
    }

    #[test]
    fn the_contract_documents_every_fixture_identity() {
        for state in FixtureState::ALL {
            let row = format!("| `{}` | `{}` |", state.label(), fixture_identity(state));
            assert!(CONTRACT.contains(&row), "render-progress contract is missing fixture row {row}");
        }
    }

    #[test]
    fn story_states_cover_every_fixture_and_alias_the_default() {
        for state in FixtureState::ALL {
            assert!(STORY_STATES.contains(&state.label()), "{} is not a routable story state", state.label());
        }
        assert_eq!(FixtureState::from_story_state("default"), Some(FixtureState::Rendering));
        assert_eq!(FixtureState::from_story_state("rendering"), Some(FixtureState::Rendering));
        assert_eq!(FixtureState::from_story_state("missing"), None);
    }

    #[test]
    fn every_fixture_mounts_the_controlled_view_without_effects_before_input() {
        for state in FixtureState::ALL {
            let mut dom = VirtualDom::new_with_props(
                StoryDemo,
                StoryDemoProps {
                    state: state.label().to_string(),
                },
            );
            let edits = format!("{:?}", dom.rebuild_to_vec().edits);
            assert!(edits.contains("met-render-progress"), "{edits}");
            assert!(edits.contains(state.label()), "{edits}");
            assert!(edits.contains("Adapter effects: 0"), "{edits}");
        }
    }

    #[test]
    fn the_adapter_log_records_only_the_typed_intent_and_bound_generations() {
        let projection = projection_for(FixtureState::RetentionGap);
        let intent = projection
            .intent(ratcore::render_progress::RenderIntentKind::RequestResnapshot)
            .expect("resnapshot intent");
        assert_eq!(intent_log_entry(intent), "RequestResnapshot render=tile-render gen=1 scene=2");
    }

    #[test]
    fn the_gap_fixture_is_reachable_from_a_real_fold() {
        let projection = projection_for(FixtureState::RetentionGap);
        assert_eq!(projection.connection, ratcore::render_progress::ConnectionState::ResnapshotRequired);
        assert!(projection.notices.iter().any(|notice| matches!(
            notice,
            ratcore::render_progress::ProjectionNotice::RetentionGap {
                expected: 1,
                received: 3
            }
        )));
    }
}
