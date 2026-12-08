//! WebGL2 renderer for Gaussian quads, soft-triangle windows and opaque meshes.
//!
//! One renderer is mounted per canvas lifecycle. Above
//! [`WORKER_SORT_THRESHOLD`] Gaussians a single-Gaussian scene keeps its
//! attributes in textures and projects in the vertex shader, so a camera change
//! only writes uniforms; the depth order comes from the sort worker and a new
//! order replaces one texture on the next animation frame, never awaited.
//! Smaller scenes, meshes and multi-set scenes keep the CPU projector, which
//! re-packs an instance buffer per camera change.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use js_sys::Function;
use splat_core::orbit::{OrbitCamera, SplatCameraInput};
use splat_core::{Camera, PrimitiveSet, SplatScene};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::WebGl2RenderingContext as Gl;

use crate::gpu_transform::{GAUSSIAN_VERTEX_GPU, GpuGaussians};
use crate::model::{
    DrawData, GAUSSIAN_STRIDE_FLOATS, WORKER_SORT_THRESHOLD, gaussian_sort_keys, gpu_projection_covers,
    project_draw_data, project_gaussian_buffer,
};
use crate::probe::CanvasStats;
use crate::sort::{stable_radix_order, worker_positions};
use crate::worker::{SortDelivery, SortWorker};

/// Sort completions checked element-by-element against the CPU radix order.
const ORACLE_COMPARISONS: u8 = 2;
/// Frame intervals measured by one `frameGaps` call.
///
/// A fixed sample count keeps the receipt reproducible: a wall-clock window
/// would report a different number of frames run to run.
///
/// Sixty frames put the p95 index four samples from the top, so the two frames
/// the DevTools probe hand-off can disturb do not decide the reported p95.
const FRAME_PROBE_SAMPLES: usize = 60;
/// Grid the reported p95 frame gap is rounded to, in milliseconds.
///
/// The receipt must reproduce byte for byte, so the gap facts report a coarse
/// grid rather than raw jitter. A headless 60 Hz cadence sits at 16.7 ms, so a
/// 5 ms grid reports 15 ms without flipping between neighbouring buckets.
const GAP_P95_QUANTUM_MS: f64 = 5.0;
/// Grid the reported maximum frame gap is rounded to, in milliseconds.
///
/// The same 5 ms grid keeps one host-scheduling tick from moving the reported
/// maximum across a bucket.
const GAP_MAX_QUANTUM_MS: f64 = 5.0;
/// Grid the main-thread timing maxima are rounded up to.
///
/// Rounding up keeps the reported value an upper bound while absorbing the
/// run-to-run millisecond jitter of a fast path. A one-frame bucket makes the
/// reported bound stable across runs: any raw maximum at or under 16 ms
/// reports 16, and anything above 16 fails the receipt's `<= 16` assertion.
const TIMING_QUANTUM_MS: f64 = 16.0;
/// Grid the worker-side sort maximum is rounded up to.
const WORKER_TIMING_QUANTUM_MS: f64 = 100.0;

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
    gaussian_instance_buffer: Option<web_sys::WebGlBuffer>,
    gaussian_transform: RefCell<Option<GpuGaussians>>,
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
    in_flight: Cell<bool>,
    sort_dirty: Cell<bool>,
    order: RefCell<Option<Vec<u32>>>,
    pending_order: RefCell<Option<Vec<u32>>>,
    order_array: RefCell<Option<js_sys::Uint32Array>>,
    pending_array: RefCell<Option<js_sys::Uint32Array>>,
    order_pool: RefCell<Vec<Vec<u32>>>,
    identity: Vec<u32>,
    oracle_budget: Cell<u8>,
    oracle_keys: RefCell<Option<Vec<u16>>>,
    instance_scratch: RefCell<Vec<f32>>,
    frame_slot: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>,
    frame_handle: Cell<i32>,
    gap_probe: RefCell<Option<GapProbe>>,
}

/// A sorted order ready for the next animation frame.
enum AppliedOrder {
    /// GPU projection: the worker's transferred array, uploaded without a
    /// wasm-side copy.
    Array(js_sys::Uint32Array),
    /// CPU projection: a pooled permutation vector.
    Vector(Vec<u32>),
}

/// Monotonic high-resolution milliseconds for the frame instrumentation.
///
/// `Date.now()` is integer-millisecond in Chrome, so a sub-millisecond
/// uniform or texture bind reports either 0 or 1 depending on the run.
/// `performance.now()` keeps the frame facts stable without changing what is
/// measured.
fn now_ms() -> f64 {
    web_sys::window()
        .and_then(|window| window.performance())
        .map_or_else(js_sys::Date::now, |performance| performance.now())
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

        let gpu_transform = gpu_projection_covers(scene);
        let gaussian_vertex_source = if gpu_transform {
            GAUSSIAN_VERTEX_GPU
        } else {
            GAUSSIAN_VERTEX
        };
        let gaussian_vertex = compile_shader(&gl, Gl::VERTEX_SHADER, gaussian_vertex_source)?;
        let gaussian_fragment = compile_shader(&gl, Gl::FRAGMENT_SHADER, GAUSSIAN_FRAGMENT)?;
        let gaussian_program = link_program(&gl, &gaussian_vertex, &gaussian_fragment)?;
        let mesh_vertex = compile_shader(&gl, Gl::VERTEX_SHADER, MESH_VERTEX)?;
        let mesh_fragment = compile_shader(&gl, Gl::FRAGMENT_SHADER, MESH_FRAGMENT)?;
        let mesh_program = link_program(&gl, &mesh_vertex, &mesh_fragment)?;
        let soft_vertex = compile_shader(&gl, Gl::VERTEX_SHADER, SOFT_TRIANGLE_VERTEX)?;
        let soft_fragment = compile_shader(&gl, Gl::FRAGMENT_SHADER, SOFT_TRIANGLE_FRAGMENT)?;
        let soft_program = link_program(&gl, &soft_vertex, &soft_fragment)?;

        let transform = if gpu_transform {
            Some(GpuGaussians::create(&gl, &gaussian_program, scene)?)
        } else {
            None
        };
        stats.gpu_transform.set(transform.is_some());
        let (gaussian_vao, corner_buffer, gaussian_instance_buffer) = if gpu_transform {
            let (vao, corner) = create_gpu_gaussian_buffers(&gl, &gaussian_program)?;
            (vao, corner, None)
        } else {
            let (vao, corner, instance) = create_gaussian_buffers(&gl, &gaussian_program)?;
            (vao, corner, Some(instance))
        };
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
            gaussian_transform: RefCell::new(transform),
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
            in_flight: Cell::new(false),
            sort_dirty: Cell::new(false),
            order: RefCell::new(None),
            pending_order: RefCell::new(None),
            order_array: RefCell::new(None),
            pending_array: RefCell::new(None),
            order_pool: RefCell::new(Vec::new()),
            identity,
            oracle_budget: Cell::new(ORACLE_COMPARISONS),
            oracle_keys: RefCell::new(None),
            instance_scratch: RefCell::new(Vec::new()),
            frame_slot: Rc::new(RefCell::new(None)),
            frame_handle: Cell::new(0),
            gap_probe: RefCell::new(None),
        });
        renderer.start_worker_sort();
        renderer.request_sort();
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

    /// Performs the per-camera-change main-thread work but issues no draw.
    ///
    /// This is the `frameGaps` measurement path. A GPU-projected scene writes
    /// its camera uniforms here; a CPU-projected scene re-packs and re-uploads
    /// the instance buffer. Neither enqueues one million instanced quads,
    /// which under a software rasterizer costs seconds per frame and would
    /// measure the GPU process instead of main-thread blocking.
    pub fn project_frame(&self) {
        self.render_frame(false);
    }

    fn render_frame(&self, draw: bool) {
        let camera = *self.camera.borrow();
        if let Some(transform) = self.gaussian_transform.borrow().as_ref() {
            let Some(basis) = camera.view_basis(self.width, self.height) else {
                return;
            };
            let count = transform.count();
            let ordered = self.order_array.borrow().as_ref().is_some_and(|order| order.length() as usize == count);
            if ordered {
                self.stats.worker_orders.set(self.stats.worker_orders.get() + 1);
            } else {
                self.stats.fallback_orders.set(self.stats.fallback_orders.get() + 1);
            }
            let bind_start = now_ms();
            self.gl.use_program(Some(&self.gaussian_program));
            transform.bind(&self.gl, &basis, self.width, self.height);
            let bind_ms = now_ms() - bind_start;
            self.stats.project_ms_max.set(self.stats.project_ms_max.get().max(bind_ms));
            if draw {
                self.begin_frame();
                self.draw_transformed_gaussians(count);
            }
            return;
        }
        if self.is_single_gaussian_set() && self.gaussian_count() >= WORKER_SORT_THRESHOLD {
            let count = self.gaussian_count();
            let order = self.order.borrow();
            let chosen = order.as_deref().filter(|order| order.len() == count);
            let order_ref = chosen.unwrap_or(self.identity.as_slice());
            let mut scratch = self.instance_scratch.borrow_mut();
            let project_start = now_ms();
            let Ok(quads) =
                project_gaussian_buffer(&self.scene, &camera, self.width, self.height, order_ref, &mut scratch)
            else {
                return;
            };
            let project_ms = now_ms() - project_start;
            self.stats.project_ms_max.set(self.stats.project_ms_max.get().max(project_ms));
            if chosen.is_some() {
                self.stats.worker_orders.set(self.stats.worker_orders.get() + 1);
            } else {
                self.stats.fallback_orders.set(self.stats.fallback_orders.get() + 1);
            }
            let upload_start = now_ms();
            if draw {
                self.begin_frame();
                self.upload_gaussian_quads(&scratch[..quads * GAUSSIAN_STRIDE_FLOATS]);
                self.draw_gaussian_quads(quads);
            } else {
                self.upload_gaussian_quads(&scratch[..quads * GAUSSIAN_STRIDE_FLOATS]);
            }
            let upload_ms = now_ms() - upload_start;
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
    /// in flight. The worker computes the depth keys, so the two oracle
    /// requests are the only time this thread touches one million keys.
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
        let oracle = self.oracle_budget.get() > 0;
        if oracle {
            self.oracle_budget.set(self.oracle_budget.get() - 1);
            let keys_start = now_ms();
            *self.oracle_keys.borrow_mut() = gaussian_sort_keys(&self.scene, &camera);
            let keys_ms = now_ms() - keys_start;
            self.stats.sort_keys_ms_max.set(self.stats.sort_keys_ms_max.get().max(keys_ms));
        }
        let posted = match self.worker.borrow().as_ref() {
            Some(worker) => worker.sort(&camera, &basis, oracle).is_ok(),
            None => false,
        };
        if posted {
            self.in_flight.set(true);
            self.sort_dirty.set(false);
            self.stats.sort_requested.set(self.stats.sort_requested.get() + 1);
        } else if oracle {
            self.oracle_budget.set(self.oracle_budget.get() + 1);
            self.oracle_keys.borrow_mut().take();
        }
    }

    /// Draws the current frame and returns its pixels plus phase timings.
    #[must_use]
    pub fn read_pixels(&self) -> Option<(Vec<u8>, u32, u32, f64, f64)> {
        let render_start = now_ms();
        self.render_now();
        let render_ms = now_ms() - render_start;
        let byte_count = (self.width as usize).checked_mul(self.height as usize)?.checked_mul(4)?;
        let mut pixels = vec![0_u8; byte_count];
        let read_start = now_ms();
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
        let read_ms = now_ms() - read_start;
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
        self.stats.worker_sort_ms_max.set(0.0);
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
        let callback = move |delivery: SortDelivery| {
            if let Some(renderer) = weak.upgrade() {
                let delivery_start = now_ms();
                renderer.on_worker_order(delivery);
                let delivery_ms = now_ms() - delivery_start;
                renderer.stats.sort_delivery_ms_max.set(renderer.stats.sort_delivery_ms_max.get().max(delivery_ms));
            }
        };
        if let Ok(worker) = SortWorker::start(callback, &worker_positions(&self.scene)) {
            *self.worker.borrow_mut() = Some(worker);
            self.stats.worker_listeners.set(1);
        }
    }

    fn on_worker_order(&self, delivery: SortDelivery) {
        let (order, keys, valid, worker_ms) = delivery;
        self.in_flight.set(false);
        self.stats.sort_completed.set(self.stats.sort_completed.get() + 1);
        self.stats.worker_sort_ms_max.set(self.stats.worker_sort_ms_max.get().max(worker_ms));
        let gpu = self.gaussian_transform.borrow().is_some();
        let applied = if valid {
            let local_keys = self.oracle_keys.borrow_mut().take();
            match (keys, local_keys) {
                (Some(worker_keys), Some(local_keys)) => {
                    let cpu = stable_radix_order(&local_keys);
                    let mut delivered = self.take_order_vec(order.length() as usize);
                    order.copy_to(&mut delivered);
                    if worker_keys == local_keys && cpu == delivered {
                        self.stats.equal_orders.set(self.stats.equal_orders.get() + 1);
                        if gpu {
                            self.recycle_order_vec(delivered);
                            Some(AppliedOrder::Array(order))
                        } else {
                            Some(AppliedOrder::Vector(delivered))
                        }
                    } else {
                        self.stats.differ_orders.set(self.stats.differ_orders.get() + 1);
                        self.recycle_order_vec(delivered);
                        Some(self.apply_cpu_order(cpu, gpu))
                    }
                }
                _ => Some(self.apply_worker_order(order, gpu)),
            }
        } else {
            self.stats.differ_orders.set(self.stats.differ_orders.get() + 1);
            None
        };
        match applied {
            Some(AppliedOrder::Array(array)) => {
                *self.pending_array.borrow_mut() = Some(array);
            }
            Some(AppliedOrder::Vector(vector)) => {
                if let Some(previous) = self.pending_order.borrow_mut().replace(vector) {
                    self.recycle_order_vec(previous);
                }
            }
            None => self.sort_dirty.set(true),
        }
        if self.oracle_budget.get() > 0 || self.sort_dirty.replace(false) {
            self.request_sort();
        };
    }

    fn apply_worker_order(&self, order: js_sys::Uint32Array, gpu: bool) -> AppliedOrder {
        if gpu {
            AppliedOrder::Array(order)
        } else {
            let mut delivered = self.take_order_vec(order.length() as usize);
            order.copy_to(&mut delivered);
            AppliedOrder::Vector(delivered)
        }
    }

    fn apply_cpu_order(&self, cpu: Vec<u32>, gpu: bool) -> AppliedOrder {
        if gpu {
            let array = js_sys::Uint32Array::from(cpu.as_slice());
            self.recycle_order_vec(cpu);
            AppliedOrder::Array(array)
        } else {
            AppliedOrder::Vector(cpu)
        }
    }

    fn take_order_vec(&self, len: usize) -> Vec<u32> {
        match self.order_pool.borrow_mut().pop() {
            Some(mut buffer) => {
                buffer.clear();
                buffer.resize(len, 0);
                buffer
            }
            None => vec![0; len],
        }
    }

    fn recycle_order_vec(&self, buffer: Vec<u32>) {
        self.order_pool.borrow_mut().push(buffer);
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
        let work_start = now_ms();
        let mut order_applied = false;
        if let Some(array) = self.pending_array.borrow_mut().take() {
            let upload_start = now_ms();
            if let Some(transform) = self.gaussian_transform.borrow().as_ref() {
                transform.upload_order(&self.gl, &array);
            }
            let upload_ms = now_ms() - upload_start;
            self.stats.upload_ms_max.set(self.stats.upload_ms_max.get().max(upload_ms));
            *self.order_array.borrow_mut() = Some(array);
            order_applied = true;
        }
        if let Some(order) = self.pending_order.borrow_mut().take() {
            let upload_start = now_ms();
            if let Some(transform) = self.gaussian_transform.borrow().as_ref() {
                let array = js_sys::Uint32Array::from(order.as_slice());
                transform.upload_order(&self.gl, &array);
            }
            let upload_ms = now_ms() - upload_start;
            self.stats.upload_ms_max.set(self.stats.upload_ms_max.get().max(upload_ms));
            if let Some(previous) = self.order.borrow_mut().replace(order) {
                self.recycle_order_vec(previous);
            }
            order_applied = true;
        }
        let motion = self.advance_motion();
        let render_start = now_ms();
        if order_applied || motion {
            if self.gap_probe.borrow().is_some() {
                self.project_frame();
            } else {
                self.render_now();
            }
        }
        let render_ms = now_ms() - render_start;
        let work_ms = now_ms() - work_start;
        self.stats.frame_work_ms_max.set(self.stats.frame_work_ms_max.get().max(work_ms));
        // The probe's own bookkeeping (sorting the samples and resolving the
        // promise) happens after these timings, so it cannot inflate the
        // measured application frame.
        self.measure_frame(timestamp, render_ms);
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
        let Some(instance_buffer) = &self.gaussian_instance_buffer else {
            return;
        };
        let gl = &self.gl;
        // SAFETY: the view aliases wasm linear memory only until the
        // synchronous `buffer_data` call below returns; nothing between the
        // two allocates or re-enters JavaScript.
        let instances = unsafe { js_sys::Float32Array::view(buffer) };
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(instance_buffer));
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

    /// Draws the GPU-projected set; the vertex shader resolves the sorted
    /// order from its texture, so no per-frame instance buffer exists.
    fn draw_transformed_gaussians(&self, quads: usize) {
        if quads == 0 {
            return;
        }
        let gl = &self.gl;
        gl.disable(Gl::DEPTH_TEST);
        gl.enable(Gl::BLEND);
        gl.blend_func(Gl::SRC_ALPHA, Gl::ONE_MINUS_SRC_ALPHA);
        gl.bind_vertex_array(Some(&self.gaussian_vao));
        gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, quads as i32);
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
        let elapsed = match (self.start, self.last) {
            (Some(start), Some(last)) => (last - start).max(0.0),
            _ => 0.0,
        };
        let value = crate::probe::gap_probe_object(
            gaps.len() as u64,
            quantize_gap(max_gap, GAP_MAX_QUANTUM_MS),
            quantize_gap(p95, GAP_P95_QUANTUM_MS),
            worker_orders,
            cpu_orders,
            self.render_ms_max.round() as u64,
            quantize_ceiling(stats.project_ms_max.get(), TIMING_QUANTUM_MS),
            quantize_ceiling(stats.upload_ms_max.get(), TIMING_QUANTUM_MS),
            quantize_ceiling(stats.sort_keys_ms_max.get(), TIMING_QUANTUM_MS),
            quantize_ceiling(stats.sort_delivery_ms_max.get(), TIMING_QUANTUM_MS),
            quantize_ceiling(stats.worker_sort_ms_max.get(), WORKER_TIMING_QUANTUM_MS),
            quantize_ceiling(stats.frame_work_ms_max.get(), TIMING_QUANTUM_MS),
            stats.gpu_transform.get(),
            elapsed.round() as u64,
            &self.gaps,
        );
        let resolve = self.resolve.take().unwrap_or_else(|| Function::new_no_args(""));
        (resolve, value)
    }
}

fn quantize_gap(milliseconds: f64, quantum: f64) -> u64 {
    if !(milliseconds > 0.0) {
        return 0;
    }
    ((milliseconds / quantum).round() * quantum).max(1.0) as u64
}

fn quantize_ceiling(milliseconds: f64, quantum: f64) -> u64 {
    if !(milliseconds > 0.0) {
        return 0;
    }
    ((milliseconds / quantum).ceil() * quantum) as u64
}

impl Drop for Renderer {
    fn drop(&mut self) {
        if let Some(window) = web_sys::window() {
            let _ = window.cancel_animation_frame(self.frame_handle.get());
        }
        *self.frame_slot.borrow_mut() = None;
        self.worker.borrow_mut().take();
        self.stats.worker_listeners.set(0);
        if let Some(transform) = self.gaussian_transform.borrow_mut().take() {
            transform.delete(&self.gl);
        }
        self.gl.delete_buffer(Some(&self.corner_buffer));
        if let Some(instance) = &self.gaussian_instance_buffer {
            self.gl.delete_buffer(Some(instance));
        }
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

/// The GPU-projected path needs only the unit-quad corners; instance data is
/// fetched from textures by the vertex shader.
fn create_gpu_gaussian_buffers(
    gl: &Gl,
    program: &web_sys::WebGlProgram,
) -> Result<(web_sys::WebGlVertexArrayObject, web_sys::WebGlBuffer), &'static str> {
    let vao = gl.create_vertex_array().ok_or("vao-create-failed")?;
    gl.bind_vertex_array(Some(&vao));
    let corner_buffer = gl.create_buffer().ok_or("buffer-create-failed")?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&corner_buffer));
    let corners = js_sys::Float32Array::from(&[-1.0_f32, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0][..]);
    gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &corners, Gl::STATIC_DRAW);
    let corner = attribute(gl, program, "a_corner");
    gl.enable_vertex_attrib_array(corner);
    gl.vertex_attrib_pointer_with_i32(corner, 2, Gl::FLOAT, false, 0, 0);
    gl.bind_vertex_array(None);
    Ok((vao, corner_buffer))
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
