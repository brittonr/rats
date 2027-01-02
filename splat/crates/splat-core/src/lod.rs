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
use crate::chunks::{ChunkLayout, ChunkSelectionStats, SetChunks, chunk_may_be_visible};
use crate::error::SplatError;
use crate::math::{self, Vec3};
use crate::primitive::{GaussianCloud, PrimitiveSet, SoftTriangle, SplatScene};
use crate::raster::Viewport;
use crate::sort::{SortOrder, quantize_depth, radix_sort_keyed_chunks, worker_thread_count};

/// Minimum primitives per worker thread before spawning parallel LOD culling.
const PARALLEL_LOD_MIN_PER_THREAD: usize = 32_768;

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
            .saturating_add(self.opacity_culled)
            .saturating_add(self.size_culled)
            .saturating_add(self.frustum_culled)
            .saturating_add(self.invalid_culled)
            .saturating_add(self.budget_dropped)
    }

    fn merge(&mut self, other: Self) {
        self.submitted = self.submitted.saturating_add(other.submitted);
        self.opacity_culled = self.opacity_culled.saturating_add(other.opacity_culled);
        self.size_culled = self.size_culled.saturating_add(other.size_culled);
        self.frustum_culled = self.frustum_culled.saturating_add(other.frustum_culled);
        self.invalid_culled = self.invalid_culled.saturating_add(other.invalid_culled);
        self.budget_dropped = self.budget_dropped.saturating_add(other.budget_dropped);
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

#[derive(Clone, Copy)]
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
    debug_assert!(viewport.width > 0 && viewport.height > 0);
    debug_assert!(camera.far > camera.near);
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

    let total_sortable: usize = scene
        .sets()
        .iter()
        .map(|set| match set {
            PrimitiveSet::Gaussians(items) => items.len(),
            PrimitiveSet::SoftTriangles(items) => items.len(),
            PrimitiveSet::Mesh(_) => 0,
        })
        .sum();

    if total_sortable <= options.max_primitives {
        return select_lod_unbudgeted(scene, &context, layout);
    }

    select_lod_budgeted(scene, &context, layout, total_sortable)
}

/// Fast path when `total_sortable <= options.max_primitives`: no primitive can
/// be dropped by the global budget, so importance sorting is skipped completely
/// and each set collects compact `(key, index)` pairs directly.
fn select_lod_unbudgeted(
    scene: &SplatScene,
    context: &CullContext<'_>,
    layout: Option<&ChunkLayout>,
) -> Result<LodSelection, SplatError> {
    let set_count = scene.sets().len();
    debug_assert!(context.viewport.width > 0 && context.viewport.height > 0);
    let mut chunk_stats = layout.map(|_| ChunkSelectionStats::default());
    let mut stats = vec![LodStats::default(); set_count];
    let mut orders = Vec::with_capacity(set_count);

    for (set_index, set) in scene.sets().iter().enumerate() {
        let set_layout = layout.and_then(|layout| layout.set(set_index));
        match set {
            PrimitiveSet::Mesh(_) => orders.push(SortOrder::Submission),
            PrimitiveSet::Gaussians(items) => {
                let cloud = scene.gaussian_cloud(set_index);
                let ordered = match (set_layout.filter(|s| !s.chunks.is_empty()), cloud) {
                    (None, Some(cloud)) => {
                        let chunks = collect_gaussians_cloud_pairs_parallel(
                            cloud,
                            context,
                            &mut stats[set_index],
                        );
                        radix_sort_keyed_chunks(&chunks, true)
                    }
                    (Some(set_chunks), Some(cloud)) => {
                        let mut pairs = Vec::with_capacity(items.len());
                        visit_chunks_impl(
                            set_chunks,
                            context,
                            &mut chunk_stats,
                            |indices, set_stats| {
                                collect_gaussians_cloud_pairs_indexed(
                                    cloud, indices, context, set_stats, &mut pairs,
                                );
                            },
                            &mut stats[set_index],
                        );
                        radix_sort_keyed_chunks(&[pairs], false)
                    }
                    (_, None) => Vec::new(),
                };
                stats[set_index].submitted = ordered.len();
                orders.push(SortOrder::Radix(ordered));
            }
            PrimitiveSet::SoftTriangles(items) => {
                let mut pairs = Vec::with_capacity(items.len());
                let ascending = match set_layout.filter(|s| !s.chunks.is_empty()) {
                    Some(set_chunks) => {
                        visit_chunks_impl(
                            set_chunks,
                            context,
                            &mut chunk_stats,
                            |indices, set_stats| {
                                for &index in indices {
                                    if let Ok(idx) = usize::try_from(index)
                                        && let Some(triangle) = items.get(idx)
                                        && let Some((key, _)) =
                                            cull_soft_triangle(triangle, context, set_stats)
                                    {
                                        pairs.push((key, index));
                                    }
                                }
                            },
                            &mut stats[set_index],
                        );
                        false
                    }
                    None => {
                        for (idx, triangle) in items.iter().enumerate() {
                            if let Ok(index) = u32::try_from(idx)
                                && let Some((key, _)) =
                                    cull_soft_triangle(triangle, context, &mut stats[set_index])
                            {
                                pairs.push((key, index));
                            }
                        }
                        true
                    }
                };
                let ordered = radix_sort_keyed_chunks(&[pairs], ascending);
                stats[set_index].submitted = ordered.len();
                orders.push(SortOrder::Radix(ordered));
            }
        }
    }
    debug_assert_eq!(orders.len(), set_count);
    Ok(LodSelection {
        orders,
        stats,
        chunk_stats,
    })
}

/// General path when `total_sortable > options.max_primitives`: collects
/// candidates (in parallel for unchunked Gaussian clouds), skips importance
/// sorting if post-cull count fits in budget, or uses O(N) `select_nth_unstable_by`
/// to keep the top `max_primitives` candidates deterministically.
fn select_lod_budgeted(
    scene: &SplatScene,
    context: &CullContext<'_>,
    layout: Option<&ChunkLayout>,
    total_sortable: usize,
) -> Result<LodSelection, SplatError> {
    let set_count = scene.sets().len();
    debug_assert!(total_sortable > context.options.max_primitives);
    let mut chunk_stats = layout.map(|_| ChunkSelectionStats::default());
    let mut stats = vec![LodStats::default(); set_count];
    let mut candidates: Vec<Candidate> = Vec::with_capacity(total_sortable);

    for (set_index, set) in scene.sets().iter().enumerate() {
        let set_layout = layout.and_then(|layout| layout.set(set_index));
        match set {
            PrimitiveSet::Gaussians(_) => {
                if let Some(cloud) = scene.gaussian_cloud(set_index) {
                    match set_layout.filter(|s| !s.chunks.is_empty()) {
                        None => {
                            collect_gaussians_cloud_candidates_parallel(
                                set_index,
                                cloud,
                                context,
                                &mut stats[set_index],
                                &mut candidates,
                            );
                        }
                        Some(set_chunks) => {
                            visit_chunks_impl(
                                set_chunks,
                                context,
                                &mut chunk_stats,
                                |indices, set_stats| {
                                    collect_gaussians_cloud_candidates_indexed(
                                        set_index,
                                        cloud,
                                        indices,
                                        context,
                                        set_stats,
                                        &mut candidates,
                                    );
                                },
                                &mut stats[set_index],
                            );
                        }
                    }
                }
            }
            PrimitiveSet::SoftTriangles(items) => match set_layout.filter(|s| !s.chunks.is_empty())
            {
                None => {
                    for (idx, triangle) in items.iter().enumerate() {
                        if let Ok(index) = u32::try_from(idx)
                            && let Some((key, importance)) =
                                cull_soft_triangle(triangle, context, &mut stats[set_index])
                        {
                            candidates.push(Candidate {
                                set: set_index,
                                index,
                                key,
                                importance,
                            });
                        }
                    }
                }
                Some(set_chunks) => {
                    visit_chunks_impl(
                        set_chunks,
                        context,
                        &mut chunk_stats,
                        |indices, set_stats| {
                            for &index in indices {
                                if let Ok(idx) = usize::try_from(index)
                                    && let Some(triangle) = items.get(idx)
                                    && let Some((key, importance)) =
                                        cull_soft_triangle(triangle, context, set_stats)
                                {
                                    candidates.push(Candidate {
                                        set: set_index,
                                        index,
                                        key,
                                        importance,
                                    });
                                }
                            }
                        },
                        &mut stats[set_index],
                    );
                }
            },
            PrimitiveSet::Mesh(_) => {}
        }
    }

    let candidate_counts: Vec<usize> = stats.iter().map(|s| s.submitted).collect();
    let max_primitives = context.options.max_primitives;
    let budget_truncated = candidates.len() > max_primitives;
    if budget_truncated {
        if max_primitives == 0 {
            candidates.clear();
        } else {
            candidates.select_nth_unstable_by(max_primitives, compare_candidates);
            candidates.truncate(max_primitives);
        }
    }

    let mut selected: Vec<Vec<(u16, u32)>> = vec![Vec::new(); set_count];
    for candidate in &candidates {
        selected[candidate.set].push((candidate.key, candidate.index));
    }
    let indices_ascending = !budget_truncated && layout.is_none();
    let mut orders = Vec::with_capacity(set_count);
    for (set_index, set) in scene.sets().iter().enumerate() {
        match set {
            PrimitiveSet::Mesh(_) => orders.push(SortOrder::Submission),
            PrimitiveSet::Gaussians(_) | PrimitiveSet::SoftTriangles(_) => {
                let kept = std::mem::take(&mut selected[set_index]);
                let ordered = radix_sort_keyed_chunks(&[kept], indices_ascending);
                stats[set_index].submitted = ordered.len();
                stats[set_index].budget_dropped =
                    candidate_counts[set_index].saturating_sub(ordered.len());
                orders.push(SortOrder::Radix(ordered));
            }
        }
    }
    debug_assert_eq!(orders.len(), set_count);
    Ok(LodSelection {
        orders,
        stats,
        chunk_stats,
    })
}

#[inline]
fn compare_candidates(left: &Candidate, right: &Candidate) -> std::cmp::Ordering {
    right
        .importance
        .partial_cmp(&left.importance)
        .unwrap_or(std::cmp::Ordering::Equal)
        .then_with(|| (left.set, left.index).cmp(&(right.set, right.index)))
}

struct CullContext<'a> {
    view: &'a View,
    camera: &'a Camera,
    viewport: Viewport,
    options: &'a LodOptions,
    min_opacity: f32,
    min_radius: f32,
}

fn visit_chunks_impl(
    set_chunks: &SetChunks,
    context: &CullContext<'_>,
    chunk_stats: &mut Option<ChunkSelectionStats>,
    mut collect: impl FnMut(&[u32], &mut LodStats),
    stats: &mut LodStats,
) {
    #[cfg(feature = "tracing")]
    let _span = tracing::info_span!(
        "splat.chunk_cull",
        component = "splat-core",
        chunks = set_chunks.chunks.len() as u64
    )
    .entered();
    debug_assert!(!set_chunks.chunks.is_empty());
    for chunk in &set_chunks.chunks {
        if let Some(counts) = chunk_stats.as_mut() {
            counts.chunks_total = counts.chunks_total.saturating_add(1);
        }
        if !chunk_may_be_visible(context.view, context.camera, context.viewport, chunk) {
            if let Some(counts) = chunk_stats.as_mut() {
                counts.chunks_culled = counts.chunks_culled.saturating_add(1);
                counts.primitives_skipped = counts
                    .primitives_skipped
                    .saturating_add(chunk.indices.len());
            }
            continue;
        }
        if let Some(counts) = chunk_stats.as_mut() {
            counts.chunks_tested = counts.chunks_tested.saturating_add(1);
        }
        collect(&chunk.indices, stats);
    }
    debug_assert!(stats.candidates() <= set_chunks.primitive_count());
}

fn collect_gaussians_cloud_pairs_parallel(
    cloud: &GaussianCloud,
    context: &CullContext<'_>,
    stats: &mut LodStats,
) -> Vec<Vec<(u16, u32)>> {
    let len = cloud.len();
    debug_assert_eq!(cloud.scales().len(), len);
    if len == 0 {
        return Vec::new();
    }
    let threads = worker_thread_count(len, PARALLEL_LOD_MIN_PER_THREAD);
    if threads <= 1 {
        let mut pairs = Vec::with_capacity(len);
        collect_gaussians_range_pairs(cloud, 0, len, context, stats, &mut pairs);
        debug_assert!(stats.submitted <= len);
        return vec![pairs];
    }

    let chunk_size = len.div_ceil(threads);
    let mut parts: Vec<Vec<(u16, u32)>> = Vec::with_capacity(threads);
    std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(threads);
        let mut start = 0_usize;
        while start < len {
            let end = start.saturating_add(chunk_size).min(len);
            handles.push(scope.spawn(move || {
                let mut local_stats = LodStats::default();
                let mut local_pairs = Vec::with_capacity(end.saturating_sub(start));
                collect_gaussians_range_pairs(
                    cloud,
                    start,
                    end,
                    context,
                    &mut local_stats,
                    &mut local_pairs,
                );
                (local_stats, local_pairs)
            }));
            start = end;
        }
        for handle in handles {
            if let Ok((local_stats, local_pairs)) = handle.join() {
                stats.merge(local_stats);
                parts.push(local_pairs);
            }
        }
    });
    debug_assert!(stats.submitted <= len);
    parts
}

fn collect_gaussians_range_pairs(
    cloud: &GaussianCloud,
    start: usize,
    end: usize,
    context: &CullContext<'_>,
    stats: &mut LodStats,
    pairs: &mut Vec<(u16, u32)>,
) {
    let positions = cloud.positions();
    let scales = cloud.scales();
    let rotations = cloud.rotations();
    let opacities = cloud.opacities();
    let colors = cloud.colors();
    debug_assert!(end <= positions.len());
    debug_assert!(start <= end);
    for idx in start..end {
        if let Ok(index) = u32::try_from(idx)
            && let Some((key, _)) = cull_gaussian_fields(
                positions[idx],
                scales[idx],
                rotations[idx],
                opacities[idx],
                colors[idx],
                context,
                stats,
            )
        {
            pairs.push((key, index));
        }
    }
}

fn collect_gaussians_cloud_pairs_indexed(
    cloud: &GaussianCloud,
    indices: &[u32],
    context: &CullContext<'_>,
    stats: &mut LodStats,
    pairs: &mut Vec<(u16, u32)>,
) {
    let positions = cloud.positions();
    let scales = cloud.scales();
    let rotations = cloud.rotations();
    let opacities = cloud.opacities();
    let colors = cloud.colors();
    debug_assert_eq!(positions.len(), colors.len());
    for &index in indices {
        if let Ok(idx) = usize::try_from(index)
            && idx < positions.len()
            && let Some((key, _)) = cull_gaussian_fields(
                positions[idx],
                scales[idx],
                rotations[idx],
                opacities[idx],
                colors[idx],
                context,
                stats,
            )
        {
            pairs.push((key, index));
        }
    }
    debug_assert!(pairs.len() <= positions.len());
}

fn collect_gaussians_cloud_candidates_parallel(
    set: usize,
    cloud: &GaussianCloud,
    context: &CullContext<'_>,
    stats: &mut LodStats,
    candidates: &mut Vec<Candidate>,
) {
    let len = cloud.len();
    debug_assert_eq!(cloud.scales().len(), len);
    if len == 0 {
        return;
    }
    let threads = worker_thread_count(len, PARALLEL_LOD_MIN_PER_THREAD);
    if threads <= 1 {
        collect_gaussians_range_candidates(set, cloud, 0, len, context, stats, candidates);
        debug_assert!(stats.submitted <= len);
        return;
    }

    let chunk_size = len.div_ceil(threads);
    std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(threads);
        let mut start = 0_usize;
        while start < len {
            let end = start.saturating_add(chunk_size).min(len);
            handles.push(scope.spawn(move || {
                let mut local_stats = LodStats::default();
                let mut local = Vec::with_capacity(end.saturating_sub(start));
                collect_gaussians_range_candidates(
                    set,
                    cloud,
                    start,
                    end,
                    context,
                    &mut local_stats,
                    &mut local,
                );
                (local_stats, local)
            }));
            start = end;
        }
        for handle in handles {
            if let Ok((local_stats, local)) = handle.join() {
                stats.merge(local_stats);
                candidates.extend(local);
            }
        }
    });
    debug_assert!(stats.submitted <= len);
}

fn collect_gaussians_range_candidates(
    set: usize,
    cloud: &GaussianCloud,
    start: usize,
    end: usize,
    context: &CullContext<'_>,
    stats: &mut LodStats,
    candidates: &mut Vec<Candidate>,
) {
    let positions = cloud.positions();
    let scales = cloud.scales();
    let rotations = cloud.rotations();
    let opacities = cloud.opacities();
    let colors = cloud.colors();
    debug_assert!(end <= positions.len());
    debug_assert!(start <= end);
    for idx in start..end {
        if let Ok(index) = u32::try_from(idx)
            && let Some((key, importance)) = cull_gaussian_fields(
                positions[idx],
                scales[idx],
                rotations[idx],
                opacities[idx],
                colors[idx],
                context,
                stats,
            )
        {
            candidates.push(Candidate {
                set,
                index,
                key,
                importance,
            });
        }
    }
}

fn collect_gaussians_cloud_candidates_indexed(
    set: usize,
    cloud: &GaussianCloud,
    indices: &[u32],
    context: &CullContext<'_>,
    stats: &mut LodStats,
    candidates: &mut Vec<Candidate>,
) {
    let positions = cloud.positions();
    let scales = cloud.scales();
    let rotations = cloud.rotations();
    let opacities = cloud.opacities();
    let colors = cloud.colors();
    debug_assert_eq!(positions.len(), colors.len());
    for &index in indices {
        if let Ok(idx) = usize::try_from(index)
            && idx < positions.len()
            && let Some((key, importance)) = cull_gaussian_fields(
                positions[idx],
                scales[idx],
                rotations[idx],
                opacities[idx],
                colors[idx],
                context,
                stats,
            )
        {
            candidates.push(Candidate {
                set,
                index,
                key,
                importance,
            });
        }
    }
    debug_assert!(stats.submitted <= positions.len());
}

#[inline]
fn cull_gaussian_fields(
    position: [f32; 3],
    scale: [f32; 3],
    rotation: [f32; 4],
    raw_opacity: f32,
    color: [f32; 3],
    context: &CullContext<'_>,
    stats: &mut LodStats,
) -> Option<(u16, f32)> {
    debug_assert!(context.viewport.width > 0 && context.viewport.height > 0);
    if !math::is_finite3(position)
        || !math::is_finite3(scale)
        || !raw_opacity.is_finite()
        || !math::is_finite3(color)
    {
        stats.invalid_culled = stats.invalid_culled.saturating_add(1);
        return None;
    }
    let opacity = raw_opacity.clamp(0.0, 1.0);
    if opacity < context.min_opacity {
        stats.opacity_culled = stats.opacity_culled.saturating_add(1);
        return None;
    }
    let view_position = context.view.view_position(position);
    let depth = view_position[2];
    if !depth.is_finite() || depth <= context.view.near || depth > context.camera.far {
        stats.frustum_culled = stats.frustum_culled.saturating_add(1);
        return None;
    }
    let Some(projected) = project_center(context.view, view_position) else {
        stats.invalid_culled = stats.invalid_culled.saturating_add(1);
        return None;
    };
    let covariance = math::gaussian_covariance(scale, math::normalize_quaternion(rotation));
    let Some(projected_covariance) = context.view.project_covariance(covariance, view_position)
    else {
        stats.size_culled = stats.size_culled.saturating_add(1);
        return None;
    };
    let Some(radius) = footprint_radius(projected_covariance) else {
        stats.size_culled = stats.size_culled.saturating_add(1);
        return None;
    };
    if radius < context.min_radius {
        stats.size_culled = stats.size_culled.saturating_add(1);
        return None;
    }
    if context.options.cull_outside_viewport
        && !touches_viewport(projected, radius, context.viewport)
    {
        stats.frustum_culled = stats.frustum_culled.saturating_add(1);
        return None;
    }
    let importance = opacity * radius * radius;
    if !importance.is_finite() {
        stats.invalid_culled = stats.invalid_culled.saturating_add(1);
        return None;
    }
    stats.submitted = stats.submitted.saturating_add(1);
    debug_assert!(radius >= context.min_radius);
    Some((
        quantize_depth(depth, context.camera.near, context.camera.far),
        importance,
    ))
}

fn cull_soft_triangle(
    triangle: &SoftTriangle,
    context: &CullContext<'_>,
    stats: &mut LodStats,
) -> Option<(u16, f32)> {
    debug_assert!(context.viewport.width > 0 && context.viewport.height > 0);
    if !triangle.opacity.is_finite()
        || !triangle.sigma.is_finite()
        || !math::is_finite3(triangle.color)
    {
        stats.invalid_culled = stats.invalid_culled.saturating_add(1);
        return None;
    }
    let opacity = triangle.opacity.clamp(0.0, 1.0);
    if opacity < context.min_opacity {
        stats.opacity_culled = stats.opacity_culled.saturating_add(1);
        return None;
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
        stats.frustum_culled = stats.frustum_culled.saturating_add(1);
        return None;
    }
    let (min_x, max_x, min_y, max_y) = bounds(&points);
    let area = edge(points[0], points[1], points[2]);
    if !area.is_finite() || area.abs() < 1.0e-6 {
        stats.size_culled = stats.size_culled.saturating_add(1);
        return None;
    }
    let half_extent = 0.5 * (max_x - min_x).max(max_y - min_y);
    if half_extent < context.min_radius {
        stats.size_culled = stats.size_culled.saturating_add(1);
        return None;
    }
    if context.options.cull_outside_viewport
        && (max_x < 0.0
            || max_y < 0.0
            || min_x > context.viewport.width as f32
            || min_y > context.viewport.height as f32)
    {
        stats.frustum_culled = stats.frustum_culled.saturating_add(1);
        return None;
    }
    let area = ((max_x - min_x) * (max_y - min_y)).max(0.0);
    let importance = opacity * area;
    if !importance.is_finite() {
        stats.invalid_culled = stats.invalid_culled.saturating_add(1);
        return None;
    }
    let depth = depth_sum / 3.0;
    stats.submitted = stats.submitted.saturating_add(1);
    debug_assert!(half_extent >= context.min_radius);
    Some((
        quantize_depth(depth, context.camera.near, context.camera.far),
        importance,
    ))
}

#[inline]
fn project_center(view: &View, view_position: Vec3) -> Option<[f32; 2]> {
    let projected = view.project_view_position(view_position);
    if projected.x.is_finite() && projected.y.is_finite() {
        Some([projected.x, projected.y])
    } else {
        None
    }
}

#[inline]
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

#[inline]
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

#[inline]
fn edge(a: [f32; 2], b: [f32; 2], point: [f32; 2]) -> f32 {
    (b[0] - a[0]) * (point[1] - a[1]) - (b[1] - a[1]) * (point[0] - a[0])
}
