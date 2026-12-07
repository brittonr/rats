//! Controlled tiled-render progress view.
//!
//! The caller supplies the folded projection. Painting, replay and navigation
//! perform no network, storage or backend work; every control emits one typed
//! intent for the application adapter to authorize and resolve.

use dioxus::prelude::*;
use ratcore::render_progress::RenderIntent;
use ratcore::render_progress::RenderIntentKind;
use ratcore::render_progress::RenderProgressProjection;
use ratcore::render_progress::RegionProjection;

const VIEW_CLASS: &str = "met-render-progress";
const STAGE_CLASS: &str = "met-render-stage";
const REGION_CLASS: &str = "met-render-region";
const UNAVAILABLE_CLASS: &str = "met-render-region--unavailable";
const NOTICE_CLASS: &str = "met-render-notice";
const EVENT_LIMIT: usize = 12;

#[derive(Props, Clone, PartialEq)]
pub struct RenderProgressViewProps {
    /// Caller-folded projection for the selected render.
    pub projection: RenderProgressProjection,
    /// Optional additional class.
    #[props(default)]
    pub class: String,
    /// The application adapter receives typed intents.
    pub on_intent: EventHandler<RenderIntent>,
}

/// One controlled render-progress panel.
#[component]
pub fn RenderProgressView(props: RenderProgressViewProps) -> Element {
    let projection = props.projection;
    let class = join_classes(VIEW_CLASS, &props.class);
    let stage_style = format!(
        "position: relative; width: 100%; aspect-ratio: {} / {}; overflow: hidden; background: var(--met-bg-subtle, #11151a); border: 1px solid var(--met-border, #2a3038);",
        projection.geometry.width(),
        projection.geometry.height()
    );
    let coverage_percent = percent(projection.covered_pixels, projection.total_pixels);
    let event_rows = projection.events.iter().rev().take(EVENT_LIMIT).collect::<Vec<_>>();
    let dropped_events = projection.dropped_events;
    let notices = projection.notices.clone();
    let regions = projection.regions.clone();
    let geometry = projection.geometry;
    let intents = projection.allowed_intents.clone();
    let projection_for_intents = projection.clone();

    rsx! {
        section {
            class: "{class}",
            "data-met-component": "render-progress",
            "data-render-id": "{projection.render_id}",
            "data-generation": "{projection.generation}",
            "data-scene-generation": "{projection.scene_generation}",
            "data-watermark": "{projection.watermark}",
            "data-phase": "{projection.phase.label()}",
            "data-connection": "{projection.connection.label()}",
            "data-completion": "{projection.completion.label()}",
            "data-artifact": "{projection.artifact.label()}",
            "aria-label": "Render progress for {projection.render_id}",

            header { class: "met-render-progress-header",
                h3 { "Render {projection.render_id}" }
                p {
                    class: "met-render-progress-phase",
                    role: "status",
                    "aria-live": "polite",
                    "{projection.phase.label()} · {projection.connection.label()} · {projection.completion.label()}"
                }
            }

            progress {
                class: "met-progress met-render-progress-meter",
                value: "{projection.covered_pixels}",
                max: "{projection.total_pixels}",
                "aria-label": "Accepted coverage",
                "aria-valuetext": "{coverage_percent} of {projection.total_pixels} pixels accepted",
            }
            p { class: "met-render-progress-coverage",
                "{coverage_percent} · {projection.covered_pixels} / {projection.total_pixels} pixels · watermark {projection.watermark}"
            }

            div { class: "{STAGE_CLASS}", style: "{stage_style}", "data-geometry": "{geometry.width()}x{geometry.height()}",
                for region in regions {
                    RegionTile { region, geometry }
                }
            }

            ul { class: "met-sr-only", "aria-label": "Accepted regions",
                for region in &projection.regions {
                    li {
                        "{region.id}: {region.rect.width} by {region.rect.height} at {region.rect.x}, {region.rect.y}; "
                        if region.painted { "painted" } else { "artifact unavailable" }
                    }
                }
            }

            if projection.artifact != ratcore::render_progress::ArtifactAvailability::Available {
                p { class: "{NOTICE_CLASS}", role: "status",
                    "One or more accepted artifacts are unavailable; replacement is required."
                }
            }

            if !notices.is_empty() {
                ul { class: "{NOTICE_CLASS}", "aria-label": "Projection notices",
                    for notice in notices {
                        li { {format!("{notice:?}")} }
                    }
                }
            }

            div { class: "met-render-progress-events",
                h4 { "Recent events" }
                if event_rows.is_empty() {
                    p { "No admitted events." }
                } else {
                    ol { reversed: true,
                        for event in event_rows {
                            li { "data-sequence": "{event.sequence}", "{event.sequence} · {event.label} · {event.at_ms} ms" }
                        }
                    }
                }
                if dropped_events > 0 {
                    p { "Earlier event summaries dropped: {dropped_events}" }
                }
            }

            div { class: "met-render-progress-controls", role: "group", "aria-label": "Render controls",
                for kind in intents {
                    button {
                        r#type: "button",
                        class: "met-button",
                        "data-render-intent": "{kind.label()}",
                        onclick: {
                            let projection = projection_for_intents.clone();
                            move |_| {
                                if let Some(intent) = projection.intent(kind) {
                                    props.on_intent.call(intent);
                                }
                            }
                        },
                        "{intent_label(kind)}"
                    }
                }
            }
        }
    }
}

#[component]
fn RegionTile(region: RegionProjection, geometry: ratcore::render_progress::ImageGeometry) -> Element {
    let class = if region.painted {
        REGION_CLASS.to_string()
    } else {
        format!("{REGION_CLASS} {UNAVAILABLE_CLASS}")
    };
    let style = format!(
        "position: absolute; left: {}; top: {}; width: {}; height: {};",
        percent(u64::from(region.rect.x), u64::from(geometry.width())),
        percent(u64::from(region.rect.y), u64::from(geometry.height())),
        percent(u64::from(region.rect.width), u64::from(geometry.width())),
        percent(u64::from(region.rect.height), u64::from(geometry.height())),
    );
    let artifact = region
        .artifact
        .as_ref()
        .map_or_else(|| "no artifact metadata".to_string(), |artifact| {
            format!("{} · {}", artifact.artifact_id, artifact.state.label())
        });
    let title = format!("{}: {}", region.id, artifact);
    rsx! {
        div {
            class: "{class}",
            style: "{style}",
            "data-region-id": "{region.id}",
            "data-painted": if region.painted { "true" } else { "false" },
            "aria-hidden": "true",
            title: "{title}",
        }
    }
}

fn intent_label(kind: RenderIntentKind) -> &'static str {
    match kind {
        RenderIntentKind::Cancel => "Request cancellation",
        RenderIntentKind::Reconnect => "Reconnect",
        RenderIntentKind::RequestResnapshot => "Request fresh snapshot",
        RenderIntentKind::Export => "Export accepted regions",
    }
}

fn join_classes(base: &str, extra: &str) -> String {
    if extra.is_empty() {
        base.to_string()
    } else {
        format!("{base} {extra}")
    }
}

fn percent(value: u64, total: u64) -> String {
    if total == 0 {
        return "0.00%".to_string();
    }
    let basis_points = value.saturating_mul(10_000) / total;
    format!("{}.{:02}%", basis_points / 100, basis_points % 100)
}

#[cfg(test)]
mod tests {
    use ratcore::render_progress::ArtifactState;
    use ratcore::render_progress::ImageGeometry;
    use ratcore::render_progress::RegionArtifactProjection;
    use ratcore::render_progress::RegionProjection;
    use ratcore::render_progress::RegionRect;
    use ratcore::render_progress::RenderEvent;
    use ratcore::render_progress::RenderEventPayload;
    use ratcore::render_progress::RenderGeneration;
    use ratcore::render_progress::RenderLimits;
    use ratcore::render_progress::RenderPhase;
    use ratcore::render_progress::RenderProgress;
    use ratcore::render_progress::RenderSnapshot;
    use ratcore::render_progress::SceneGeneration;
    use ratcore::render_progress::ArtifactId;
    use ratcore::render_progress::OpaqueId;
    use ratcore::render_progress::RegionId;
    use ratcore::render_progress::RenderId;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    fn id(value: &str) -> OpaqueId {
        OpaqueId::try_new(value).expect("identity")
    }

    fn fixture_projection() -> RenderProgressProjection {
        let geometry = ImageGeometry::new(100, 50).expect("geometry");
        let snapshot = RenderSnapshot {
            render_id: RenderId::try_new("render-1").expect("render"),
            generation: RenderGeneration::from_wire(1).expect("generation"),
            scene_generation: SceneGeneration::from_wire(2).expect("scene"),
            geometry,
            watermark: 0,
            regions: Vec::new(),
            events: Vec::new(),
            dropped_events: 0,
            phase: RenderPhase::Rendering,
            completion_observed: false,
        };
        let mut progress = RenderProgress::from_snapshot(snapshot, RenderLimits::default()).expect("snapshot");
        progress.apply(RenderEvent {
            sequence: 1,
            render_id: RenderId::try_new("render-1").expect("render"),
            generation: RenderGeneration::from_wire(1).expect("generation"),
            scene_generation: SceneGeneration::from_wire(2).expect("scene"),
            at_ms: 10,
            payload: RenderEventPayload::RegionAccepted(ratcore::render_progress::RegionUpdate {
                region_id: RegionId::try_new("tile-a").expect("region"),
                rect: geometry.rect(10, 5, 40, 20).expect("rect"),
                artifact: Some(ratcore::render_progress::RegionArtifact {
                    artifact_id: ArtifactId::try_new("artifact-a").expect("artifact"),
                    decoded_bytes: 3_200,
                    state: ArtifactState::Available,
                }),
            }),
        });
        progress.projection()
    }

    /// One typed effect the application adapter may execute after authorizing
    /// a reducer-made intent. The fake never runs during paint or replay.
    #[derive(Debug, Clone, PartialEq, Eq)]
    enum FakeEffect {
        RequestCancellation { render_id: String, generation: u64 },
        Reconnect { render_id: String, generation: u64 },
        FetchSnapshot { render_id: String, generation: u64, scene_generation: u64 },
        Export { render_id: String, generation: u64 },
    }

    /// Test-only application adapter. It records exactly the effects it was
    /// asked to execute; the view has no other way to reach it.
    #[derive(Default)]
    struct FakeRenderAdapter {
        effects: RefCell<Vec<FakeEffect>>,
        paint_calls: Cell<u32>,
    }

    impl FakeRenderAdapter {
        fn execute(&self, intent: RenderIntent) {
            let render_id = intent.render_id;
            let effect = match intent.kind {
                RenderIntentKind::Cancel => FakeEffect::RequestCancellation { render_id, generation: intent.generation },
                RenderIntentKind::Reconnect => FakeEffect::Reconnect { render_id, generation: intent.generation },
                RenderIntentKind::RequestResnapshot => FakeEffect::FetchSnapshot {
                    render_id,
                    generation: intent.generation,
                    scene_generation: intent.scene_generation,
                },
                RenderIntentKind::Export => FakeEffect::Export { render_id, generation: intent.generation },
            };
            self.effects.borrow_mut().push(effect);
        }

        fn effects(&self) -> Vec<FakeEffect> {
            self.effects.borrow().clone()
        }

        fn effect_count(&self) -> usize {
            self.effects.borrow().len()
        }

        fn record_paint(&self) {
            self.paint_calls.set(self.paint_calls.get() + 1);
        }
    }

    thread_local! {
        static TEST_ADAPTER: RefCell<Option<Rc<FakeRenderAdapter>>> = const { RefCell::new(None) };
    }

    fn install_test_adapter(adapter: Rc<FakeRenderAdapter>) {
        TEST_ADAPTER.with(|slot| {
            *slot.borrow_mut() = Some(adapter);
        });
    }

    fn test_adapter() -> Rc<FakeRenderAdapter> {
        TEST_ADAPTER.with(|slot| slot.borrow().as_ref().expect("installed test adapter").clone())
    }

    fn adapter_harness() -> Element {
        let adapter = test_adapter();
        adapter.record_paint();
        rsx! {
            RenderProgressView {
                projection: fixture_projection(),
                on_intent: move |intent| test_adapter().execute(intent),
            }
        }
    }

    fn gap_projection() -> RenderProgressProjection {
        let geometry = ImageGeometry::new(100, 50).expect("geometry");
        let snapshot = RenderSnapshot {
            render_id: RenderId::try_new("render-1").expect("render"),
            generation: RenderGeneration::from_wire(1).expect("generation"),
            scene_generation: SceneGeneration::from_wire(2).expect("scene"),
            geometry,
            watermark: 0,
            regions: Vec::new(),
            events: Vec::new(),
            dropped_events: 0,
            phase: RenderPhase::Rendering,
            completion_observed: false,
        };
        let mut progress = RenderProgress::from_snapshot(snapshot, RenderLimits::default()).expect("snapshot");
        progress.apply(RenderEvent {
            sequence: 3,
            render_id: RenderId::try_new("render-1").expect("render"),
            generation: RenderGeneration::from_wire(1).expect("generation"),
            scene_generation: SceneGeneration::from_wire(2).expect("scene"),
            at_ms: 10,
            payload: RenderEventPayload::RegionAccepted(ratcore::render_progress::RegionUpdate {
                region_id: RegionId::try_new("tile-c").expect("region"),
                rect: geometry.rect(0, 0, 10, 10).expect("rect"),
                artifact: None,
            }),
        });
        progress.projection()
    }

    fn cancelled_projection() -> RenderProgressProjection {
        let progress = RenderProgress::from_snapshot(
            RenderSnapshot {
                render_id: RenderId::try_new("render-1").expect("render"),
                generation: RenderGeneration::from_wire(1).expect("generation"),
                scene_generation: SceneGeneration::from_wire(2).expect("scene"),
                geometry: ImageGeometry::new(100, 50).expect("geometry"),
                watermark: 0,
                regions: vec![ratcore::render_progress::RegionUpdate {
                    region_id: RegionId::try_new("tile-a").expect("region"),
                    rect: ratcore::render_progress::RegionRect { x: 0, y: 0, width: 10, height: 10 },
                    artifact: Some(ratcore::render_progress::RegionArtifact {
                        artifact_id: ArtifactId::try_new("artifact-a").expect("artifact"),
                        decoded_bytes: 100,
                        state: ArtifactState::Available,
                    }),
                }],
                events: Vec::new(),
                dropped_events: 0,
                phase: RenderPhase::CancelConfirmed,
                completion_observed: false,
            },
            RenderLimits::default(),
        )
        .expect("snapshot");
        progress.projection()
    }

    #[test]
    fn painting_and_replay_never_perform_adapter_effects() {
        let adapter = Rc::new(FakeRenderAdapter::default());
        install_test_adapter(Rc::clone(&adapter));
        let projection = fixture_projection();
        let replayed = projection.clone();
        let mut dom = VirtualDom::new(adapter_harness);
        let edits = format!("{:?}", dom.rebuild_to_vec().edits);

        assert!(edits.contains("met-render-progress"), "{edits}");
        assert_eq!(adapter.effect_count(), 0, "painting executed an adapter effect");
        assert_eq!(adapter.paint_calls.get(), 1);

        let mut progress =
            RenderProgress::from_snapshot(replayed_snapshot(), RenderLimits::default()).expect("snapshot");
        for (sequence, update) in replayed_regions().into_iter().enumerate() {
            progress.apply(RenderEvent {
                sequence: u64::try_from(sequence).expect("sequence") + 1,
                render_id: RenderId::try_new("render-1").expect("render"),
                generation: RenderGeneration::from_wire(1).expect("generation"),
                scene_generation: SceneGeneration::from_wire(2).expect("scene"),
                at_ms: 10,
                payload: RenderEventPayload::RegionAccepted(update),
            });
        }
        assert_eq!(progress.projection(), replayed);
        assert_eq!(adapter.effect_count(), 0, "replay executed an adapter effect");
    }

    fn replayed_snapshot() -> RenderSnapshot {
        RenderSnapshot {
            render_id: RenderId::try_new("render-1").expect("render"),
            generation: RenderGeneration::from_wire(1).expect("generation"),
            scene_generation: SceneGeneration::from_wire(2).expect("scene"),
            geometry: ImageGeometry::new(100, 50).expect("geometry"),
            watermark: 0,
            regions: Vec::new(),
            events: Vec::new(),
            dropped_events: 0,
            phase: RenderPhase::Rendering,
            completion_observed: false,
        }
    }

    fn replayed_regions() -> Vec<ratcore::render_progress::RegionUpdate> {
        let geometry = ImageGeometry::new(100, 50).expect("geometry");
        vec![ratcore::render_progress::RegionUpdate {
            region_id: RegionId::try_new("tile-a").expect("region"),
            rect: geometry.rect(10, 5, 40, 20).expect("rect"),
            artifact: Some(ratcore::render_progress::RegionArtifact {
                artifact_id: ArtifactId::try_new("artifact-a").expect("artifact"),
                decoded_bytes: 3_200,
                state: ArtifactState::Available,
            }),
        }]
    }

    #[test]
    fn the_reducer_owns_allowed_intents_and_the_adapter_only_executes_them() {
        let adapter = FakeRenderAdapter::default();
        let projection = fixture_projection();

        assert_eq!(projection.allowed_intents, vec![RenderIntentKind::Cancel, RenderIntentKind::Export]);
        assert!(projection.intent(RenderIntentKind::Reconnect).is_none());
        assert_eq!(adapter.effect_count(), 0);

        for kind in &projection.allowed_intents {
            let intent = projection.intent(*kind).expect("reducer-authorized intent");
            adapter.execute(intent);
        }

        assert_eq!(
            adapter.effects(),
            vec![
                FakeEffect::RequestCancellation { render_id: "render-1".to_string(), generation: 1 },
                FakeEffect::Export { render_id: "render-1".to_string(), generation: 1 },
            ]
        );
    }

    #[test]
    fn a_retention_gap_narrows_the_intent_set_before_the_adapter_runs() {
        let adapter = FakeRenderAdapter::default();
        let projection = gap_projection();

        assert_eq!(
            projection.allowed_intents,
            vec![RenderIntentKind::RequestResnapshot, RenderIntentKind::Cancel]
        );
        assert!(projection.intent(RenderIntentKind::Export).is_none());
        assert!(projection.intent(RenderIntentKind::Reconnect).is_none());

        for kind in &projection.allowed_intents {
            adapter.execute(projection.intent(*kind).expect("gap intent"));
        }

        assert_eq!(
            adapter.effects(),
            vec![
                FakeEffect::FetchSnapshot {
                    render_id: "render-1".to_string(),
                    generation: 1,
                    scene_generation: 2,
                },
                FakeEffect::RequestCancellation { render_id: "render-1".to_string(), generation: 1 },
            ]
        );
    }

    #[test]
    fn a_cancellation_outcome_removes_the_cancel_intent() {
        let adapter = FakeRenderAdapter::default();
        let projection = cancelled_projection();

        assert_eq!(projection.allowed_intents, vec![RenderIntentKind::Export]);
        assert!(projection.intent(RenderIntentKind::Cancel).is_none());
        for kind in &projection.allowed_intents {
            adapter.execute(projection.intent(*kind).expect("terminal intent"));
        }
        assert_eq!(
            adapter.effects(),
            vec![FakeEffect::Export { render_id: "render-1".to_string(), generation: 1 }]
        );
    }

    #[test]
    fn the_view_paints_accepted_regions_and_only_allowed_controls() {
        fn harness() -> Element {
            rsx! {
                RenderProgressView {
                    projection: fixture_projection(),
                    on_intent: move |_| {},
                }
            }
        }
        let mut dom = VirtualDom::new(harness);
        let edits = format!("{:?}", dom.rebuild_to_vec().edits);

        assert!(edits.contains("met-render-progress"), "{edits}");
        assert!(edits.contains("data-region-id"), "{edits}");
        assert!(edits.contains("tile-a"), "{edits}");
        assert!(edits.contains("request-resnapshot") || edits.contains("Request cancellation"), "{edits}");
        assert!(!edits.contains("Reconnect"), "{edits}");
    }

    #[test]
    fn percent_stays_within_the_stage() {
        assert_eq!(percent(0, 100), "0.00%");
        assert_eq!(percent(50, 100), "50.00%");
        assert_eq!(percent(100, 100), "100.00%");
        assert_eq!(percent(1, 3), "33.33%");
        assert_eq!(percent(0, 0), "0.00%");
    }

    #[test]
    fn projection_helper_types_keep_their_domains() {
        let artifact = RegionArtifactProjection {
            artifact_id: "artifact".to_string(),
            decoded_bytes: 1,
            state: ArtifactState::Expired,
        };
        let region = RegionProjection {
            id: "region".to_string(),
            rect: RegionRect { x: 0, y: 0, width: 1, height: 1 },
            artifact: Some(artifact),
            painted: false,
        };
        assert!(!region.painted);
        assert_eq!(id("x").as_str(), "x");
    }
}
