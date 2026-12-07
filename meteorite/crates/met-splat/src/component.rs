//! Dioxus canvas component for splat scenes.

use std::rc::Rc;

use dioxus::prelude::*;
use splat_core::SplatScene;
use splat_core::orbit::{OrbitCamera, SplatCameraInput};

use crate::fallback;
use crate::model::SplatLifecycle;
use crate::webgl;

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
}

/// A canvas that renders a splat scene through WebGL2 or Canvas 2D.
///
/// Arrow keys orbit, `+`/`-` zoom, and `r` resets the camera. The effect
/// remounts the renderer whenever the camera or lifecycle changes.
#[component]
pub fn SplatCanvas(props: SplatCanvasProps) -> Element {
    let reduced_motion = props.reduced_motion;
    let lifecycle = use_signal(move || {
        let mut lifecycle = SplatLifecycle::default();
        lifecycle.reduced_motion = reduced_motion;
        lifecycle
    });
    let mut orbit = use_signal(OrbitCamera::default);
    let mut renderer = use_signal(|| None::<Rc<webgl::Renderer>>);

    let scene = props.scene.clone();
    let canvas_id = props.canvas_id.clone();
    let fallback_id = format!("{canvas_id}-fallback");
    let width = props.width;
    let height = props.height;
    let effect_canvas_id = canvas_id.clone();
    let effect_fallback_id = fallback_id.clone();
    use_effect(move || {
        let snapshot = lifecycle();
        let current = orbit();
        let _ = renderer.write().take();
        if !snapshot.mounted || !snapshot.visible || !snapshot.capability_available {
            fallback::set_visible(&effect_canvas_id, false);
            fallback::set_visible(&effect_fallback_id, false);
            return;
        }
        if !snapshot.context_available {
            paint_fallback(&effect_canvas_id, &effect_fallback_id, &scene, &current, width, height);
            return;
        }
        match webgl::Renderer::mount(&effect_canvas_id, &scene, &current, width, height, lifecycle) {
            Ok(mounted) => {
                fallback::set_visible(&effect_canvas_id, true);
                fallback::set_visible(&effect_fallback_id, false);
                renderer.set(Some(mounted));
            }
            Err(_) => {
                paint_fallback(&effect_canvas_id, &effect_fallback_id, &scene, &current, width, height);
            }
        }
    });
    use_drop(move || {
        let _ = renderer.write().take();
    });

    let state = lifecycle().state();
    let scheduling = lifecycle().scheduling();
    let reduced = if reduced_motion { "true" } else { "false" };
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
                aria_label: "Gaussian splat canvas",
                "data-splat-backend": "webgl2",
                onkeydown: move |event: KeyboardEvent| {
                    let key = event.key();
                    let input = match &key {
                        Key::ArrowLeft => Some(SplatCameraInput::Orbit {
                            yaw_delta: -0.15,
                            pitch_delta: 0.0,
                        }),
                        Key::ArrowRight => Some(SplatCameraInput::Orbit {
                            yaw_delta: 0.15,
                            pitch_delta: 0.0,
                        }),
                        Key::ArrowUp => Some(SplatCameraInput::Orbit {
                            yaw_delta: 0.0,
                            pitch_delta: 0.12,
                        }),
                        Key::ArrowDown => Some(SplatCameraInput::Orbit {
                            yaw_delta: 0.0,
                            pitch_delta: -0.12,
                        }),
                        Key::Character(value) if value == "+" || value == "=" => {
                            Some(SplatCameraInput::Zoom { factor: 0.85 })
                        }
                        Key::Character(value) if value == "-" || value == "_" => {
                            Some(SplatCameraInput::Zoom { factor: 1.15 })
                        }
                        Key::Character(value) if value.eq_ignore_ascii_case("r") => {
                            Some(SplatCameraInput::Reset)
                        }
                        _ => None,
                    };
                    if let Some(input) = input {
                        if orbit.write().apply(input) {
                            event.prevent_default();
                        }
                    }
                },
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

fn paint_fallback(
    canvas_id: &str,
    fallback_id: &str,
    scene: &SplatScene,
    orbit: &OrbitCamera,
    width: u32,
    height: u32,
) {
    let _ = fallback::paint_canvas2d(fallback_id, scene, orbit, width, height);
    fallback::set_visible(fallback_id, true);
    fallback::set_visible(canvas_id, false);
}
