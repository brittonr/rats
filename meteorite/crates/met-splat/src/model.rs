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
/// Floats per [`SoftTriangleGpuVertex`] in the GPU buffer.
pub const SOFT_TRIANGLE_STRIDE_FLOATS: usize = 19;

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

/// Explicit, illegal-state-unrepresentable lifecycle state machine for one
/// splat canvas.
///
/// Replaces the 5-boolean implicit state bag so contradictory combinations
/// (such as unmounted-yet-active or capability-denied-yet-scheduling) cannot
/// be represented.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphicsLifecycle {
    /// WebGL capability is unavailable or denied.
    CapabilityDenied { context_generation: u64 },
    /// WebGL context was lost and awaits restoration.
    ContextLost {
        context_generation: u64,
        reduced_motion: bool,
    },
    /// Canvas is unmounted or hidden; no rendering may be scheduled.
    Quiescent {
        context_generation: u64,
        reduced_motion: bool,
    },
    /// Canvas is mounted and visible with reduced motion enabled.
    ReducedMotion { context_generation: u64 },
    /// Canvas is mounted, visible, healthy, and actively scheduling frames.
    Active { context_generation: u64 },
}

impl Default for GraphicsLifecycle {
    fn default() -> Self {
        Self::Active { context_generation: 1 }
    }
}

impl GraphicsLifecycle {
    /// Creates an initial mounted, visible lifecycle respecting `reduced_motion`.
    #[must_use]
    pub const fn new(reduced_motion: bool) -> Self {
        if reduced_motion {
            Self::ReducedMotion { context_generation: 1 }
        } else {
            Self::Active { context_generation: 1 }
        }
    }

    /// Stable token for diagnostics and receipts.
    #[must_use]
    pub const fn state(self) -> &'static str {
        match self {
            Self::CapabilityDenied { .. } => "capability-denied",
            Self::ContextLost { .. } => "context-lost",
            Self::Quiescent { .. } => "quiescent",
            Self::ReducedMotion { .. } => "reduced-motion",
            Self::Active { .. } => "normal",
        }
    }

    /// Whether a renderer may be scheduled.
    #[must_use]
    pub const fn scheduling(self) -> &'static str {
        match self {
            Self::Active { .. } => "active",
            Self::CapabilityDenied { .. }
            | Self::ContextLost { .. }
            | Self::Quiescent { .. }
            | Self::ReducedMotion { .. } => "quiescent",
        }
    }

    /// Current context generation counter.
    #[must_use]
    pub const fn context_generation(self) -> u64 {
        match self {
            Self::CapabilityDenied { context_generation }
            | Self::ContextLost { context_generation, .. }
            | Self::Quiescent { context_generation, .. }
            | Self::ReducedMotion { context_generation }
            | Self::Active { context_generation } => context_generation,
        }
    }

    /// Records a lost WebGL context.
    pub fn context_lost(&mut self) {
        *self = match *self {
            Self::CapabilityDenied { context_generation } => Self::CapabilityDenied { context_generation },
            Self::ContextLost {
                context_generation,
                reduced_motion,
            } => Self::ContextLost {
                context_generation,
                reduced_motion,
            },
            Self::Quiescent {
                context_generation,
                reduced_motion,
            } => Self::ContextLost {
                context_generation,
                reduced_motion,
            },
            Self::ReducedMotion { context_generation } => Self::ContextLost {
                context_generation,
                reduced_motion: true,
            },
            Self::Active { context_generation } => Self::ContextLost {
                context_generation,
                reduced_motion: false,
            },
        };
    }

    /// Records a restored WebGL context and bumps the generation when
    /// transitioning out of [`Self::ContextLost`].
    pub fn context_restored(&mut self) {
        if let Self::ContextLost {
            context_generation,
            reduced_motion,
        } = *self
        {
            let next_generation = context_generation.saturating_add(1);
            *self = if reduced_motion {
                Self::ReducedMotion {
                    context_generation: next_generation,
                }
            } else {
                Self::Active {
                    context_generation: next_generation,
                }
            };
        }
    }

    /// Marks WebGL capability as denied.
    pub fn deny_capability(&mut self) {
        *self = Self::CapabilityDenied {
            context_generation: self.context_generation(),
        };
    }

    /// Unmounts the renderer without claiming a context loss.
    pub fn cleanup(&mut self) {
        let reduced_motion = matches!(
            *self,
            Self::ReducedMotion { .. }
                | Self::ContextLost {
                    reduced_motion: true,
                    ..
                }
                | Self::Quiescent {
                    reduced_motion: true,
                    ..
                }
        );
        *self = Self::Quiescent {
            context_generation: self.context_generation(),
            reduced_motion,
        };
    }

    /// Updates the reduced-motion preference while preserving lifecycle state.
    pub fn set_reduced_motion(&mut self, reduced_motion: bool) {
        *self = match *self {
            Self::CapabilityDenied { context_generation } => Self::CapabilityDenied { context_generation },
            Self::ContextLost { context_generation, .. } => Self::ContextLost {
                context_generation,
                reduced_motion,
            },
            Self::Quiescent { context_generation, .. } => Self::Quiescent {
                context_generation,
                reduced_motion,
            },
            Self::ReducedMotion { context_generation } | Self::Active { context_generation } => {
                if reduced_motion {
                    Self::ReducedMotion { context_generation }
                } else {
                    Self::Active { context_generation }
                }
            }
        };
    }
}

/// Mount, visibility, capability and context snapshot for one canvas.
///
/// Retained for backwards-compatible host test construction; delegates all
/// state classification to the canonical [`GraphicsLifecycle`] enum.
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

impl From<SplatLifecycle> for GraphicsLifecycle {
    fn from(snapshot: SplatLifecycle) -> Self {
        snapshot.into_lifecycle()
    }
}

impl SplatLifecycle {
    /// Projects this flag snapshot into the canonical [`GraphicsLifecycle`] enum.
    #[must_use]
    pub const fn into_lifecycle(self) -> GraphicsLifecycle {
        if !self.capability_available {
            GraphicsLifecycle::CapabilityDenied {
                context_generation: self.context_generation,
            }
        } else if !self.context_available {
            GraphicsLifecycle::ContextLost {
                context_generation: self.context_generation,
                reduced_motion: self.reduced_motion,
            }
        } else if !self.mounted || !self.visible {
            GraphicsLifecycle::Quiescent {
                context_generation: self.context_generation,
                reduced_motion: self.reduced_motion,
            }
        } else if self.reduced_motion {
            GraphicsLifecycle::ReducedMotion {
                context_generation: self.context_generation,
            }
        } else {
            GraphicsLifecycle::Active {
                context_generation: self.context_generation,
            }
        }
    }

    /// Stable token for diagnostics and receipts.
    #[must_use]
    pub const fn state(self) -> &'static str {
        self.into_lifecycle().state()
    }

    /// Whether a renderer may be scheduled.
    #[must_use]
    pub const fn scheduling(self) -> &'static str {
        self.into_lifecycle().scheduling()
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

/// One vertex of a projected soft triangle.
///
/// All three vertices of a triangle repeat the same edge lines, incenter
/// distance, colour and sigma; the fragment shader evaluates the paper's
/// `ReLU(phi / phi_incenter)^sigma` window from them. Edge lines are in WebGL
/// framebuffer pixels (bottom-left origin, matching `gl_FragCoord`).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoftTriangleGpuVertex {
    pub clip: [f32; 3],
    pub edge0: [f32; 3],
    pub edge1: [f32; 3],
    pub edge2: [f32; 3],
    pub phi_incenter: f32,
    pub color: [f32; 4],
    pub sigma_opacity: [f32; 2],
}

/// Projected draw data for one scene.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawData {
    /// Gaussian quads in back-to-front order, ready for alpha blending.
    pub gaussians: Vec<GaussianInstance>,
    /// Soft-triangle vertices in back-to-front order, three per triangle.
    pub soft_triangles: Vec<SoftTriangleGpuVertex>,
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

    /// Packs soft-triangle vertices into the interleaved `f32` buffer layout.
    #[must_use]
    pub fn soft_triangle_buffer(&self) -> Vec<f32> {
        let mut buffer = Vec::with_capacity(self.soft_triangles.len() * SOFT_TRIANGLE_STRIDE_FLOATS);
        for vertex in &self.soft_triangles {
            buffer.extend_from_slice(&vertex.clip);
            buffer.extend_from_slice(&vertex.edge0);
            buffer.extend_from_slice(&vertex.edge1);
            buffer.extend_from_slice(&vertex.edge2);
            buffer.push(vertex.phi_incenter);
            buffer.extend_from_slice(&vertex.color);
            buffer.extend_from_slice(&vertex.sigma_opacity);
        }
        buffer
    }

    /// Total Gaussian quads.
    #[must_use]
    pub fn gaussian_count(&self) -> usize {
        self.gaussians.len()
    }

    /// Total soft triangles (three vertices each).
    #[must_use]
    pub fn soft_triangle_count(&self) -> usize {
        self.soft_triangles.len() / 3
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
                    if let Some(gaussian) = items.get(*index as usize)
                        && let Some(instance) = projector.project(&gaussian)
                    {
                        data.gaussians.push(instance);
                    }
                }
            }
            PrimitiveSet::SoftTriangles(items) => {
                let order: &[u32] = sorted.as_ref().and_then(|sorted| sorted.indices(set_index)).unwrap_or(&[]);
                for index in order.iter().rev() {
                    if let Some(triangle) = items.get(*index as usize) {
                        project_soft_triangle(triangle, camera, width, height, &mut data.soft_triangles);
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
                    // Per-face colours replace the interpolated vertex colour;
                    // without them the vertex colours above stay in force,
                    // matching the CPU raster's per-vertex interpolation.
                    if let Some(color) = mesh.face_colors.get(face_index).copied() {
                        if let Some(first) = data.mesh_vertices.get_mut(a as usize) {
                            first.color = color;
                        }
                        if let Some(second) = data.mesh_vertices.get_mut(b as usize) {
                            second.color = color;
                        }
                        if let Some(third) = data.mesh_vertices.get_mut(c as usize) {
                            third.color = color;
                        }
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

/// Whether a scene uses the GPU projection path.
///
/// Exactly a single Gaussian set at or above [`WORKER_SORT_THRESHOLD`]
/// qualifies. That keeps every mesh, soft-triangle and multi-set scene on the
/// host-tested CPU projector, and keeps the GPU path to the fixtures where a
/// per-frame CPU repack would blow the one-frame main-thread budget.
#[must_use]
pub fn gpu_projection_covers(scene: &SplatScene) -> bool {
    match scene.sets() {
        [PrimitiveSet::Gaussians(items)] => items.len() >= WORKER_SORT_THRESHOLD,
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
        if projector.project_into(&gaussian, slot) {
            written += 1;
        }
    }
    Ok(written)
}

/// Projects one soft triangle into three identical window vertices.
///
/// The fragment shader evaluates the paper's window from the three edge lines
/// and `phi_incenter`, so the CPU and GLSL paths use the same signed-distance
/// convention: negative inside, zero on an edge, positive outside.
fn project_soft_triangle(
    triangle: &splat_core::SoftTriangle,
    camera: &Camera,
    width: u32,
    height: u32,
    out: &mut Vec<SoftTriangleGpuVertex>,
) {
    let mut points = [[0.0_f32; 2]; 3];
    for (slot, vertex) in triangle.vertices.iter().enumerate() {
        let Some(projected) = camera.project(*vertex, width, height) else {
            return;
        };
        if projected.depth < camera.near || projected.depth > camera.far {
            return;
        }
        // `gl_FragCoord` has a bottom-left origin; the camera projects with a
        // top-left origin. Flip into framebuffer pixels once, here.
        points[slot] = [projected.x, height as f32 - projected.y];
    }
    let Some(edges) = soft_triangle_edge_lines(points) else {
        return;
    };
    let mut clip = [[0.0_f32; 3]; 3];
    for (slot, point) in points.iter().enumerate() {
        clip[slot] = [
            point[0] / width as f32 * 2.0 - 1.0,
            point[1] / height as f32 * 2.0 - 1.0,
            0.0,
        ];
    }
    let colour = [
        triangle.color[0],
        triangle.color[1],
        triangle.color[2],
        triangle.opacity.clamp(0.0, 1.0),
    ];
    let sigma_opacity = [triangle.sigma.max(1.0e-3), 1.0];
    for vertex_clip in clip {
        out.push(SoftTriangleGpuVertex {
            clip: vertex_clip,
            edge0: edges.lines[0],
            edge1: edges.lines[1],
            edge2: edges.lines[2],
            phi_incenter: edges.phi_incenter,
            color: colour,
            sigma_opacity,
        });
    }
}

struct SoftTriangleEdges {
    lines: [[f32; 3]; 3],
    phi_incenter: f32,
}

/// Normalized edge lines with inside negative, plus the incenter distance.
fn soft_triangle_edge_lines(points: [[f32; 2]; 3]) -> Option<SoftTriangleEdges> {
    let mut lines = [[0.0_f32; 3]; 3];
    for edge in 0..3 {
        let first = points[edge];
        let second = points[(edge + 1) % 3];
        let opposite = points[(edge + 2) % 3];
        let mut line = [
            first[1] - second[1],
            second[0] - first[0],
            first[0] * second[1] - second[0] * first[1],
        ];
        let normal = (line[0] * line[0] + line[1] * line[1]).sqrt();
        if !normal.is_finite() || normal <= 1.0e-6 {
            return None;
        }
        for value in &mut line {
            *value /= normal;
        }
        if line[0] * opposite[0] + line[1] * opposite[1] + line[2] > 0.0 {
            for value in &mut line {
                *value = -*value;
            }
        }
        lines[edge] = line;
    }
    let length = |a: [f32; 2], b: [f32; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    let opposite_a = length(points[1], points[2]);
    let opposite_b = length(points[0], points[2]);
    let opposite_c = length(points[0], points[1]);
    let perimeter = opposite_a + opposite_b + opposite_c;
    if !perimeter.is_finite() || perimeter <= 1.0e-6 {
        return None;
    }
    let incenter = [
        (opposite_a * points[0][0] + opposite_b * points[1][0] + opposite_c * points[2][0]) / perimeter,
        (opposite_a * points[0][1] + opposite_b * points[1][1] + opposite_c * points[2][1]) / perimeter,
    ];
    let mut phi_incenter = f32::NEG_INFINITY;
    for line in lines {
        let distance = line[0] * incenter[0] + line[1] * incenter[1] + line[2];
        phi_incenter = phi_incenter.max(distance);
    }
    if !phi_incenter.is_finite() || phi_incenter >= -1.0e-4 {
        return None;
    }
    Some(SoftTriangleEdges { lines, phi_incenter })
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
            .positions()
            .iter()
            .map(|&position| {
                let depth = camera.view_depth(position).unwrap_or(f32::INFINITY);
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

#[cfg(test)]
mod tests {
    use super::*;
    use splat_core::SoftTriangleWindow;

    fn glsl_coverage(edges: &SoftTriangleEdges, point: [f32; 2], sigma: f32) -> f32 {
        let distance = edges
            .lines
            .iter()
            .map(|line| line[0] * point[0] + line[1] * point[1] + line[2])
            .fold(f32::NEG_INFINITY, f32::max);
        if distance >= 0.0 {
            return 0.0;
        }
        (distance / edges.phi_incenter).clamp(0.0, 1.0).powf(sigma)
    }

    #[test]
    fn packed_edge_lines_reproduce_the_cpu_window() {
        let points = [[10.0, 10.0], [90.0, 20.0], [30.0, 80.0]];
        let sigma = 2.5;
        let edges = soft_triangle_edge_lines(points).expect("edge lines");
        let window = SoftTriangleWindow::new(points, sigma).expect("cpu window");
        let incenter = window.incenter();
        assert!((glsl_coverage(&edges, incenter, sigma) - 1.0).abs() < 1.0e-3, "the incenter must be fully covered");
        for edge_midpoint in [[50.0, 15.0], [60.0, 50.0], [20.0, 45.0]] {
            assert!(glsl_coverage(&edges, edge_midpoint, sigma).abs() < 1.0e-3);
            assert!(window.coverage_at(edge_midpoint).abs() < 1.0e-3);
        }
        for outside in [[-20.0, -20.0], [110.0, 50.0], [40.0, 120.0]] {
            assert_eq!(glsl_coverage(&edges, outside, sigma), 0.0);
            assert_eq!(window.coverage_at(outside), 0.0);
        }
        for x in 20..80 {
            for y in 20..70 {
                let point = [x as f32 + 0.5, y as f32 + 0.5];
                let difference = (glsl_coverage(&edges, point, sigma) - window.coverage_at(point)).abs();
                assert!(difference < 1.0e-3, "window mismatch at {point:?}: {difference}");
            }
        }
    }

    #[test]
    fn graphics_lifecycle_enum_enforces_valid_transitions() {
        let mut lifecycle = GraphicsLifecycle::new(false);
        assert_eq!(lifecycle, GraphicsLifecycle::Active { context_generation: 1 });
        assert_eq!(lifecycle.state(), "normal");
        assert_eq!(lifecycle.scheduling(), "active");
        assert_eq!(lifecycle.context_generation(), 1);

        lifecycle.set_reduced_motion(true);
        assert_eq!(lifecycle.state(), "reduced-motion");
        assert_eq!(lifecycle.scheduling(), "quiescent");

        // Context loss preserves reduced_motion across restoration and bumps generation once.
        lifecycle.context_lost();
        assert_eq!(lifecycle.state(), "context-lost");
        assert_eq!(lifecycle.scheduling(), "quiescent");
        assert_eq!(lifecycle.context_generation(), 1);

        lifecycle.context_restored();
        assert_eq!(lifecycle.state(), "reduced-motion");
        assert_eq!(lifecycle.scheduling(), "quiescent");
        assert_eq!(lifecycle.context_generation(), 2);

        // Idempotent restore does not double-bump generation.
        lifecycle.context_restored();
        assert_eq!(lifecycle.context_generation(), 2);

        lifecycle.set_reduced_motion(false);
        assert_eq!(lifecycle.state(), "normal");
        assert_eq!(lifecycle.scheduling(), "active");

        lifecycle.cleanup();
        assert_eq!(lifecycle.state(), "quiescent");
        assert_eq!(lifecycle.scheduling(), "quiescent");
        assert_eq!(lifecycle.context_generation(), 2);

        lifecycle.deny_capability();
        assert_eq!(lifecycle.state(), "capability-denied");
        assert_eq!(lifecycle.scheduling(), "quiescent");
        // Context restore cannot escape capability-denied.
        lifecycle.context_restored();
        assert_eq!(lifecycle.state(), "capability-denied");
        assert_eq!(lifecycle.context_generation(), 2);
    }
}
