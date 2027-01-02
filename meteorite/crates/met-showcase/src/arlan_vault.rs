//! Meteorite adapter seam for the Arlan Vault semantic ports.
//!
//! This surface consumes the real Ratcore projections and exposes their
//! bounded samples as DOM-visible facts. A renderer-owned Canvas/fixed-WebGL
//! shell paints representative output and handles resource lifecycle without
//! claiming per-effect visual parity.

use dioxus::prelude::*;
use met_widgets::Card;
use met_widgets::CardBody;
use met_widgets::CardHeader;
use ratcore::arlan_vault::BrushPathPoint;
use ratcore::arlan_vault::BrushSpec;
use ratcore::arlan_vault::InteractiveContext;
use ratcore::arlan_vault::InteractivePortRequest;
use ratcore::arlan_vault::MaterialCapabilities;
use ratcore::arlan_vault::MaterialParameters;
use ratcore::arlan_vault::MaterialPortContext;
use ratcore::arlan_vault::MaterialPortRequest;
use ratcore::arlan_vault::RasterConfig;
use ratcore::arlan_vault::RasterPortRequest;
use ratcore::arlan_vault::project_interactive_ports;
use ratcore::arlan_vault::project_material_ports;
use ratcore::arlan_vault::project_raster_ports;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VaultContextPhase {
    Ready,
    Lost,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum VaultMountPhase {
    Unmounted,
    Mounted { context: VaultContextPhase },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MotionPreference {
    Full,
    Reduced,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GraphicsCapability {
    Available,
    Denied,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct VaultGraphicsLifecycle {
    phase: VaultMountPhase,
    motion: MotionPreference,
    capability: GraphicsCapability,
    context_generation: u64,
}

impl VaultGraphicsLifecycle {
    const fn new() -> Self {
        Self {
            phase: VaultMountPhase::Mounted {
                context: VaultContextPhase::Ready,
            },
            motion: MotionPreference::Full,
            capability: GraphicsCapability::Available,
            context_generation: 1,
        }
    }

    const fn is_mounted(self) -> bool {
        matches!(self.phase, VaultMountPhase::Mounted { .. })
    }

    const fn state(self) -> &'static str {
        if matches!(self.capability, GraphicsCapability::Denied) {
            "capability-denied"
        } else if matches!(
            self.phase,
            VaultMountPhase::Mounted {
                context: VaultContextPhase::Lost
            }
        ) {
            "context-lost"
        } else if matches!(self.motion, MotionPreference::Reduced) {
            "reduced-motion"
        } else {
            "normal"
        }
    }

    const fn scheduling(self) -> &'static str {
        match (self.phase, self.capability, self.motion) {
            (
                VaultMountPhase::Mounted {
                    context: VaultContextPhase::Ready,
                },
                GraphicsCapability::Available,
                MotionPreference::Full,
            ) => "active",
            _ => "quiescent",
        }
    }

    const fn graphics_status(self) -> &'static str {
        match (self.phase, self.capability) {
            (
                VaultMountPhase::Mounted {
                    context: VaultContextPhase::Lost,
                },
                _,
            ) => "context-lost-static-fallback",
            (
                VaultMountPhase::Mounted {
                    context: VaultContextPhase::Ready,
                },
                GraphicsCapability::Available,
            ) => "graphics-pending",
            _ => "graphics-quiescent",
        }
    }

    fn toggle_reduced_motion(&mut self) {
        self.motion = match self.motion {
            MotionPreference::Full => MotionPreference::Reduced,
            MotionPreference::Reduced => MotionPreference::Full,
        };
    }

    fn toggle_capability(&mut self) {
        self.capability = match self.capability {
            GraphicsCapability::Available => GraphicsCapability::Denied,
            GraphicsCapability::Denied => GraphicsCapability::Available,
        };
    }

    fn context_lost(&mut self) {
        if matches!(self.phase, VaultMountPhase::Mounted { .. }) {
            self.phase = VaultMountPhase::Mounted {
                context: VaultContextPhase::Lost,
            };
        }
    }

    fn context_restored(&mut self) {
        if matches!(
            self.phase,
            VaultMountPhase::Mounted {
                context: VaultContextPhase::Lost
            }
        ) {
            self.context_generation = self.context_generation.saturating_add(1);
            self.phase = VaultMountPhase::Mounted {
                context: VaultContextPhase::Ready,
            };
        }
    }

    fn cleanup(&mut self) {
        self.phase = VaultMountPhase::Unmounted;
    }

    fn remount(&mut self) {
        if matches!(self.phase, VaultMountPhase::Unmounted) {
            self.context_generation = self.context_generation.saturating_add(1);
            // A fresh mount builds a new canvas and GL context (the old handle, with its
            // `webglcontextrestored` listener, was dropped by `cleanup`), so a loss recorded
            // for the previous context cannot carry over.
            self.phase = VaultMountPhase::Mounted {
                context: VaultContextPhase::Ready,
            };
        }
    }
}

#[cfg(target_arch = "wasm32")]
struct VaultWebGlHandle {
    canvas: web_sys::HtmlCanvasElement,
    context: web_sys::WebGlRenderingContext,
    program: web_sys::WebGlProgram,
    vertex: web_sys::WebGlShader,
    fragment: web_sys::WebGlShader,
    lost: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::Event)>,
    restored: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::Event)>,
}

#[cfg(target_arch = "wasm32")]
impl Drop for VaultWebGlHandle {
    fn drop(&mut self) {
        use wasm_bindgen::JsCast as _;

        let _ = self
            .canvas
            .remove_event_listener_with_callback("webglcontextlost", self.lost.as_ref().unchecked_ref());
        let _ = self
            .canvas
            .remove_event_listener_with_callback("webglcontextrestored", self.restored.as_ref().unchecked_ref());
        self.context.delete_program(Some(&self.program));
        self.context.delete_shader(Some(&self.vertex));
        self.context.delete_shader(Some(&self.fragment));
    }
}

#[cfg(target_arch = "wasm32")]
fn mount_vault_graphics(
    cells: &[ratcore::arlan_vault::RasterCell],
    lifecycle: Signal<VaultGraphicsLifecycle>,
) -> Result<VaultWebGlHandle, &'static str> {
    use wasm_bindgen::JsCast as _;
    use web_sys::WebGlRenderingContext as Gl;

    let document = web_sys::window().and_then(|window| window.document()).ok_or("document-unavailable")?;
    let raster = document
        .get_element_by_id("arlan-vault-raster-canvas")
        .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
        .ok_or("raster-canvas-unavailable")?;
    let context = raster
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|value| value.dyn_into::<web_sys::CanvasRenderingContext2d>().ok())
        .ok_or("canvas-2d-unavailable")?;
    context.set_fill_style_str("#10131d");
    context.fill_rect(0.0, 0.0, f64::from(raster.width()), f64::from(raster.height()));
    for cell in cells.iter().take(128) {
        let lightness = 30_u16.saturating_add(cell.value / 20).min(80);
        context.set_fill_style_str(&format!("hsl(220 80% {lightness}%)"));
        context.fill_rect(
            f64::from(cell.x),
            f64::from(cell.y),
            f64::from(cell.size.max(1)),
            f64::from(cell.size.max(1)),
        );
    }
    raster.set_attribute("data-vault-canvas-status", "painted").map_err(|_| "canvas-status-failed")?;

    let canvas = document
        .get_element_by_id("arlan-vault-material-canvas")
        .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
        .ok_or("material-canvas-unavailable")?;
    let gl = canvas
        .get_context("webgl")
        .ok()
        .flatten()
        .and_then(|value| value.dyn_into::<Gl>().ok())
        .ok_or("webgl-unavailable")?;
    let vertex = compile_shader(
        &gl,
        Gl::VERTEX_SHADER,
        "attribute vec2 position; void main(){gl_Position=vec4(position,0.0,1.0);}",
    )?;
    let fragment = compile_shader(
        &gl,
        Gl::FRAGMENT_SHADER,
        "precision mediump float; void main(){gl_FragColor=vec4(0.18,0.35,0.78,1.0);}",
    )?;
    let program = gl.create_program().ok_or("program-create-failed")?;
    gl.attach_shader(&program, &vertex);
    gl.attach_shader(&program, &fragment);
    gl.link_program(&program);
    if !gl.get_program_parameter(&program, Gl::LINK_STATUS).as_bool().unwrap_or(false) {
        gl.delete_program(Some(&program));
        gl.delete_shader(Some(&vertex));
        gl.delete_shader(Some(&fragment));
        return Err("program-link-failed");
    }
    gl.use_program(Some(&program));
    gl.clear_color(0.18, 0.35, 0.78, 1.0);
    gl.clear(Gl::COLOR_BUFFER_BIT);

    let lost_canvas = canvas.clone();
    let mut lost_lifecycle = lifecycle;
    let lost = wasm_bindgen::closure::Closure::wrap(Box::new(move |event: web_sys::Event| {
        event.prevent_default();
        let _ = lost_canvas.set_attribute("data-vault-webgl-status", "context-lost");
        publish_graphics_status("context-lost-static-fallback");
        lost_lifecycle.write().context_lost();
    }) as Box<dyn FnMut(_)>);
    let restored_canvas = canvas.clone();
    let mut restored_lifecycle = lifecycle;
    let restored = wasm_bindgen::closure::Closure::wrap(Box::new(move |_event: web_sys::Event| {
        let _ = restored_canvas.set_attribute("data-vault-webgl-status", "restoring");
        publish_graphics_status("restore-validating-fresh-resources");
        restored_lifecycle.write().context_restored();
    }) as Box<dyn FnMut(_)>);
    canvas
        .add_event_listener_with_callback("webglcontextlost", lost.as_ref().unchecked_ref())
        .map_err(|_| "context-listener-failed")?;
    canvas
        .add_event_listener_with_callback("webglcontextrestored", restored.as_ref().unchecked_ref())
        .map_err(|_| "context-listener-failed")?;
    canvas.set_attribute("data-vault-webgl-status", "mounted").map_err(|_| "webgl-status-failed")?;
    publish_graphics_status("graphics-ready");
    Ok(VaultWebGlHandle {
        canvas,
        context: gl,
        program,
        vertex,
        fragment,
        lost,
        restored,
    })
}

#[cfg(target_arch = "wasm32")]
fn publish_graphics_status(status: &'static str) {
    if let Some(output) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("arlan-vault-graphics-diagnostic"))
    {
        output.set_text_content(Some(status));
    }
}

#[cfg(target_arch = "wasm32")]
fn compile_shader(
    gl: &web_sys::WebGlRenderingContext,
    kind: u32,
    source: &'static str,
) -> Result<web_sys::WebGlShader, &'static str> {
    let shader = gl.create_shader(kind).ok_or("shader-create-failed")?;
    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);
    if gl
        .get_shader_parameter(&shader, web_sys::WebGlRenderingContext::COMPILE_STATUS)
        .as_bool()
        .unwrap_or(false)
    {
        Ok(shader)
    } else {
        gl.delete_shader(Some(&shader));
        Err("shader-compile-failed")
    }
}

#[component]
pub(crate) fn Demo() -> Element {
    let raster = project_raster_ports(
        &RasterPortRequest::PixelBrushes {
            path: vec![
                BrushPathPoint {
                    x: 1,
                    y: 1,
                    progress_per_mille: 0,
                    speed_per_mille: 0,
                },
                BrushPathPoint {
                    x: 28,
                    y: 12,
                    progress_per_mille: 1_000,
                    speed_per_mille: 500,
                },
            ],
            brush: BrushSpec {
                size: 3,
                spacing_per_mille: 500,
                jitter_per_mille: 100,
                scatter_per_mille: 100,
                speed_size_per_mille: 100,
                follow_per_mille: 500,
                hue_drift: 10,
            },
            progress_per_mille: 1_000,
            seed: 7,
        },
        RasterConfig::new(64, 64, 4096).expect("preview budget"),
    );
    let material = project_material_ports(
        &MaterialPortRequest::BlurGlow {
            width: 32,
            height: 16,
            radius: 8,
            intensity_per_mille: 800,
        },
        MaterialPortContext {
            elapsed_millis: 16,
            seed: 7,
            reduced_motion: false,
            content_revision: 1,
        },
        MaterialParameters {
            passes: 2,
            radius: 8,
            bands: 8,
            glyphs: 64,
        },
        MaterialCapabilities {
            css_svg: true,
            canvas: true,
            webgl: false,
            terminal_cells: false,
            reduced_motion: false,
        },
    );
    let interactive = project_interactive_ports(
        &InteractivePortRequest::Squircle {
            width: 32,
            height: 16,
            exponent_per_mille: 400,
            radius: 4,
            segments: 16,
        },
        InteractiveContext {
            revision: 1,
            expected_revision: 1,
            elapsed_millis: 16,
            reduced_motion: false,
        },
    );
    let raster_cells = raster.as_ref().map_or_else(|_| Vec::new(), |frame| frame.cells.clone());
    let raster_count = raster_cells.len();
    let material_count = material.as_ref().map_or(0, |frame| frame.samples.len());
    let interactive_count = interactive.as_ref().map_or(0, |frame| frame.samples.len());
    let mut lifecycle = use_signal(VaultGraphicsLifecycle::new);
    let lifecycle_snapshot = lifecycle();
    let scheduling = lifecycle_snapshot.scheduling();
    let state = lifecycle_snapshot.state();
    let graphics_status = lifecycle_snapshot.graphics_status();
    #[cfg(target_arch = "wasm32")]
    let mut graphics_handle = use_signal(|| None::<VaultWebGlHandle>);
    #[cfg(target_arch = "wasm32")]
    {
        let cells = raster_cells.clone();
        use_effect(move || {
            let snapshot = lifecycle();
            if matches!(
                (snapshot.phase, snapshot.capability),
                (
                    VaultMountPhase::Mounted {
                        context: VaultContextPhase::Lost
                    },
                    GraphicsCapability::Available
                )
            ) {
                return;
            }
            let _ = graphics_handle.write().take();
            if matches!(
                (snapshot.phase, snapshot.capability),
                (
                    VaultMountPhase::Mounted {
                        context: VaultContextPhase::Ready
                    },
                    GraphicsCapability::Available
                )
            ) {
                match mount_vault_graphics(&cells, lifecycle) {
                    Ok(handle) => graphics_handle.set(Some(handle)),
                    Err(error) => publish_graphics_status(error),
                }
            } else {
                publish_graphics_status("graphics-quiescent");
            }
        });
        use_drop(move || {
            let _ = graphics_handle.write().take();
        });
    }

    rsx! {
        section {
            id: "arlan-vault-gallery",
            "data-arlan-vault-adapter": "meteorite",
            "data-arlan-vault-ready": "true",
            "data-arlan-vault-row-count": "{ratcore::arlan_vault::catalog().len()}",
            "data-arlan-vault-state": state,
            "data-arlan-vault-scheduling": scheduling,
            "data-arlan-vault-mounted": if lifecycle_snapshot.is_mounted() { "true" } else { "false" },
            "data-arlan-vault-context-generation": "{lifecycle_snapshot.context_generation}",
            Card {
                CardHeader { "Arlan Vault ports (39)" }
                CardBody {
                    p { "Rust core samples: raster={raster_count}, material={material_count}, interactive={interactive_count}." }
                    p { "Shared identities and controls are exact; DOM/CSS presentation, terminal divergence, resources, and stronger runtime grades remain target-owned." }
                    output {
                        id: "arlan-vault-graphics-diagnostic",
                        "{graphics_status}"
                    }
                    button {
                        id: "arlan-vault-reduced-motion",
                        aria_label: "Toggle reduced motion for Vault effects",
                        onclick: move |_| lifecycle.write().toggle_reduced_motion(),
                        "Reduced motion"
                    }
                    button {
                        id: "arlan-vault-capability",
                        aria_label: "Toggle graphics capability for Vault effects",
                        onclick: move |_| lifecycle.write().toggle_capability(),
                        "Graphics capability"
                    }
                    button {
                        id: "arlan-vault-cleanup",
                        aria_label: "Unmount Vault renderer resources",
                        onclick: move |_| lifecycle.write().cleanup(),
                        "Unmount effects"
                    }
                    if lifecycle_snapshot.is_mounted() {
                        canvas {
                            id: "arlan-vault-raster-canvas",
                            width: "160",
                            height: "80",
                            aria_label: "Pixel brush Canvas projection"
                        }
                        canvas {
                            id: "arlan-vault-material-canvas",
                            width: "160",
                            height: "80",
                            aria_label: "Bounded material WebGL projection"
                        }
                        div {
                            id: "arlan-vault-raster-projection",
                            style: "position:relative;width:160px;height:80px;background:#10131d;overflow:hidden;",
                            aria_label: "Pixel brush semantic projection",
                            for sample in raster_cells.iter().take(128) {
                                span {
                                    style: "position:absolute;width:4px;height:4px;left:{sample.x}px;top:{sample.y}px;background:hsl({sample.value} 80% 65% / {sample.alpha}%);",
                                    aria_hidden: "true",
                                }
                            }
                        }
                        div {
                            id: "arlan-vault-port-rows",
                            for port in ratcore::arlan_vault::catalog() {
                                article {
                                    key: "{port.id}",
                                    "data-vault-fixture-id": port.id,
                                    "data-vault-slug": port.slug,
                                    "data-vault-state": state,
                                    "data-vault-grade": "semantic-only",
                                    h3 { "{port.id}" }
                                    p { "Batch: {port.batch:?}. Reduced motion has a static path. Resources are caller supplied." }
                                    output { "Approximate, static, or unsupported target operations remain visible." }
                                }
                            }
                        }
                    } else {
                        output {
                            id: "arlan-vault-cleanup-marker",
                            "data-arlan-vault-cleanup": "pass",
                            "Vault scheduling and renderer resources are quiescent"
                        }
                        button {
                            id: "arlan-vault-remount",
                            onclick: move |_| lifecycle.write().remount(),
                            "Remount effects"
                        }
                    }
                    output { "data-arlan-vault-status": "bounded projections rendered; unsupported operations remain visible" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use ratcore::arlan_vault::BrushPathPoint;
    use ratcore::arlan_vault::BrushSpec;
    use ratcore::arlan_vault::InteractiveContext;
    use ratcore::arlan_vault::InteractivePortRequest;
    use ratcore::arlan_vault::MaterialCapabilities;
    use ratcore::arlan_vault::MaterialParameters;
    use ratcore::arlan_vault::MaterialPortContext;
    use ratcore::arlan_vault::MaterialPortRequest;
    use ratcore::arlan_vault::RasterConfig;
    use ratcore::arlan_vault::RasterPortRequest;
    use ratcore::arlan_vault::project_interactive_ports;
    use ratcore::arlan_vault::project_material_ports;
    use ratcore::arlan_vault::project_raster_ports;

    use super::VaultGraphicsLifecycle;

    #[test]
    fn graphics_lifecycle_is_quiescent_on_motion_denial_loss_and_cleanup() {
        let mut lifecycle = VaultGraphicsLifecycle::new();
        assert_eq!(lifecycle.scheduling(), "active");
        lifecycle.toggle_reduced_motion();
        assert_eq!(lifecycle.scheduling(), "quiescent");
        lifecycle.toggle_reduced_motion();
        lifecycle.toggle_capability();
        assert_eq!(lifecycle.state(), "capability-denied");
        assert_eq!(lifecycle.scheduling(), "quiescent");
        lifecycle.toggle_capability();
        lifecycle.context_lost();
        assert_eq!(lifecycle.state(), "context-lost");
        assert_eq!(lifecycle.scheduling(), "quiescent");
        lifecycle.context_restored();
        assert_eq!(lifecycle.context_generation, 2);
        lifecycle.cleanup();
        lifecycle.cleanup();
        assert!(!lifecycle.is_mounted());
        lifecycle.remount();
        assert_eq!(lifecycle.context_generation, 3);
    }

    #[test]
    fn remounting_after_a_lost_context_gets_a_fresh_working_context() {
        let mut lifecycle = VaultGraphicsLifecycle::new();
        lifecycle.context_lost();
        lifecycle.cleanup();

        // The remount creates a new canvas and context: the old one's loss must not carry over.
        lifecycle.remount();

        assert_eq!(lifecycle.state(), "normal");
        assert_eq!(lifecycle.scheduling(), "active");
    }

    #[test]
    fn meteorite_adapter_consumes_effect_specific_core_projections() {
        assert_eq!(ratcore::arlan_vault::catalog().len(), 39);
        let raster = project_raster_ports(
            &RasterPortRequest::PixelBrushes {
                path: vec![
                    BrushPathPoint {
                        x: 0,
                        y: 0,
                        progress_per_mille: 0,
                        speed_per_mille: 0,
                    },
                    BrushPathPoint {
                        x: 10,
                        y: 10,
                        progress_per_mille: 1_000,
                        speed_per_mille: 0,
                    },
                ],
                brush: BrushSpec {
                    size: 2,
                    spacing_per_mille: 500,
                    jitter_per_mille: 0,
                    scatter_per_mille: 0,
                    speed_size_per_mille: 0,
                    follow_per_mille: 0,
                    hue_drift: 0,
                },
                progress_per_mille: 1_000,
                seed: 1,
            },
            RasterConfig::new(32, 32, 1024).unwrap(),
        )
        .unwrap();
        assert!(!raster.cells.is_empty());
        let material = project_material_ports(
            &MaterialPortRequest::BlurGlow {
                width: 16,
                height: 16,
                radius: 4,
                intensity_per_mille: 500,
            },
            MaterialPortContext {
                elapsed_millis: 1,
                seed: 1,
                reduced_motion: false,
                content_revision: 1,
            },
            MaterialParameters {
                passes: 1,
                radius: 4,
                bands: 1,
                glyphs: 1,
            },
            MaterialCapabilities {
                css_svg: true,
                canvas: true,
                webgl: false,
                terminal_cells: false,
                reduced_motion: false,
            },
        )
        .unwrap();
        assert!(!material.samples.is_empty());
        let interactive = project_interactive_ports(
            &InteractivePortRequest::Typer {
                grapheme_count: 4,
                grapheme_widths: vec![1; 4],
                progress_per_mille: 500,
            },
            InteractiveContext {
                revision: 1,
                expected_revision: 1,
                elapsed_millis: 1,
                reduced_motion: false,
            },
        )
        .unwrap();
        assert_eq!(interactive.samples.len(), 2);
    }
}
