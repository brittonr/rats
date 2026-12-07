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
