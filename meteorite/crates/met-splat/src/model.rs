//! Renderer-neutral splat canvas model shared by the web and fallback paths.
//!
//! The model projects a scene into the buffer layouts the WebGL2 renderer
//! uploads, selects the backend from capability and context facts, and runs the
//! CPU raster used when WebGL2 is unavailable. Nothing here touches the DOM, a
//! GPU, a clock or an environment variable, so the browser adapter can be
//! exercised through ordinary host tests.

use splat_core::orbit::OrbitCamera;
use splat_core::{
    Camera, PrimitiveSet, RenderOptions, RgbaImage, SplatError, SplatScene, ViewBasis, Viewport, render_scene,
    sort_scene,
};

/// Splat count above which the web adapter hands the depth sort to a worker.
pub const WORKER_SORT_THRESHOLD: usize = 4_096;

/// Floats per [`GaussianInstance`] in the GPU buffer.
pub const GAUSSIAN_STRIDE_FLOATS: usize = 8;
/// Floats per [`MeshGpuVertex`] in the GPU buffer.
pub const MESH_STRIDE_FLOATS: usize = 7;

/// Camera projection basis precomputed once per frame.
///
/// `splat_core::Camera::project` rebuilds the view basis for every point, which
/// is fine for a handful of primitives and far too expensive for a million. The
/// projector resolves the basis and focal length once and then evaluates the
/// same pinhole and footprint formulas per Gaussian.
struct Projector {
    basis: ViewBasis,
    width: f32,
    height: f32,
}

impl Projector {
    fn new(camera: &Camera, width: u32, height: u32) -> Option<Self> {
        let basis = camera.view_basis(width, height)?;
        Some(Self {
            basis,
            width: width as f32,
            height: height as f32,
        })
    }

    fn project(&self, gaussian: &splat_core::Gaussian) -> Option<GaussianInstance> {
        let mut values = [0.0_f32; GAUSSIAN_STRIDE_FLOATS];
        if !self.project_into(gaussian, &mut values) {
            return None;
        }
        Some(GaussianInstance {
            center: [values[0], values[1]],
            axes: [values[2], values[3]],
            color: [values[4], values[5], values[6], values[7]],
        })
    }

    /// Writes one interleaved instance (`center`, `axes`, `color`) and reports
    /// whether the Gaussian is inside the view volume.
    fn project_into(&self, gaussian: &splat_core::Gaussian, out: &mut [f32; GAUSSIAN_STRIDE_FLOATS]) -> bool {
        let local = self.basis.view_position(gaussian.position);
        let depth = local[2];
        if depth < self.basis.near || depth > self.basis.far {
            return false;
        }
        let inverse = 1.0 / depth;
        let x = self.basis.center[0] + local[0] * self.basis.focal * inverse;
        let y = self.basis.center[1] - local[1] * self.basis.focal * inverse;
        let max_scale = gaussian.scale[0].abs().max(gaussian.scale[1].abs()).max(gaussian.scale[2].abs());
        let radius_pixels = 3.0 * max_scale * self.basis.focal * inverse;
        let radius_ndc_x = radius_pixels * 2.0 / self.width;
        let radius_ndc_y = radius_pixels * 2.0 / self.height;
        if !radius_ndc_x.is_finite() || !radius_ndc_y.is_finite() {
            return false;
        }
        out[0] = 2.0 * x / self.width - 1.0;
        out[1] = 1.0 - 2.0 * y / self.height;
        out[2] = radius_ndc_x.max(1.0e-6);
        out[3] = radius_ndc_y.max(1.0e-6);
        out[4] = gaussian.color[0];
        out[5] = gaussian.color[1];
        out[6] = gaussian.color[2];
        out[7] = gaussian.opacity.clamp(0.0, 1.0);
        true
    }
}

/// Highest spherical-harmonics degree the WebGL2 buffers carry.
///
/// The Gaussian instance buffer stores base RGB and opacity only, so higher
/// rest terms cannot be evaluated on the GPU path. Scenes above this degree
/// are refused with [`SplatError::Unsupported`] and the component mounts the
/// Canvas 2D fallback, which evaluates SH through `splat-core`.
#[must_use]
pub const fn webgl_sh_degree_supported() -> u8 {
    0
}

/// Which renderer the canvas should mount.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    /// WebGL2 instanced-quad path.
    WebGl2,
    /// Canvas 2D `putImageData` over the CPU raster.
    Canvas2d,
}

/// Chooses the renderer from capability and context-loss facts.
///
/// A lost context falls back to Canvas 2D until `webglcontextrestored` raises
/// the context flag again; this keeps the canvas painted instead of blank.
#[must_use]
pub const fn select_backend(webgl2_available: bool, context_lost: bool) -> Backend {
    if webgl2_available && !context_lost {
        Backend::WebGl2
    } else {
        Backend::Canvas2d
    }
}

/// Mount, visibility, capability and context state for one canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplatLifecycle {
    pub mounted: bool,
    pub visible: bool,
    pub capability_available: bool,
    pub context_available: bool,
    pub reduced_motion: bool,
    pub context_generation: u64,
}

impl Default for SplatLifecycle {
    fn default() -> Self {
        Self {
            mounted: true,
            visible: true,
            capability_available: true,
            context_available: true,
            reduced_motion: false,
            context_generation: 1,
        }
    }
}

impl SplatLifecycle {
    /// Stable token for diagnostics and receipts.
    #[must_use]
    pub const fn state(self) -> &'static str {
        if !self.capability_available {
            "capability-denied"
        } else if !self.context_available {
            "context-lost"
        } else if !self.mounted || !self.visible {
            "quiescent"
        } else if self.reduced_motion {
            "reduced-motion"
        } else {
            "normal"
        }
    }

    /// Whether a renderer may be scheduled.
    #[must_use]
    pub const fn scheduling(self) -> &'static str {
        if self.mounted && self.visible && self.capability_available && self.context_available && !self.reduced_motion {
            "active"
        } else {
            "quiescent"
        }
    }

    /// Records a lost WebGL context.
    pub fn context_lost(&mut self) {
        self.context_available = false;
    }

    /// Records a restored WebGL context and bumps the generation.
    pub fn context_restored(&mut self) {
        if !self.context_available {
            self.context_generation = self.context_generation.saturating_add(1);
        }
        self.context_available = true;
    }

    /// Unmounts the renderer without claiming a context loss.
    pub fn cleanup(&mut self) {
        self.mounted = false;
        self.visible = false;
    }
}

/// One instanced Gaussian quad in normalized device coordinates.
///
/// `center` and `axes` are already projected, so the vertex shader needs no
/// matrices. `color` is straight alpha RGB plus the primitive opacity.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GaussianInstance {
    pub center: [f32; 2],
    pub axes: [f32; 2],
    pub color: [f32; 4],
}

/// One projected opaque-mesh vertex.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshGpuVertex {
    pub position: [f32; 3],
    pub color: [f32; 4],
}

/// Projected draw data for one scene.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawData {
    /// Gaussian quads in back-to-front order, ready for alpha blending.
    pub gaussians: Vec<GaussianInstance>,
    /// Projected opaque-mesh vertices.
    pub mesh_vertices: Vec<MeshGpuVertex>,
    /// Triangle indices into `mesh_vertices`.
    pub mesh_indices: Vec<u32>,
}

impl DrawData {
    /// Packs Gaussian instances into the interleaved `f32` buffer layout.
    #[must_use]
    pub fn gaussian_buffer(&self) -> Vec<f32> {
        let mut buffer = Vec::with_capacity(self.gaussians.len() * GAUSSIAN_STRIDE_FLOATS);
        for instance in &self.gaussians {
            buffer.extend_from_slice(&instance.center);
            buffer.extend_from_slice(&instance.axes);
            buffer.extend_from_slice(&instance.color);
        }
        buffer
    }

    /// Packs mesh vertices into the interleaved `f32` buffer layout.
    #[must_use]
    pub fn mesh_buffer(&self) -> Vec<f32> {
        let mut buffer = Vec::with_capacity(self.mesh_vertices.len() * MESH_STRIDE_FLOATS);
        for vertex in &self.mesh_vertices {
            buffer.extend_from_slice(&vertex.position);
            buffer.extend_from_slice(&vertex.color);
        }
        buffer
    }

    /// Total Gaussian quads.
    #[must_use]
    pub fn gaussian_count(&self) -> usize {
        self.gaussians.len()
    }

    /// Total mesh faces.
    #[must_use]
    pub fn mesh_face_count(&self) -> usize {
        self.mesh_indices.len() / 3
    }
}

/// Projects a scene into WebGL2 buffers.
///
/// Gaussians and soft triangles are sorted front to back and then reversed for
/// standard back-to-front source-alpha blending. Opaque meshes are projected
/// into an indexed triangle buffer and resolved by the depth test.
///
/// # Errors
///
/// Returns a typed camera or viewport error from `splat-core`.
pub fn project_draw_data(scene: &SplatScene, camera: &Camera, width: u32, height: u32) -> Result<DrawData, SplatError> {
    project_draw_data_with_order(scene, camera, width, height, None)
}

/// Projects a scene with an optional worker-provided order for the first
/// Gaussian set. The order is front to back, as returned by the sort worker.
///
/// # Errors
///
/// Returns a typed camera or viewport error from `splat-core`.
pub fn project_draw_data_with_order(
    scene: &SplatScene,
    camera: &Camera,
    width: u32,
    height: u32,
    worker_order: Option<&[u32]>,
) -> Result<DrawData, SplatError> {
    if width == 0 || height == 0 {
        return Err(SplatError::InvalidViewport { width, height });
    }
    if scene.capabilities().max_sh_degree > webgl_sh_degree_supported() {
        return Err(SplatError::Unsupported {
            format: "met-splat-webgl2",
            detail: "higher-order spherical harmonics; use the Canvas 2D fallback".to_string(),
        });
    }
    // The worker returns the stable front-to-back permutation for the single
    // Gaussian set it was handed. When the scene is exactly that set, running
    // the CPU radix sort here would duplicate the worker's work on the main
    // thread; the CPU sort stays available as the equality oracle and fallback.
    let sorted = if worker_order_covers_first_set(scene, worker_order) {
        None
    } else {
        Some(sort_scene(scene, camera)?)
    };
    let projector = Projector::new(camera, width, height).ok_or(SplatError::InvalidCamera {
        detail: "camera projection basis unavailable",
    })?;
    let mut data = DrawData::default();
    for (set_index, set) in scene.sets().iter().enumerate() {
        match set {
            PrimitiveSet::Gaussians(items) => {
                let order: &[u32] = if set_index == 0 {
                    worker_order
                        .filter(|order| order.len() == items.len())
                        .or_else(|| sorted.as_ref().and_then(|sorted| sorted.indices(set_index)))
                        .unwrap_or(&[])
                } else {
                    sorted.as_ref().and_then(|sorted| sorted.indices(set_index)).unwrap_or(&[])
                };
                for index in order.iter().rev() {
                    if let Some(gaussian) = items.get(*index as usize) {
                        if let Some(instance) = projector.project(gaussian) {
                            data.gaussians.push(instance);
                        }
                    }
                }
            }
            PrimitiveSet::SoftTriangles(items) => {
                let order: &[u32] = sorted.as_ref().and_then(|sorted| sorted.indices(set_index)).unwrap_or(&[]);
                for index in order.iter().rev() {
                    if let Some(triangle) = items.get(*index as usize) {
                        if let Some(instance) = project_soft_triangle(triangle, camera, width, height) {
                            data.gaussians.push(instance);
                        }
                    }
                }
            }
            PrimitiveSet::Mesh(mesh) => {
                let mut remap = vec![u32::MAX; mesh.vertices.len()];
                for (index, vertex) in mesh.vertices.iter().enumerate() {
                    if let Some(projected) = camera.project(vertex.position, width, height) {
                        if projected.depth < camera.near || projected.depth > camera.far {
                            continue;
                        }
                        remap[index] = u32::try_from(data.mesh_vertices.len()).unwrap_or(u32::MAX);
                        data.mesh_vertices.push(MeshGpuVertex {
                            position: [
                                ndc_x(projected.x, width),
                                ndc_y(projected.y, height),
                                ndc_depth(projected.depth, camera.near, camera.far),
                            ],
                            color: [vertex.color[0], vertex.color[1], vertex.color[2], vertex.color[3]],
                        });
                    }
                }
                for (face_index, face) in mesh.faces.iter().enumerate() {
                    let Some(a) = remap.get(face[0] as usize).copied() else {
                        continue;
                    };
                    let Some(b) = remap.get(face[1] as usize).copied() else {
                        continue;
                    };
                    let Some(c) = remap.get(face[2] as usize).copied() else {
                        continue;
                    };
                    if a == u32::MAX || b == u32::MAX || c == u32::MAX {
                        continue;
                    }
                    let color = mesh.face_colors.get(face_index).copied().unwrap_or([1.0, 1.0, 1.0, 1.0]);
                    if let Some(first) = data.mesh_vertices.get_mut(a as usize) {
                        first.color = color;
                    }
                    if let Some(second) = data.mesh_vertices.get_mut(b as usize) {
                        second.color = color;
                    }
                    if let Some(third) = data.mesh_vertices.get_mut(c as usize) {
                        third.color = color;
                    }
                    data.mesh_indices.extend_from_slice(&[a, b, c]);
                }
            }
        }
    }
    Ok(data)
}

/// Whether `worker_order` fully replaces the CPU sort for this scene.
///
/// The worker sorts exactly the quantized depth keys of the first Gaussian
/// set. A scene that is that single set needs no further ordering, so
/// [`project_draw_data_with_order`] can skip `splat-core`'s radix sort. Any
/// other scene, or an order of the wrong length, keeps the CPU sort.
#[must_use]
pub fn worker_order_covers_first_set(scene: &SplatScene, worker_order: Option<&[u32]>) -> bool {
    let Some(order) = worker_order else {
        return false;
    };
    match scene.sets() {
        [PrimitiveSet::Gaussians(items)] => order.len() == items.len(),
        _ => false,
    }
}

/// Projects a single-Gaussian-set scene straight into the interleaved GPU
/// buffer, back to front.
///
/// Returns the number of quads written to `out`. This is the camera-motion
/// hot path for large scenes: it skips the intermediate [`DrawData`] vector so
/// a one-million-Gaussian frame performs one pack instead of two.
///
/// # Errors
///
/// Returns the same viewport and spherical-harmonic refusals as
/// [`project_draw_data_with_order`].
pub fn project_gaussian_buffer(
    scene: &SplatScene,
    camera: &Camera,
    width: u32,
    height: u32,
    order: &[u32],
    out: &mut Vec<f32>,
) -> Result<usize, SplatError> {
    if width == 0 || height == 0 {
        return Err(SplatError::InvalidViewport { width, height });
    }
    if scene.capabilities().max_sh_degree > webgl_sh_degree_supported() {
        return Err(SplatError::Unsupported {
            format: "met-splat-webgl2",
            detail: "higher-order spherical harmonics; use the Canvas 2D fallback".to_string(),
        });
    }
    out.clear();
    let [PrimitiveSet::Gaussians(items)] = scene.sets() else {
        return Ok(0);
    };
    let projector = Projector::new(camera, width, height).ok_or(SplatError::InvalidCamera {
        detail: "camera projection basis unavailable",
    })?;
    let capacity = items.len() * GAUSSIAN_STRIDE_FLOATS;
    // Keep the buffer at full capacity between frames: resizing only zeroes it
    // once, and the caller uploads `written * GAUSSIAN_STRIDE_FLOATS`.
    if out.len() != capacity {
        out.clear();
        out.resize(capacity, 0.0);
    }
    let mut written = 0;
    for index in order.iter().rev() {
        let Some(gaussian) = items.get(*index as usize) else {
            continue;
        };
        let base = written * GAUSSIAN_STRIDE_FLOATS;
        let Some(slot) = out
            .get_mut(base..base + GAUSSIAN_STRIDE_FLOATS)
            .and_then(|slot| <&mut [f32; GAUSSIAN_STRIDE_FLOATS]>::try_from(slot).ok())
        else {
            break;
        };
        if projector.project_into(gaussian, slot) {
            written += 1;
        }
    }
    Ok(written)
}

fn project_soft_triangle(
    triangle: &splat_core::SoftTriangle,
    camera: &Camera,
    width: u32,
    height: u32,
) -> Option<GaussianInstance> {
    let mut projected = [splat_core::ProjectedPoint {
        x: 0.0,
        y: 0.0,
        depth: 0.0,
    }; 3];
    for (slot, vertex) in projected.iter_mut().zip(triangle.vertices) {
        *slot = camera.project(vertex, width, height)?;
        if slot.depth < camera.near || slot.depth > camera.far {
            return None;
        }
    }
    let min_x = projected.iter().map(|point| point.x).fold(f32::MAX, f32::min);
    let max_x = projected.iter().map(|point| point.x).fold(f32::MIN, f32::max);
    let min_y = projected.iter().map(|point| point.y).fold(f32::MAX, f32::min);
    let max_y = projected.iter().map(|point| point.y).fold(f32::MIN, f32::max);
    let center_x = (min_x + max_x) * 0.5;
    let center_y = (min_y + max_y) * 0.5;
    let axes = [
        ((max_x - min_x).abs() * 0.5 * 2.0 / width as f32).max(1.0e-6),
        ((max_y - min_y).abs() * 0.5 * 2.0 / height as f32).max(1.0e-6),
    ];
    Some(GaussianInstance {
        center: [ndc_x(center_x, width), ndc_y(center_y, height)],
        axes,
        color: [
            triangle.color[0],
            triangle.color[1],
            triangle.color[2],
            triangle.opacity.clamp(0.0, 1.0),
        ],
    })
}

/// Quantized front-to-back keys for the single Gaussian set in a scene.
///
/// Returns `None` for scenes whose first set is not Gaussians. The worker
/// protocol sorts exactly these 16-bit keys with a stable counting sort, which
/// matches `splat-core`'s two-pass radix order.
#[must_use]
pub fn gaussian_sort_keys(scene: &SplatScene, camera: &Camera) -> Option<Vec<u16>> {
    let PrimitiveSet::Gaussians(items) = scene.sets().first()? else {
        return None;
    };
    Some(
        items
            .iter()
            .map(|gaussian| {
                let depth = camera.view_depth(gaussian.position).unwrap_or(f32::INFINITY);
                splat_core::quantize_depth(depth, camera.near, camera.far)
            })
            .collect(),
    )
}

/// Renders the CPU fallback frame as raw RGBA bytes.
///
/// # Errors
///
/// Propagates camera, viewport and pixel-budget errors from `splat-core`.
pub fn fallback_frame(
    scene: &SplatScene,
    orbit: &OrbitCamera,
    width: u32,
    height: u32,
) -> Result<RgbaImage, SplatError> {
    fallback_frame_with_options(scene, orbit, width, height, &RenderOptions::default())
}

/// Renders the CPU fallback with explicit render options.
///
/// # Errors
///
/// Propagates camera, viewport and pixel-budget errors from `splat-core`.
pub fn fallback_frame_with_options(
    scene: &SplatScene,
    orbit: &OrbitCamera,
    width: u32,
    height: u32,
    options: &RenderOptions,
) -> Result<RgbaImage, SplatError> {
    render_scene(scene, &orbit.camera(), Viewport::new(width, height), options)
}

const fn ndc_x(x: f32, width: u32) -> f32 {
    2.0 * x / width as f32 - 1.0
}

const fn ndc_y(y: f32, height: u32) -> f32 {
    1.0 - 2.0 * y / height as f32
}

fn ndc_depth(depth: f32, near: f32, far: f32) -> f32 {
    let span = far - near;
    if span <= 0.0 {
        0.0
    } else {
        2.0 * (depth - near) / span - 1.0
    }
}
