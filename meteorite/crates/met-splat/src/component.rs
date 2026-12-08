//! Dioxus canvas component for splat scenes.
//!
//! The renderer is mounted once per canvas lifecycle and lives in the canvas
//! registry. A camera change re-projects and re-uploads the instance buffer on
//! the existing WebGL2 context; it never creates a new context, pipeline or
//! listener. Native listeners are attached by the registry, so their number is
//! independent of camera and context churn.

use dioxus::prelude::*;
use splat_core::SplatScene;

use crate::model::SplatLifecycle;
use crate::probe;

/// Props for [`SplatCanvas`].
#[derive(Props, Clone, PartialEq)]
pub struct SplatCanvasProps {
    /// Scene rendered by the canvas.
    pub scene: SplatScene,
    /// DOM id of the primary WebGL2 canvas.
    pub canvas_id: String,
    /// Backing width in pixels.
    pub width: u32,
    /// Backing height in pixels.
    pub height: u32,
    /// Disables automatic motion; the component never auto-orbits, so this is
    /// recorded on the lifecycle and exposed as a data attribute.
    #[props(default)]
    pub reduced_motion: bool,
    /// Fixture label copied to `data-met-splat-fixture` for runtime probes.
    #[props(default)]
    pub fixture_id: String,
}

/// A canvas that renders a splat scene through WebGL2 or Canvas 2D.
///
/// Arrow keys orbit, `+`/`-` zoom, and `r` resets the camera. Space and Enter
/// are consumed so they cannot scroll the page while the canvas is focused.
#[component]
pub fn SplatCanvas(props: SplatCanvasProps) -> Element {
    let reduced_motion = props.reduced_motion;
    let lifecycle = use_signal(move || {
        let mut lifecycle = SplatLifecycle::default();
        lifecycle.reduced_motion = reduced_motion;
        lifecycle
    });
    let scene = props.scene.clone();
    let canvas_id = props.canvas_id.clone();
    let width = props.width;
    let height = props.height;
    let register_id = canvas_id.clone();
    use_effect(move || {
        let _ = probe::register(&register_id, scene.clone(), width, height, lifecycle);
    });
    let drop_id = canvas_id.clone();
    use_drop(move || {
        probe::unregister(&drop_id);
    });

    let state = lifecycle().state();
    let scheduling = lifecycle().scheduling();
    let reduced = if reduced_motion { "true" } else { "false" };
    let fallback_id = format!("{canvas_id}-fallback");
    let fixture = props.fixture_id.clone();
    rsx! {
        div {
            style: "position:relative;display:inline-block",
            "data-splat-state": state,
            "data-splat-scheduling": scheduling,
            "data-splat-reduced-motion": reduced,
            canvas {
                id: canvas_id,
                width: "{width}",
                height: "{height}",
                tabindex: "0",
                role: "application",
                aria_label: "Gaussian splat canvas: arrow keys orbit, plus and minus zoom, r resets",
                aria_keyshortcuts: "ArrowLeft ArrowRight ArrowUp ArrowDown + - r",
                "data-splat-backend": "webgl2",
                "data-met-splat-fixture": fixture,
            }
            canvas {
                id: fallback_id,
                width: "{width}",
                height: "{height}",
                style: "display:none;position:absolute;inset:0",
                "aria-hidden": "true",
                "data-splat-backend": "canvas2d",
            }
        }
    }
}
