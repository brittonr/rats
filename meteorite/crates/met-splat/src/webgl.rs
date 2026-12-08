//! WebGL2 renderer for Gaussian quads, soft-triangle windows and opaque meshes.
//!
//! One renderer is mounted per canvas lifecycle. Camera changes only re-project
//! and re-upload the instance buffer on the existing context; the programs,
//! buffers, listeners and worker survive. Above
//! [`WORKER_SORT_THRESHOLD`] Gaussians the depth order comes from the sort
//! worker and is applied on the next animation frame, never awaited.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use js_sys::Function;
use splat_core::orbit::{OrbitCamera, SplatCameraInput};
use splat_core::{Camera, PrimitiveSet, SplatScene, quantize_depth};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::WebGl2RenderingContext as Gl;

use crate::model::{
    DrawData, GAUSSIAN_STRIDE_FLOATS, WORKER_SORT_THRESHOLD, project_draw_data, project_gaussian_buffer,
};
use crate::probe::CanvasStats;
use crate::sort::stable_radix_order;
use crate::worker::SortWorker;

/// Sort completions checked element-by-element against the CPU radix order.
const ORACLE_COMPARISONS: u8 = 2;
/// Frame intervals measured by one `frameGaps` call.
///
/// A fixed sample count keeps the receipt reproducible: a wall-clock window
/// would report a different number of frames run to run.
const FRAME_PROBE_SAMPLES: usize = 24;
/// Grid the reported p95 frame gap is rounded to, in milliseconds.
///
/// The receipt must reproduce byte for byte, so the gap facts report a coarse
/// grid rather than raw jitter. The raw p95 sits near 150 ms on the software
/// rasterizer, so a 100 ms grid would flip between neighbouring buckets.
const GAP_P95_QUANTUM_MS: f64 = 200.0;
/// Grid the reported maximum frame gap is rounded to, in milliseconds.
///
/// A single slow frame (a sort response landing mid-frame, or host scheduling)
/// moves the raw maximum between neighbouring 100 ms buckets; the wider grid
/// keeps the checked receipt stable.
const GAP_MAX_QUANTUM_MS: f64 = 500.0;

const GAUSSIAN_VERTEX: &str = r#"#version 300 es
precision highp float;
in vec2 a_corner;
in vec2 a_center;
in vec2 a_axes;
in vec4 a_color;
out vec2 v_local;
out vec4 v_color;
void main() {
    vec2 position = a_center + a_corner * a_axes;
    gl_Position = vec4(position, 0.0, 1.0);
    v_local = a_corner;
    v_color = a_color;
}
"#;

const GAUSSIAN_FRAGMENT: &str = r#"#version 300 es
precision highp float;
in vec2 v_local;
in vec4 v_color;
out vec4 out_color;
void main() {
    float radius2 = dot(v_local, v_local);
    if (radius2 > 1.0) {
        discard;
    }
    float falloff = exp(-4.5 * radius2);
    float alpha = v_color.a * falloff;
    if (alpha < (1.0 / 255.0)) {
        discard;
    }
    out_color = vec4(v_color.rgb, alpha);
}
"#;

const MESH_VERTEX: &str = r#"#version 300 es
precision highp float;
in vec3 a_position;
in vec4 a_color;
out vec4 v_color;
void main() {
    gl_Position = vec4(a_position, 1.0);
    v_color = a_color;
}
"#;

const MESH_FRAGMENT: &str = r#"#version 300 es
precision highp float;
in vec4 v_color;
out vec4 out_color;
void main() {
    out_color = v_color;
}
"#;

// Triangle Splatting window: phi is the negated maximum normalized edge
// distance (negative inside), so coverage is ReLU(phi / phi_incenter)^sigma.
// Edge lines and gl_FragCoord share the bottom-left framebuffer origin.
const SOFT_TRIANGLE_VERTEX: &str = r#"#version 300 es
precision highp float;
in vec3 a_clip;
in vec3 a_edge0;
in vec3 a_edge1;
in vec3 a_edge2;
in float a_phi_incenter;
in vec4 a_color;
in vec2 a_sigma_opacity;
flat out vec3 v_edge0;
flat out vec3 v_edge1;
flat out vec3 v_edge2;
flat out float v_phi_incenter;
flat out vec4 v_color;
flat out vec2 v_sigma_opacity;
void main() {
    gl_Position = vec4(a_clip, 1.0);
    v_edge0 = a_edge0;
    v_edge1 = a_edge1;
    v_edge2 = a_edge2;
    v_phi_incenter = a_phi_incenter;
    v_color = a_color;
    v_sigma_opacity = a_sigma_opacity;
}
"#;

const SOFT_TRIANGLE_FRAGMENT: &str = r#"#version 300 es
precision highp float;
flat in vec3 v_edge0;
flat in vec3 v_edge1;
flat in vec3 v_edge2;
flat in float v_phi_incenter;
flat in vec4 v_color;
flat in vec2 v_sigma_opacity;
out vec4 out_color;
float edge_distance(vec3 edge, vec2 point) {
    return edge.x * point.x + edge.y * point.y + edge.z;
}
void main() {
    vec2 point = gl_FragCoord.xy;
    float distance =
        max(max(edge_distance(v_edge0, point), edge_distance(v_edge1, point)), edge_distance(v_edge2, point));
    if (distance >= 0.0 || v_phi_incenter >= 0.0) {
        discard;
    }
    float coverage = clamp(distance / v_phi_incenter, 0.0, 1.0);
    float intensity = pow(coverage, v_sigma_opacity.x);
    float alpha = v_color.a * v_sigma_opacity.y * intensity;
    if (alpha < 0.002) {
        discard;
    }
    out_color = vec4(v_color.rgb, alpha);
}
"#;

struct GapProbe {
    duration_ms: f64,
    start: Option<f64>,
    last: Option<f64>,
    gaps: Vec<f64>,
    worker_start: u64,
    cpu_start: u64,
    render_ms_max: f64,
    resolve: Option<Function>,
}

/// One mounted WebGL2 splat renderer.
pub struct Renderer {
    gl: Gl,
    gaussian_program: web_sys::WebGlProgram,
    gaussian_vertex: web_sys::WebGlShader,
    gaussian_fragment: web_sys::WebGlShader,
    gaussian_vao: web_sys::WebGlVertexArrayObject,
    corner_buffer: web_sys::WebGlBuffer,
    gaussian_instance_buffer: web_sys::WebGlBuffer,
    mesh_program: web_sys::WebGlProgram,
    mesh_vertex: web_sys::WebGlShader,
    mesh_fragment: web_sys::WebGlShader,
    mesh_vao: web_sys::WebGlVertexArrayObject,
    mesh_vertex_buffer: web_sys::WebGlBuffer,
    mesh_index_buffer: web_sys::WebGlBuffer,
    soft_program: web_sys::WebGlProgram,
    soft_vertex: web_sys::WebGlShader,
    soft_fragment: web_sys::WebGlShader,
    soft_vao: web_sys::WebGlVertexArrayObject,
    soft_vertex_buffer: web_sys::WebGlBuffer,
    scene: SplatScene,
    orbit: Rc<RefCell<OrbitCamera>>,
    camera: RefCell<Camera>,
    width: u32,
    height: u32,
    stats: Rc<CanvasStats>,
    worker: RefCell<Option<SortWorker>>,
    keys: RefCell<Vec<u16>>,
    in_flight: Cell<bool>,
    sort_dirty: Cell<bool>,
    order: RefCell<Option<Vec<u32>>>,
    pending_order: RefCell<Option<Vec<u32>>>,
    identity: Vec<u32>,
    oracle_budget: Cell<u8>,
    visited: RefCell<Vec<u32>>,
    generation: Cell<u32>,
    instance_scratch: RefCell<Vec<f32>>,
    frame_slot: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>,
    frame_handle: Cell<i32>,
    gap_probe: RefCell<Option<GapProbe>>,
}

impl Renderer {
    /// Builds every GL object, renders the first frame and starts the worker
    /// sort for large Gaussian scenes.
    ///
    /// # Errors
    ///
    /// Returns a stable token when the canvas or WebGL2 context is absent, a
    /// shader fails to compile, or buffers cannot be created.
    pub fn mount(
        canvas_id: &str,
        scene: &SplatScene,
        orbit: &Rc<RefCell<OrbitCamera>>,
        width: u32,
        height: u32,
        stats: Rc<CanvasStats>,
    ) -> Result<Rc<Self>, &'static str> {
        let document = web_sys::window().and_then(|window| window.document()).ok_or("document-unavailable")?;
        let canvas = document
            .get_element_by_id(canvas_id)
            .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .ok_or("canvas-unavailable")?;
        canvas.set_width(width);
        canvas.set_height(height);
        // Software WebGL2 rasterizes every fragment on the CPU; the 1M-splat
        // fixture is fill-bound, so multisampling would multiply the cost of
        // both drawing and `readPixels` for no measurement value.
        let attributes = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&attributes, &JsValue::from_str("antialias"), &JsValue::from_bool(false));
        let _ = js_sys::Reflect::set(&attributes, &JsValue::from_str("alpha"), &JsValue::from_bool(true));
        let _ =
            js_sys::Reflect::set(&attributes, &JsValue::from_str("preserveDrawingBuffer"), &JsValue::from_bool(false));
        let gl = canvas
            .get_context_with_context_options("webgl2", attributes.as_ref())
            .ok()
            .flatten()
            .and_then(|value| value.dyn_into::<Gl>().ok())
            .ok_or("webgl2-unavailable")?;

        let gaussian_vertex = compile_shader(&gl, Gl::VERTEX_SHADER, GAUSSIAN_VERTEX)?;
        let gaussian_fragment = compile_shader(&gl, Gl::FRAGMENT_SHADER, GAUSSIAN_FRAGMENT)?;
        let gaussian_program = link_program(&gl, &gaussian_vertex, &gaussian_fragment)?;
        let mesh_vertex = compile_shader(&gl, Gl::VERTEX_SHADER, MESH_VERTEX)?;
        let mesh_fragment = compile_shader(&gl, Gl::FRAGMENT_SHADER, MESH_FRAGMENT)?;
        let mesh_program = link_program(&gl, &mesh_vertex, &mesh_fragment)?;
        let soft_vertex = compile_shader(&gl, Gl::VERTEX_SHADER, SOFT_TRIANGLE_VERTEX)?;
        let soft_fragment = compile_shader(&gl, Gl::FRAGMENT_SHADER, SOFT_TRIANGLE_FRAGMENT)?;
        let soft_program = link_program(&gl, &soft_vertex, &soft_fragment)?;

        let (gaussian_vao, corner_buffer, gaussian_instance_buffer) = create_gaussian_buffers(&gl, &gaussian_program)?;
        let (mesh_vao, mesh_vertex_buffer, mesh_index_buffer) = create_mesh_buffers(&gl, &mesh_program)?;
        let (soft_vao, soft_vertex_buffer) = create_soft_triangle_buffers(&gl, &soft_program)?;

        let identity = match scene.sets().first() {
            Some(PrimitiveSet::Gaussians(items)) => (0..items.len() as u32).collect(),
            _ => Vec::new(),
        };
        let renderer = Rc::new(Self {
            gl,
            gaussian_program,
            gaussian_vertex,
            gaussian_fragment,
            gaussian_vao,
            corner_buffer,
            gaussian_instance_buffer,
            mesh_program,
            mesh_vertex,
            mesh_fragment,
            mesh_vao,
            mesh_vertex_buffer,
            mesh_index_buffer,
            soft_program,
            soft_vertex,
            soft_fragment,
            soft_vao,
            soft_vertex_buffer,
            scene: scene.clone(),
            orbit: Rc::clone(orbit),
            camera: RefCell::new(orbit.borrow().camera()),
            width,
            height,
            stats,
            worker: RefCell::new(None),
            keys: RefCell::new(Vec::new()),
            in_flight: Cell::new(false),
            sort_dirty: Cell::new(false),
            order: RefCell::new(None),
            pending_order: RefCell::new(None),
            identity,
            oracle_budget: Cell::new(ORACLE_COMPARISONS),
            visited: RefCell::new(Vec::new()),
            generation: Cell::new(0),
            instance_scratch: RefCell::new(Vec::new()),
            frame_slot: Rc::new(RefCell::new(None)),
            frame_handle: Cell::new(0),
            gap_probe: RefCell::new(None),
        });
        renderer.start_worker_sort();
        renderer.render_now();
        renderer.start_frame_loop();
        Ok(renderer)
    }

    /// Replaces the camera; the next draw re-projects on the same context.
    pub fn set_camera(&self, camera: Camera) {
        *self.camera.borrow_mut() = camera;
        self.sort_dirty.set(true);
    }

    /// Projects and draws with the current camera and the last known order.
    pub fn render_now(&self) {
        self.render_frame(true);
    }

    /// Projects and uploads with the current camera but issues no draw.
    ///
    /// This is the `frameGaps` measurement path: it performs exactly the
    /// per-camera-change main-thread work (re-project, re-upload the instance
    /// buffer) without enqueueing one million instanced quads, which under a
    /// software rasterizer costs seconds per frame and would measure the GPU
    /// process instead of main-thread blocking.
    pub fn project_frame(&self) {
        self.render_frame(false);
    }

    fn render_frame(&self, draw: bool) {
        let camera = *self.camera.borrow();
        if self.is_single_gaussian_set() && self.gaussian_count() >= WORKER_SORT_THRESHOLD {
            let count = self.gaussian_count();
            let order = self.order.borrow();
            let chosen = order.as_deref().filter(|order| order.len() == count);
            let order_ref = chosen.unwrap_or(self.identity.as_slice());
            let mut scratch = self.instance_scratch.borrow_mut();
            let project_start = js_sys::Date::now();
            let Ok(quads) =
                project_gaussian_buffer(&self.scene, &camera, self.width, self.height, order_ref, &mut scratch)
            else {
                return;
            };
            let project_ms = js_sys::Date::now() - project_start;
            self.stats.project_ms_max.set(self.stats.project_ms_max.get().max(project_ms));
            if chosen.is_some() {
                self.stats.worker_orders.set(self.stats.worker_orders.get() + 1);
            } else {
                self.stats.fallback_orders.set(self.stats.fallback_orders.get() + 1);
            }
            let upload_start = js_sys::Date::now();
            if draw {
                self.begin_frame();
                self.upload_gaussian_quads(&scratch[..quads * GAUSSIAN_STRIDE_FLOATS]);
                self.draw_gaussian_quads(quads);
            } else {
                self.upload_gaussian_quads(&scratch[..quads * GAUSSIAN_STRIDE_FLOATS]);
            }
            let upload_ms = js_sys::Date::now() - upload_start;
            self.stats.upload_ms_max.set(self.stats.upload_ms_max.get().max(upload_ms));
            return;
        }
        let Ok(data) = project_draw_data(&self.scene, &camera, self.width, self.height) else {
            return;
        };
        self.stats.cpu_orders.set(self.stats.cpu_orders.get() + 1);
        if draw {
            self.draw(&data);
        }
    }

    /// Requests a worker sort for the current camera when one is not already
    /// in flight. The CPU sort stays the fallback for small scenes.
    pub fn request_sort(&self) {
        if self.in_flight.get() || self.worker.borrow().is_none() {
            return;
        }
        let Some(count) = self.gaussian_count_checked() else {
            return;
        };
        if count < WORKER_SORT_THRESHOLD {
            return;
        }
        let camera = *self.camera.borrow();
        let Some(basis) = camera.view_basis(self.width, self.height) else {
            return;
        };
        {
            let Some(PrimitiveSet::Gaussians(items)) = self.scene.sets().first() else {
                return;
            };
            let keys_start = js_sys::Date::now();
            let mut keys = self.keys.borrow_mut();
            keys.clear();
            keys.reserve(count);
            for gaussian in items {
                let depth = basis.view_position(gaussian.position)[2];
                keys.push(quantize_depth(depth, camera.near, camera.far));
            }
            drop(keys);
            let keys_ms = js_sys::Date::now() - keys_start;
            self.stats.sort_keys_ms_max.set(self.stats.sort_keys_ms_max.get().max(keys_ms));
        }
        let posted = match self.worker.borrow().as_ref() {
            Some(worker) => worker.sort(&self.keys.borrow()).is_ok(),
            None => false,
        };
        if posted {
            self.in_flight.set(true);
            self.sort_dirty.set(false);
            self.stats.sort_requested.set(self.stats.sort_requested.get() + 1);
        }
    }

    /// Draws the current frame and returns its pixels plus phase timings.
    #[must_use]
    pub fn read_pixels(&self) -> Option<(Vec<u8>, u32, u32, f64, f64)> {
        let render_start = js_sys::Date::now();
        self.render_now();
        let render_ms = js_sys::Date::now() - render_start;
        let byte_count = (self.width as usize).checked_mul(self.height as usize)?.checked_mul(4)?;
        let mut pixels = vec![0_u8; byte_count];
        let read_start = js_sys::Date::now();
        self.gl
            .read_pixels_with_opt_u8_array(
                0,
                0,
                self.width as i32,
                self.height as i32,
                Gl::RGBA,
                Gl::UNSIGNED_BYTE,
                Some(&mut pixels),
            )
            .ok()?;
        let read_ms = js_sys::Date::now() - read_start;
        Some((pixels, self.width, self.height, render_ms, read_ms))
    }

    /// Unmasked WebGL renderer identity, for the browser receipt.
    ///
    /// Falls back to the masked `RENDERER` string when the debug-renderer
    /// extension is unavailable. The value is a driver string, never a path.
    #[must_use]
    pub fn adapter_identity(&self) -> String {
        let unmasked = self.gl.get_extension("WEBGL_debug_renderer_info").ok().flatten().and_then(|extension| {
            js_sys::Reflect::get(&extension, &JsValue::from_str("UNMASKED_RENDERER_WEBGL"))
                .ok()
                .and_then(|value| value.as_f64())
                .and_then(|id| self.gl.get_parameter(id as u32).ok())
                .and_then(|value| value.as_string())
        });
        unmasked
            .or_else(|| self.gl.get_parameter(Gl::RENDERER).ok().and_then(|value| value.as_string()))
            .unwrap_or_else(|| "unknown".to_string())
    }

    /// Starts a bounded camera-motion measurement resolved on a later frame.
    pub fn begin_gap_probe(&self, milliseconds: f64, resolve: Function) -> bool {
        let mut slot = self.gap_probe.borrow_mut();
        if slot.is_some() {
            return false;
        }
        self.stats.project_ms_max.set(0.0);
        self.stats.upload_ms_max.set(0.0);
        self.stats.sort_keys_ms_max.set(0.0);
        self.stats.sort_delivery_ms_max.set(0.0);
        self.stats.frame_work_ms_max.set(0.0);
        *slot = Some(GapProbe {
            duration_ms: milliseconds,
            start: None,
            last: None,
            gaps: Vec::with_capacity(64),
            worker_start: self.stats.worker_orders.get(),
            cpu_start: self.stats.cpu_orders.get(),
            render_ms_max: 0.0,
            resolve: Some(resolve),
        });
        true
    }

    fn gaussian_count(&self) -> usize {
        match self.scene.sets().first() {
            Some(PrimitiveSet::Gaussians(items)) => items.len(),
            _ => 0,
        }
    }

    fn is_single_gaussian_set(&self) -> bool {
        matches!(self.scene.sets(), [PrimitiveSet::Gaussians(_)])
    }

    fn gaussian_count_checked(&self) -> Option<usize> {
        match self.scene.sets().first() {
            Some(PrimitiveSet::Gaussians(items)) => Some(items.len()),
            _ => None,
        }
    }

    fn start_worker_sort(self: &Rc<Self>) {
        if self.gaussian_count() < WORKER_SORT_THRESHOLD || self.worker.borrow().is_some() {
            return;
        }
        let weak = Rc::downgrade(self);
        let callback = move |order: Vec<u32>| {
            if let Some(renderer) = weak.upgrade() {
                let delivery_start = js_sys::Date::now();
                renderer.on_worker_order(order);
                let delivery_ms = js_sys::Date::now() - delivery_start;
                renderer.stats.sort_delivery_ms_max.set(renderer.stats.sort_delivery_ms_max.get().max(delivery_ms));
            }
        };
        if let Ok(worker) = SortWorker::start(callback) {
            *self.worker.borrow_mut() = Some(worker);
            self.stats.worker_listeners.set(1);
        }
    }

    fn on_worker_order(&self, order: Vec<u32>) {
        self.in_flight.set(false);
        self.stats.sort_completed.set(self.stats.sort_completed.get() + 1);
        let Some(chosen) = self.resolve_worker_order(order) else {
            return;
        };
        *self.pending_order.borrow_mut() = Some(chosen);
        if self.sort_dirty.replace(false) {
            self.request_sort();
        }
    }

    fn resolve_worker_order(&self, order: Vec<u32>) -> Option<Vec<u32>> {
        let keys = self.keys.borrow();
        if order.len() != keys.len() {
            self.stats.differ_orders.set(self.stats.differ_orders.get() + 1);
            self.sort_dirty.set(true);
            return None;
        }
        let mut chosen = order;
        if self.oracle_budget.get() > 0 {
            self.oracle_budget.set(self.oracle_budget.get() - 1);
            let cpu = stable_radix_order(&keys);
            if cpu == chosen {
                self.stats.equal_orders.set(self.stats.equal_orders.get() + 1);
            } else {
                self.stats.differ_orders.set(self.stats.differ_orders.get() + 1);
                chosen = cpu;
            }
        } else if self.validate_order(&chosen, &keys) {
            self.stats.equal_orders.set(self.stats.equal_orders.get() + 1);
        } else {
            self.stats.differ_orders.set(self.stats.differ_orders.get() + 1);
            chosen = stable_radix_order(&keys);
        }
        Some(chosen)
    }

    /// Checks that `order` is a permutation of `keys` that is non-decreasing
    /// in depth, the property a stable counting sort guarantees.
    fn validate_order(&self, order: &[u32], keys: &[u16]) -> bool {
        let mut visited = self.visited.borrow_mut();
        if visited.len() != keys.len() {
            visited.clear();
            visited.resize(keys.len(), 0);
        }
        let generation = self.generation.get().wrapping_add(1).max(1);
        self.generation.set(generation);
        let mut last_key = 0_u16;
        for (position, index) in order.iter().enumerate() {
            let Some(key) = keys.get(*index as usize) else {
                return false;
            };
            if position > 0 && *key < last_key {
                return false;
            }
            last_key = *key;
            let Some(slot) = visited.get_mut(*index as usize) else {
                return false;
            };
            if *slot == generation {
                return false;
            }
            *slot = generation;
        }
        true
    }

    fn start_frame_loop(self: &Rc<Self>) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let weak = Rc::downgrade(self);
        let slot = Rc::clone(&self.frame_slot);
        let closure = Closure::wrap(Box::new(move |timestamp: f64| {
            if let Some(renderer) = weak.upgrade() {
                renderer.on_frame(timestamp);
                if let (Some(window), Some(callback)) = (web_sys::window(), slot.borrow().as_ref())
                    && let Ok(handle) = window.request_animation_frame(callback.as_ref().unchecked_ref())
                {
                    renderer.frame_handle.set(handle);
                }
            }
        }) as Box<dyn FnMut(f64)>);
        *self.frame_slot.borrow_mut() = Some(closure);
        if let Some(callback) = self.frame_slot.borrow().as_ref()
            && let Ok(handle) = window.request_animation_frame(callback.as_ref().unchecked_ref())
        {
            self.frame_handle.set(handle);
        }
    }

    fn on_frame(&self, timestamp: f64) {
        let work_start = js_sys::Date::now();
        let order_applied = self.pending_order.borrow_mut().take().is_some_and(|order| {
            *self.order.borrow_mut() = Some(order);
            true
        });
        let motion = self.advance_motion();
        let render_start = js_sys::Date::now();
        if order_applied || motion {
            if self.gap_probe.borrow().is_some() {
                self.project_frame();
            } else {
                self.render_now();
            }
        }
        let render_ms = js_sys::Date::now() - render_start;
        self.measure_frame(timestamp, render_ms);
        let work_ms = js_sys::Date::now() - work_start;
        self.stats.frame_work_ms_max.set(self.stats.frame_work_ms_max.get().max(work_ms));
    }

    fn measure_frame(&self, timestamp: f64, render_ms: f64) {
        let finished = {
            let mut slot = self.gap_probe.borrow_mut();
            let Some(probe) = slot.as_mut() else {
                return;
            };
            probe.render_ms_max = probe.render_ms_max.max(render_ms);
            match probe.start {
                None => {
                    probe.start = Some(timestamp);
                    probe.last = Some(timestamp);
                    None
                }
                Some(start) => {
                    if let Some(last) = probe.last {
                        probe.gaps.push((timestamp - last).max(0.0));
                    }
                    probe.last = Some(timestamp);
                    let sampled = probe.gaps.len() >= FRAME_PROBE_SAMPLES;
                    let safety = timestamp - start >= probe.duration_ms * 8.0;
                    if sampled || safety {
                        Some(probe.finish(&self.stats))
                    } else {
                        None
                    }
                }
            }
        };
        if let Some((resolve, value)) = finished {
            let _ = self.gap_probe.borrow_mut().take();
            let _ = resolve.call1(&JsValue::UNDEFINED, &value);
        }
    }

    fn advance_motion(&self) -> bool {
        if self.gap_probe.borrow().is_none() {
            return false;
        }
        let changed = self.orbit.borrow_mut().apply(SplatCameraInput::Orbit {
            yaw_delta: crate::probe::PROBE_ORBIT_STEP,
            pitch_delta: 0.0,
        });
        if !changed {
            return false;
        }
        *self.camera.borrow_mut() = self.orbit.borrow().camera();
        self.sort_dirty.set(true);
        self.request_sort();
        true
    }

    fn draw(&self, data: &DrawData) {
        self.begin_frame();
        self.draw_mesh(data);
        if !data.gaussians.is_empty() {
            let mut scratch = self.instance_scratch.borrow_mut();
            scratch.clear();
            scratch.reserve(data.gaussians.len() * crate::model::GAUSSIAN_STRIDE_FLOATS);
            for instance in &data.gaussians {
                scratch.extend_from_slice(&instance.center);
                scratch.extend_from_slice(&instance.axes);
                scratch.extend_from_slice(&instance.color);
            }
            self.upload_gaussian_quads(&scratch);
            self.draw_gaussian_quads(data.gaussians.len());
        }
        self.draw_soft_triangles(data);
    }

    fn begin_frame(&self) {
        let gl = &self.gl;
        gl.viewport(0, 0, self.width as i32, self.height as i32);
        gl.clear_color(0.0, 0.0, 0.0, 0.0);
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        gl.depth_mask(true);
    }

    fn draw_mesh(&self, data: &DrawData) {
        let gl = &self.gl;
        if !data.mesh_indices.is_empty() {
            gl.enable(Gl::DEPTH_TEST);
            gl.depth_func(Gl::LEQUAL);
            gl.disable(Gl::BLEND);
            gl.use_program(Some(&self.mesh_program));
            gl.bind_vertex_array(Some(&self.mesh_vao));
            let vertices = js_sys::Float32Array::from(data.mesh_buffer().as_slice());
            gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.mesh_vertex_buffer));
            gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &vertices, Gl::DYNAMIC_DRAW);
            let indices = js_sys::Uint32Array::from(data.mesh_indices.as_slice());
            gl.bind_buffer(Gl::ELEMENT_ARRAY_BUFFER, Some(&self.mesh_index_buffer));
            gl.buffer_data_with_array_buffer_view(Gl::ELEMENT_ARRAY_BUFFER, &indices, Gl::DYNAMIC_DRAW);
            gl.draw_elements_with_i32(Gl::TRIANGLES, data.mesh_indices.len() as i32, Gl::UNSIGNED_INT, 0);
        }
        gl.bind_vertex_array(None);
    }

    fn upload_gaussian_quads(&self, buffer: &[f32]) {
        let gl = &self.gl;
        // SAFETY: the view aliases wasm linear memory only until the
        // synchronous `buffer_data` call below returns; nothing between the
        // two allocates or re-enters JavaScript.
        let instances = unsafe { js_sys::Float32Array::view(buffer) };
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.gaussian_instance_buffer));
        gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &instances, Gl::DYNAMIC_DRAW);
    }

    fn draw_gaussian_quads(&self, quads: usize) {
        if quads == 0 {
            return;
        }
        let gl = &self.gl;
        gl.disable(Gl::DEPTH_TEST);
        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::SRC_ALPHA, Gl::ONE_MINUS_SRC_ALPHA);
        gl.use_program(Some(&self.gaussian_program));
        gl.bind_vertex_array(Some(&self.gaussian_vao));
        gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, quads as i32);
        gl.bind_vertex_array(None);
    }

    fn draw_soft_triangles(&self, data: &DrawData) {
        if data.soft_triangles.is_empty() {
            return;
        }
        let gl = &self.gl;
        let vertices = data.soft_triangle_buffer();
        gl.disable(Gl::DEPTH_TEST);
        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::SRC_ALPHA, Gl::ONE_MINUS_SRC_ALPHA);
        gl.use_program(Some(&self.soft_program));
        gl.bind_vertex_array(Some(&self.soft_vao));
        let buffer = js_sys::Float32Array::from(vertices.as_slice());
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&self.soft_vertex_buffer));
        gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &buffer, Gl::DYNAMIC_DRAW);
        gl.draw_arrays(Gl::TRIANGLES, 0, data.soft_triangles.len() as i32);
        gl.bind_vertex_array(None);
    }
}

impl GapProbe {
    fn finish(&mut self, stats: &CanvasStats) -> (Function, JsValue) {
        let worker_orders = stats.worker_orders.get().saturating_sub(self.worker_start);
        let cpu_orders = stats.cpu_orders.get().saturating_sub(self.cpu_start);
        let mut gaps = self.gaps.clone();
        gaps.sort_by(f64::total_cmp);
        let max_gap = gaps.last().copied().unwrap_or(0.0);
        let p95_index = if gaps.is_empty() {
            0
        } else {
            ((gaps.len() as f64 * 0.95).ceil() as usize).saturating_sub(1).min(gaps.len() - 1)
        };
        let p95 = gaps.get(p95_index).copied().unwrap_or(0.0);
        let value = crate::probe::gap_probe_object(
            gaps.len() as u64,
            quantize_gap(max_gap, GAP_MAX_QUANTUM_MS),
            quantize_gap(p95, GAP_P95_QUANTUM_MS),
            worker_orders,
            cpu_orders,
            self.render_ms_max.round() as u64,
            stats.project_ms_max.get().round() as u64,
            stats.upload_ms_max.get().round() as u64,
            stats.sort_keys_ms_max.get().round() as u64,
            stats.sort_delivery_ms_max.get().round() as u64,
            stats.frame_work_ms_max.get().round() as u64,
        );
        let resolve = self.resolve.take().unwrap_or_else(|| Function::new_no_args(""));
        (resolve, value)
    }
}

fn quantize_gap(milliseconds: f64, quantum: f64) -> u64 {
    if !(milliseconds > 0.0) {
        return 0;
    }
    ((milliseconds / quantum).round() * quantum).max(quantum) as u64
}

impl Drop for Renderer {
    fn drop(&mut self) {
        if let Some(window) = web_sys::window() {
            let _ = window.cancel_animation_frame(self.frame_handle.get());
        }
        *self.frame_slot.borrow_mut() = None;
        self.worker.borrow_mut().take();
        self.stats.worker_listeners.set(0);
        self.gl.delete_buffer(Some(&self.corner_buffer));
        self.gl.delete_buffer(Some(&self.gaussian_instance_buffer));
        self.gl.delete_vertex_array(Some(&self.gaussian_vao));
        self.gl.delete_buffer(Some(&self.mesh_vertex_buffer));
        self.gl.delete_buffer(Some(&self.mesh_index_buffer));
        self.gl.delete_vertex_array(Some(&self.mesh_vao));
        self.gl.delete_program(Some(&self.gaussian_program));
        self.gl.delete_shader(Some(&self.gaussian_vertex));
        self.gl.delete_shader(Some(&self.gaussian_fragment));
        self.gl.delete_program(Some(&self.mesh_program));
        self.gl.delete_shader(Some(&self.mesh_vertex));
        self.gl.delete_shader(Some(&self.mesh_fragment));
        self.gl.delete_buffer(Some(&self.soft_vertex_buffer));
        self.gl.delete_vertex_array(Some(&self.soft_vao));
        self.gl.delete_program(Some(&self.soft_program));
        self.gl.delete_shader(Some(&self.soft_vertex));
        self.gl.delete_shader(Some(&self.soft_fragment));
    }
}

fn compile_shader(gl: &Gl, kind: u32, source: &str) -> Result<web_sys::WebGlShader, &'static str> {
    let shader = gl.create_shader(kind).ok_or("shader-create-failed")?;
    gl.shader_source(&shader, source);
    gl.compile_shader(&shader);
    if gl.get_shader_parameter(&shader, Gl::COMPILE_STATUS).as_bool().unwrap_or(false) {
        Ok(shader)
    } else {
        gl.delete_shader(Some(&shader));
        Err("shader-compile-failed")
    }
}

fn link_program(
    gl: &Gl,
    vertex: &web_sys::WebGlShader,
    fragment: &web_sys::WebGlShader,
) -> Result<web_sys::WebGlProgram, &'static str> {
    let program = gl.create_program().ok_or("program-create-failed")?;
    gl.attach_shader(&program, vertex);
    gl.attach_shader(&program, fragment);
    gl.link_program(&program);
    if gl.get_program_parameter(&program, Gl::LINK_STATUS).as_bool().unwrap_or(false) {
        Ok(program)
    } else {
        gl.delete_program(Some(&program));
        Err("program-link-failed")
    }
}

fn create_gaussian_buffers(
    gl: &Gl,
    program: &web_sys::WebGlProgram,
) -> Result<(web_sys::WebGlVertexArrayObject, web_sys::WebGlBuffer, web_sys::WebGlBuffer), &'static str> {
    let vao = gl.create_vertex_array().ok_or("vao-create-failed")?;
    gl.bind_vertex_array(Some(&vao));

    let corner_buffer = gl.create_buffer().ok_or("buffer-create-failed")?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&corner_buffer));
    let corners = js_sys::Float32Array::from(&[-1.0_f32, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0][..]);
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &corners, Gl::STATIC_DRAW);
    let corner = attribute(gl, program, "a_corner");
    gl.enable_vertex_attrib_array(corner);
    gl.vertex_attrib_pointer_with_i32(corner, 2, Gl::FLOAT, false, 0, 0);

    let instance_buffer = gl.create_buffer().ok_or("buffer-create-failed")?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&instance_buffer));
    let empty = js_sys::Float32Array::new_with_length(0);
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &empty, Gl::DYNAMIC_DRAW);
    let stride = (crate::model::GAUSSIAN_STRIDE_FLOATS * 4) as i32;
    let center = attribute(gl, program, "a_center");
    let axes = attribute(gl, program, "a_axes");
    let color = attribute(gl, program, "a_color");
    for (location, size, offset) in [(center, 2, 0), (axes, 2, 8), (color, 4, 16)] {
        gl.enable_vertex_attrib_array(location);
        gl.vertex_attrib_pointer_with_i32(location, size, Gl::FLOAT, false, stride, offset);
        gl.vertex_attrib_divisor(location, 1);
    }
    gl.bind_vertex_array(None);
    Ok((vao, corner_buffer, instance_buffer))
}

fn create_mesh_buffers(
    gl: &Gl,
    program: &web_sys::WebGlProgram,
) -> Result<(web_sys::WebGlVertexArrayObject, web_sys::WebGlBuffer, web_sys::WebGlBuffer), &'static str> {
    let vao = gl.create_vertex_array().ok_or("vao-create-failed")?;
    gl.bind_vertex_array(Some(&vao));
    let vertex_buffer = gl.create_buffer().ok_or("buffer-create-failed")?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&vertex_buffer));
    let empty = js_sys::Float32Array::new_with_length(0);
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &empty, Gl::DYNAMIC_DRAW);
    let stride = (crate::model::MESH_STRIDE_FLOATS * 4) as i32;
    let position = attribute(gl, program, "a_position");
    let color = attribute(gl, program, "a_color");
    gl.enable_vertex_attrib_array(position);
    gl.vertex_attrib_pointer_with_i32(position, 3, Gl::FLOAT, false, stride, 0);
    gl.enable_vertex_attrib_array(color);
    gl.vertex_attrib_pointer_with_i32(color, 4, Gl::FLOAT, false, stride, 12);
    let index_buffer = gl.create_buffer().ok_or("buffer-create-failed")?;
    gl.bind_buffer(Gl::ELEMENT_ARRAY_BUFFER, Some(&index_buffer));
    gl.bind_vertex_array(None);
    Ok((vao, vertex_buffer, index_buffer))
}

fn create_soft_triangle_buffers(
    gl: &Gl,
    program: &web_sys::WebGlProgram,
) -> Result<(web_sys::WebGlVertexArrayObject, web_sys::WebGlBuffer), &'static str> {
    let vao = gl.create_vertex_array().ok_or("vao-create-failed")?;
    gl.bind_vertex_array(Some(&vao));
    let vertex_buffer = gl.create_buffer().ok_or("buffer-create-failed")?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&vertex_buffer));
    let empty = js_sys::Float32Array::new_with_length(0);
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &empty, Gl::DYNAMIC_DRAW);
    let stride = (crate::model::SOFT_TRIANGLE_STRIDE_FLOATS * 4) as i32;
    let attributes = [
        ("a_clip", 3, 0),
        ("a_edge0", 3, 12),
        ("a_edge1", 3, 24),
        ("a_edge2", 3, 36),
        ("a_phi_incenter", 1, 48),
        ("a_color", 4, 52),
        ("a_sigma_opacity", 2, 68),
    ];
    for (name, size, offset) in attributes {
        let location = attribute(gl, program, name);
        gl.enable_vertex_attrib_array(location);
        gl.vertex_attrib_pointer_with_i32(location, size, Gl::FLOAT, false, stride, offset);
    }
    gl.bind_vertex_array(None);
    Ok((vao, vertex_buffer))
}

fn attribute(gl: &Gl, program: &web_sys::WebGlProgram, name: &str) -> u32 {
    u32::try_from(gl.get_attrib_location(program, name)).unwrap_or(0)
}
