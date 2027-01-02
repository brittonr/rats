//! CPU level-of-detail selection for splat feeds.
//!
//! The selector applies opacity, projected-size and viewport culling, then
//! keeps the primitives with the largest projected contribution inside a
//! per-target splat budget. Selected primitives stay front to back so the
//! blended raster composites them exactly as the unbudgeted sort would.
//!
//! Opaque meshes are not selected: they are drawn through the depth buffer and
//! keep submission order. Budgets are feed caps for a renderer target, not
//! measured frame-time claims; see `docs/splat-rendering.md`.

use crate::camera::{Camera, View};
use crate::chunks::{ChunkLayout, ChunkSelectionStats, chunk_may_be_visible};
use crate::error::SplatError;
use crate::math::{self, Vec3};
use crate::primitive::{Gaussian, PrimitiveSet, SoftTriangle, SplatScene};
use crate::raster::Viewport;
use crate::sort::{SortOrder, quantize_depth};

/// Renderer target whose splat feed is budgeted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LodTarget {
    /// Terminal half-block grid (80 columns by 24 rows by default).
    Terminal,
    /// Browser canvas, including the WebGL2 and Canvas 2D paths.
    Web,
    /// Native desktop window.
    Desktop,
}

impl LodTarget {
    /// Maximum blended primitives submitted for this target.
    ///
    /// The terminal cap is four splats per pixel of an 80x48 half-block grid
    /// (15,360, rounded to 16,384). The web cap is roughly one splat per two
    /// pixels of a 1920x1080 canvas. The desktop cap matches the 5M-splat
    /// acceptance fixture in #33. These are deterministic feed caps; they do
    /// not claim a measured frame time.
    #[must_use]
    pub const fn max_primitives(self) -> usize {
        match self {
            Self::Terminal => 16 * 1024,
            Self::Web => 1024 * 1024,
            Self::Desktop => 5 * 1000 * 1000,
        }
    }
}

/// Culling and budget controls for one CPU render.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LodOptions {
    /// Maximum blended primitives kept across all sortable sets.
    pub max_primitives: usize,
    /// Primitives with final opacity below this are dropped.
    pub min_opacity: f32,
    /// Gaussian radius or soft-triangle half-extent below this, in pixels.
    ///
    /// The EWA projection includes a 0.3 low-pass term, so even a point-sized
    /// Gaussian has a three-sigma radius near 1.64 px. The target profiles use
    /// 2.0 to drop footprints that cannot contribute a visible pixel.
    pub min_radius_pixels: f32,
    /// Drop primitives whose projected bounds miss the viewport.
    pub cull_outside_viewport: bool,
}

impl LodOptions {
    /// The target feed cap with conservative visibility culling.
    #[must_use]
    pub const fn for_target(target: LodTarget) -> Self {
        Self {
            max_primitives: target.max_primitives(),
            min_opacity: 1.0 / 255.0,
            min_radius_pixels: 2.0,
            cull_outside_viewport: true,
        }
    }

    /// The permissive floor: no size or viewport culling, unlimited budget.
    ///
    /// This is useful when a caller wants the [`LodSelection`] report without
    /// changing which primitives are submitted.
    #[must_use]
    pub const fn uncapped() -> Self {
        Self {
            max_primitives: usize::MAX,
            min_opacity: 0.0,
            min_radius_pixels: 0.0,
            cull_outside_viewport: false,
        }
    }
}

impl Default for LodOptions {
    fn default() -> Self {
        Self::uncapped()
    }
}

/// Per-set culling counts and the submitted total.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LodStats {
    /// Blended primitives kept after culling and the budget cut.
    pub submitted: usize,
    /// Dropped because opacity was below [`LodOptions::min_opacity`].
    pub opacity_culled: usize,
    /// Dropped because the projected footprint was below the size floor.
    pub size_culled: usize,
    /// Dropped because the primitive was behind the camera, past the far
    /// plane, or outside the viewport.
    pub frustum_culled: usize,
    /// Dropped because non-finite geometry or colour made projection unsafe.
    pub invalid_culled: usize,
    /// Dropped by the global budget after culling.
    pub budget_dropped: usize,
}

impl LodStats {
    /// Every candidate seen for the set.
    #[must_use]
    pub const fn candidates(self) -> usize {
        self.submitted
            + self.opacity_culled
            + self.size_culled
            + self.frustum_culled
            + self.invalid_culled
            + self.budget_dropped
    }
}

/// Orderings and culling report produced for one scene.
#[derive(Clone, Debug, PartialEq)]
pub struct LodSelection {
    orders: Vec<SortOrder>,
    stats: Vec<LodStats>,
    chunk_stats: Option<ChunkSelectionStats>,
}

impl LodSelection {
    /// The ordering for set `index`.
    #[must_use]
    pub fn order(&self, index: usize) -> Option<&SortOrder> {
        self.orders.get(index)
    }

    /// Selected indices for set `index`, front to back.
    ///
    /// Returns `None` when the set keeps submission order (opaque meshes).
    #[must_use]
    pub fn indices(&self, index: usize) -> Option<&[u32]> {
        self.order(index).and_then(SortOrder::indices)
    }

    /// Culling counts for set `index`.
    #[must_use]
    pub fn stats(&self, index: usize) -> Option<LodStats> {
        self.stats.get(index).copied()
    }

    /// Total blended primitives selected across every sortable set.
    #[must_use]
    pub fn total_submitted(&self) -> usize {
        self.stats.iter().map(|stats| stats.submitted).sum()
    }

    /// Chunk traversal counts when the selection came from
    /// [`select_lod_with_chunks`]; `None` for a full per-primitive scan.
    #[must_use]
    pub const fn chunk_stats(&self) -> Option<ChunkSelectionStats> {
        self.chunk_stats
    }

    /// Number of sets in the scene.
    #[must_use]
    pub fn len(&self) -> usize {
        self.orders.len()
    }

    /// Whether the scene had no sets.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.orders.is_empty()
    }
}

struct Candidate {
    set: usize,
    index: u32,
    key: u16,
    importance: f32,
}

/// Selects the primitives a renderer should submit for `viewport`.
///
/// The result is deterministic for a fixed scene, camera, viewport and option
/// set. Ties in importance keep the lower `(set, index)` pair; selected
/// primitives are then ordered front to back by the same quantized depth key
/// as [`crate::sort_scene`].
///
/// # Errors
///
/// Returns [`SplatError::InvalidViewport`] for a zero-sized viewport and
/// [`SplatError::InvalidCamera`] for a degenerate camera.
pub fn select_lod(
    scene: &SplatScene,
    camera: &Camera,
    viewport: Viewport,
    options: &LodOptions,
) -> Result<LodSelection, SplatError> {
    select_lod_impl(scene, camera, viewport, options, None)
}

/// Selects with a prebuilt spatial chunk layout.
///
/// Chunks whose conservative projected bounds miss the viewport are skipped
/// without visiting their primitives. Visible chunks keep the exact
/// per-primitive culling, importance ordering and budget policy of
/// [`select_lod`], so the selected indices are identical whenever chunk
/// culling does not drop a primitive that could contribute.
///
/// # Errors
///
/// Returns [`SplatError::InvalidChunking`] when the layout was built for a
/// scene with different per-set primitive counts, plus the viewport and camera
/// errors from [`select_lod`].
pub fn select_lod_with_chunks(
    scene: &SplatScene,
    chunks: &ChunkLayout,
    camera: &Camera,
    viewport: Viewport,
    options: &LodOptions,
) -> Result<LodSelection, SplatError> {
    if !chunks.matches(scene) {
        return Err(SplatError::InvalidChunking {
            detail: "chunk layout does not match the scene primitive counts",
        });
    }
    select_lod_impl(scene, camera, viewport, options, Some(chunks))
}

fn select_lod_impl(
    scene: &SplatScene,
    camera: &Camera,
    viewport: Viewport,
    options: &LodOptions,
    layout: Option<&ChunkLayout>,
) -> Result<LodSelection, SplatError> {
    #[cfg(feature = "tracing")]
    let _span = tracing::info_span!(
        "splat.lod_select",
        component = "splat-core",
        sets = scene.sets().len() as u64,
        chunked = layout.is_some()
    )
    .entered();
    if viewport.width == 0 || viewport.height == 0 {
        return Err(SplatError::InvalidViewport {
            width: viewport.width,
            height: viewport.height,
        });
    }
    let view = camera.require_view(viewport.width, viewport.height)?;
    let min_opacity = if options.min_opacity.is_finite() {
        options.min_opacity.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let min_radius = if options.min_radius_pixels.is_finite() {
        options.min_radius_pixels.max(0.0)
    } else {
        0.0
    };
    let context = CullContext {
        view: &view,
        camera,
        viewport,
        options,
        min_opacity,
        min_radius,
    };
    let mut chunk_stats = layout.map(|_| ChunkSelectionStats::default());
    let mut stats = vec![LodStats::default(); scene.sets().len()];
    let mut candidates: Vec<Candidate> = Vec::new();
    for (set_index, set) in scene.sets().iter().enumerate() {
        let set_layout = layout.and_then(|layout| layout.set(set_index));
        match set {
            PrimitiveSet::Gaussians(items) => visit_chunks(
                set_layout,
                &context,
                &mut chunk_stats,
                |indices, stats, candidates| {
                    collect_gaussians(set_index, items, indices, &context, stats, candidates);
                },
                &mut stats[set_index],
                &mut candidates,
            ),
            PrimitiveSet::SoftTriangles(items) => visit_chunks(
                set_layout,
                &context,
                &mut chunk_stats,
                |indices, stats, candidates| {
                    collect_soft_triangles(set_index, items, indices, &context, stats, candidates);
                },
                &mut stats[set_index],
                &mut candidates,
            ),
            PrimitiveSet::Mesh(_) => {}
        }
    }

    // Collection stored every surviving candidate in `submitted` so the
    // pre-budget total stays derivable from the public report.
    let candidate_counts: Vec<usize> = stats.iter().map(|stats| stats.submitted).collect();
    candidates.sort_by(|left, right| {
        right
            .importance
            .partial_cmp(&left.importance)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| (left.set, left.index).cmp(&(right.set, right.index)))
    });
    if candidates.len() > options.max_primitives {
        candidates.truncate(options.max_primitives);
    }

    let mut selected: Vec<Vec<(u16, u32)>> = vec![Vec::new(); scene.sets().len()];
    for candidate in &candidates {
        selected[candidate.set].push((candidate.key, candidate.index));
    }
    let mut orders = Vec::with_capacity(scene.sets().len());
    for (set_index, set) in scene.sets().iter().enumerate() {
        match set {
            PrimitiveSet::Mesh(_) => orders.push(SortOrder::Submission),
            PrimitiveSet::Gaussians(_) | PrimitiveSet::SoftTriangles(_) => {
                let kept = &mut selected[set_index];
                kept.sort_unstable();
                stats[set_index].submitted = kept.len();
                stats[set_index].budget_dropped =
                    candidate_counts[set_index].saturating_sub(kept.len());
                orders.push(SortOrder::Radix(
                    kept.iter().map(|(_, index)| *index).collect(),
                ));
            }
        }
    }
    Ok(LodSelection {
        orders,
        stats,
        chunk_stats,
    })
}

struct CullContext<'a> {
    view: &'a View,
    camera: &'a Camera,
    viewport: Viewport,
    options: &'a LodOptions,
    min_opacity: f32,
    min_radius: f32,
}

fn visit_chunks(
    set_layout: Option<&crate::chunks::SetChunks>,
    context: &CullContext<'_>,
    chunk_stats: &mut Option<ChunkSelectionStats>,
    collect: impl Fn(Option<&[u32]>, &mut LodStats, &mut Vec<Candidate>),
    stats: &mut LodStats,
    candidates: &mut Vec<Candidate>,
) {
    if let Some(set_chunks) = set_layout.filter(|set| !set.chunks.is_empty()) {
        for chunk in &set_chunks.chunks {
            let counts = chunk_stats
                .as_mut()
                .expect("a layout always carries chunk stats");
            counts.chunks_total += 1;
            if !chunk_may_be_visible(context.view, context.camera, context.viewport, chunk) {
                counts.chunks_culled += 1;
                counts.primitives_skipped += chunk.indices.len();
                continue;
            }
            counts.chunks_tested += 1;
            collect(Some(&chunk.indices), stats, candidates);
        }
    } else {
        collect(None, stats, candidates);
    }
}

fn collect_gaussians(
    set: usize,
    items: &[Gaussian],
    indices: Option<&[u32]>,
    context: &CullContext<'_>,
    stats: &mut LodStats,
    candidates: &mut Vec<Candidate>,
) {
    match indices {
        Some(indices) => {
            for &index in indices {
                if let Some(gaussian) = items.get(index as usize) {
                    collect_gaussian(set, index, gaussian, context, stats, candidates);
                }
            }
        }
        None => {
            for (index, gaussian) in items.iter().enumerate() {
                collect_gaussian(set, index as u32, gaussian, context, stats, candidates);
            }
        }
    }
}

fn collect_gaussian(
    set: usize,
    index: u32,
    gaussian: &Gaussian,
    context: &CullContext<'_>,
    stats: &mut LodStats,
    candidates: &mut Vec<Candidate>,
) {
    if !math::is_finite3(gaussian.position)
        || !math::is_finite3(gaussian.scale)
        || !gaussian.opacity.is_finite()
        || !math::is_finite3(gaussian.color)
    {
        stats.invalid_culled += 1;
        return;
    }
    let opacity = gaussian.opacity.clamp(0.0, 1.0);
    if opacity < context.min_opacity {
        stats.opacity_culled += 1;
        return;
    }
    let view_position = context.view.view_position(gaussian.position);
    let depth = view_position[2];
    if !depth.is_finite() || depth <= context.view.near || depth > context.camera.far {
        stats.frustum_culled += 1;
        return;
    }
    let Some(projected) = project_center(context.view, view_position) else {
        stats.invalid_culled += 1;
        return;
    };
    let covariance = math::gaussian_covariance(
        gaussian.scale,
        math::normalize_quaternion(gaussian.rotation),
    );
    let Some(projected_covariance) = context.view.project_covariance(covariance, view_position)
    else {
        stats.size_culled += 1;
        return;
    };
    let Some(radius) = footprint_radius(projected_covariance) else {
        stats.size_culled += 1;
        return;
    };
    if radius < context.min_radius {
        stats.size_culled += 1;
        return;
    }
    if context.options.cull_outside_viewport
        && !touches_viewport(projected, radius, context.viewport)
    {
        stats.frustum_culled += 1;
        return;
    }
    let importance = opacity * radius * radius;
    if !importance.is_finite() {
        stats.invalid_culled += 1;
        return;
    }
    candidates.push(Candidate {
        set,
        index,
        key: quantize_depth(depth, context.camera.near, context.camera.far),
        importance,
    });
    stats.submitted += 1;
}

fn collect_soft_triangles(
    set: usize,
    items: &[SoftTriangle],
    indices: Option<&[u32]>,
    context: &CullContext<'_>,
    stats: &mut LodStats,
    candidates: &mut Vec<Candidate>,
) {
    match indices {
        Some(indices) => {
            for &index in indices {
                if let Some(triangle) = items.get(index as usize) {
                    collect_soft_triangle(set, index, triangle, context, stats, candidates);
                }
            }
        }
        None => {
            for (index, triangle) in items.iter().enumerate() {
                collect_soft_triangle(set, index as u32, triangle, context, stats, candidates);
            }
        }
    }
}

fn collect_soft_triangle(
    set: usize,
    index: u32,
    triangle: &SoftTriangle,
    context: &CullContext<'_>,
    stats: &mut LodStats,
    candidates: &mut Vec<Candidate>,
) {
    if !triangle.opacity.is_finite()
        || !triangle.sigma.is_finite()
        || !math::is_finite3(triangle.color)
    {
        stats.invalid_culled += 1;
        return;
    }
    let opacity = triangle.opacity.clamp(0.0, 1.0);
    if opacity < context.min_opacity {
        stats.opacity_culled += 1;
        return;
    }
    let mut points = [[0.0_f32; 2]; 3];
    let mut depth_sum = 0.0_f32;
    let mut visible = true;
    for (slot, vertex) in points.iter_mut().zip(triangle.vertices) {
        if !math::is_finite3(vertex) {
            visible = false;
            break;
        }
        let view_position = context.view.view_position(vertex);
        let depth = view_position[2];
        if !depth.is_finite() || depth <= context.view.near || depth > context.camera.far {
            visible = false;
            break;
        }
        depth_sum += depth;
        let Some(projected) = project_center(context.view, view_position) else {
            visible = false;
            break;
        };
        *slot = projected;
    }
    if !visible {
        stats.frustum_culled += 1;
        return;
    }
    let (min_x, max_x, min_y, max_y) = bounds(&points);
    let area = edge(points[0], points[1], points[2]);
    if !area.is_finite() || area.abs() < 1.0e-6 {
        stats.size_culled += 1;
        return;
    }
    let half_extent = 0.5 * (max_x - min_x).max(max_y - min_y);
    if half_extent < context.min_radius {
        stats.size_culled += 1;
        return;
    }
    if context.options.cull_outside_viewport
        && (max_x < 0.0
            || max_y < 0.0
            || min_x > context.viewport.width as f32
            || min_y > context.viewport.height as f32)
    {
        stats.frustum_culled += 1;
        return;
    }
    let area = ((max_x - min_x) * (max_y - min_y)).max(0.0);
    let importance = opacity * area;
    if !importance.is_finite() {
        stats.invalid_culled += 1;
        return;
    }
    let depth = depth_sum / 3.0;
    candidates.push(Candidate {
        set,
        index,
        key: quantize_depth(depth, context.camera.near, context.camera.far),
        importance,
    });
    stats.submitted += 1;
}

fn project_center(view: &View, view_position: Vec3) -> Option<[f32; 2]> {
    let projected = view.project_view_position(view_position);
    if projected.x.is_finite() && projected.y.is_finite() {
        Some([projected.x, projected.y])
    } else {
        None
    }
}

fn footprint_radius(covariance: [[f32; 2]; 2]) -> Option<f32> {
    let a = covariance[0][0];
    let b = covariance[0][1];
    let c = covariance[1][1];
    let determinant = a * c - b * b;
    if !determinant.is_finite() || determinant <= 1.0e-9 {
        return None;
    }
    let trace = a + c;
    let discriminant = ((a - c) * (a - c) + 4.0 * b * b).sqrt();
    let largest = 0.5 * (trace + discriminant);
    if !largest.is_finite() || largest <= 0.0 {
        return None;
    }
    let radius = 3.0 * largest.sqrt();
    radius.is_finite().then_some(radius)
}

fn touches_viewport(center: [f32; 2], radius: f32, viewport: Viewport) -> bool {
    let width = viewport.width as f32;
    let height = viewport.height as f32;
    center[0] + radius >= 0.0
        && center[1] + radius >= 0.0
        && center[0] - radius <= width
        && center[1] - radius <= height
}

fn bounds(points: &[[f32; 2]; 3]) -> (f32, f32, f32, f32) {
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for point in points {
        min_x = min_x.min(point[0]);
        max_x = max_x.max(point[0]);
        min_y = min_y.min(point[1]);
        max_y = max_y.max(point[1]);
    }
    (min_x, max_x, min_y, max_y)
}

fn edge(a: [f32; 2], b: [f32; 2], point: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (point[1] - a[1]) - (b[1] - a[1]) * (point[0] - a[0])
}
