//! Bounded uniform spatial chunks for blended primitive sets.
//!
//! A [`ChunkLayout`] assigns every Gaussian and soft triangle to one cell of a
//! uniform 3D grid. [`crate::select_lod_with_chunks`] visits only chunks whose
//! conservative projected bounds can touch the viewport, while keeping the
//! per-primitive culling and budget policy unchanged. Opaque meshes are not
//! chunked: they never sort and the depth buffer resolves them.
//!
//! The layout is deterministic for a fixed scene and chunk size. It is built
//! once and reused across camera frames; rebuilding it per frame would cost
//! more than the culling it enables.

use crate::camera::{Camera, View};
use crate::error::SplatError;
use crate::math::{self, Vec3};
use crate::primitive::{PrimitiveSet, SplatScene};
use crate::raster::Viewport;

/// Upper bound on chunks in one set, so a tiny chunk size cannot allocate
/// without limit.
pub const MAX_CHUNKS: usize = 65_536;
/// Upper bound on one grid axis.
pub const MAX_CHUNK_AXIS: usize = 128;
/// Screen-space margin used before culling a chunk as off-screen.
///
/// The EWA low-pass term gives a point Gaussian a three-sigma radius near
/// 1.64 px, so a contribution can reach a few pixels outside its projected
/// centre. The margin keeps chunk culling conservative.
pub const CHUNK_SCREEN_MARGIN_PX: f32 = 8.0;

/// One spatial chunk with its conservative world bounds.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Chunk {
    pub(crate) min: Vec3,
    pub(crate) max: Vec3,
    pub(crate) indices: Vec<u32>,
}

impl Chunk {
    fn empty() -> Self {
        Self {
            min: [f32::INFINITY; 3],
            max: [f32::NEG_INFINITY; 3],
            indices: Vec::new(),
        }
    }

    fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    fn include(&mut self, min: Vec3, max: Vec3) {
        self.min = [
            self.min[0].min(min[0]),
            self.min[1].min(min[1]),
            self.min[2].min(min[2]),
        ];
        self.max = [
            self.max[0].max(max[0]),
            self.max[1].max(max[1]),
            self.max[2].max(max[2]),
        ];
    }
}

/// Per-set chunk assignment and bounds.
#[derive(Clone, Debug, PartialEq)]
pub struct SetChunks {
    primitive_count: usize,
    pub(crate) chunks: Vec<Chunk>,
}

impl SetChunks {
    fn empty(primitive_count: usize) -> Self {
        Self {
            primitive_count,
            chunks: Vec::new(),
        }
    }

    /// Primitive count the layout was built for.
    #[must_use]
    pub const fn primitive_count(&self) -> usize {
        self.primitive_count
    }

    /// Chunk count in this set; zero for opaque meshes and empty sets.
    #[must_use]
    pub fn chunks(&self) -> usize {
        self.chunks.len()
    }
}

/// Spatial chunk layout built from one scene.
#[derive(Clone, Debug, PartialEq)]
pub struct ChunkLayout {
    sets: Vec<SetChunks>,
}

impl ChunkLayout {
    /// Builds a bounded uniform grid with about-`chunk_size` cells.
    ///
    /// # Errors
    ///
    /// Returns [`SplatError::InvalidChunking`] for a non-finite or
    /// non-positive size, or when the grid would exceed [`MAX_CHUNKS`].
    pub fn build(scene: &SplatScene, chunk_size: f32) -> Result<Self, SplatError> {
        if !chunk_size.is_finite() || chunk_size <= 0.0 {
            return Err(SplatError::InvalidChunking {
                detail: "chunk size must be finite and positive",
            });
        }
        let mut sets = Vec::with_capacity(scene.sets().len());
        for set in scene.sets() {
            let chunks = match set {
                PrimitiveSet::Gaussians(items) => build_gaussians(items, chunk_size)?,
                PrimitiveSet::SoftTriangles(items) => build_triangles(items, chunk_size)?,
                PrimitiveSet::Mesh(mesh) => SetChunks::empty(mesh.faces.len()),
            };
            sets.push(chunks);
        }
        Ok(Self { sets })
    }

    /// Chunk assignment for set `index`.
    #[must_use]
    pub fn set(&self, index: usize) -> Option<&SetChunks> {
        self.sets.get(index)
    }

    /// Number of sets the layout covers.
    #[must_use]
    pub fn len(&self) -> usize {
        self.sets.len()
    }

    /// Whether the scene had no sets.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.sets.is_empty()
    }

    pub(crate) fn matches(&self, scene: &SplatScene) -> bool {
        self.sets.len() == scene.sets().len()
            && self.sets.iter().zip(scene.sets()).all(|(chunks, set)| {
                let count = match set {
                    PrimitiveSet::Gaussians(items) => items.len(),
                    PrimitiveSet::SoftTriangles(items) => items.len(),
                    PrimitiveSet::Mesh(mesh) => mesh.faces.len(),
                };
                chunks.primitive_count == count
            })
    }
}

/// Counts from one chunked LOD selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChunkSelectionStats {
    /// Chunks in the layout.
    pub chunks_total: usize,
    /// Chunks whose primitives were visited.
    pub chunks_tested: usize,
    /// Chunks skipped by the conservative frustum test.
    pub chunks_culled: usize,
    /// Primitives inside culled chunks, never visited.
    pub primitives_skipped: usize,
}

impl ChunkSelectionStats {
    /// Chunks skipped by the frustum test.
    #[must_use]
    pub const fn chunks_skipped(self) -> usize {
        self.chunks_culled
    }
}

fn build_gaussians(
    items: &[crate::primitive::Gaussian],
    chunk_size: f32,
) -> Result<SetChunks, SplatError> {
    build_set(items.len(), chunk_size, |index| {
        gaussian_bounds(&items[index])
    })
}

fn build_triangles(
    items: &[crate::primitive::SoftTriangle],
    chunk_size: f32,
) -> Result<SetChunks, SplatError> {
    build_set(items.len(), chunk_size, |index| {
        triangle_bounds(&items[index])
    })
}

fn gaussian_bounds(gaussian: &crate::primitive::Gaussian) -> Option<(Vec3, Vec3)> {
    if !math::is_finite3(gaussian.position) || !math::is_finite3(gaussian.scale) {
        return None;
    }
    let radius = 3.0
        * gaussian.scale[0]
            .abs()
            .max(gaussian.scale[1].abs())
            .max(gaussian.scale[2].abs());
    if !radius.is_finite() {
        return None;
    }
    debug_assert!(radius >= 0.0);
    let min = [
        gaussian.position[0] - radius,
        gaussian.position[1] - radius,
        gaussian.position[2] - radius,
    ];
    let max = [
        gaussian.position[0] + radius,
        gaussian.position[1] + radius,
        gaussian.position[2] + radius,
    ];
    debug_assert!(min[0] <= max[0]);
    Some((min, max))
}

fn triangle_bounds(triangle: &crate::primitive::SoftTriangle) -> Option<(Vec3, Vec3)> {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for vertex in triangle.vertices {
        if !math::is_finite3(vertex) {
            return None;
        }
        min = [
            min[0].min(vertex[0]),
            min[1].min(vertex[1]),
            min[2].min(vertex[2]),
        ];
        max = [
            max[0].max(vertex[0]),
            max[1].max(vertex[1]),
            max[2].max(vertex[2]),
        ];
    }
    debug_assert!(min[0] <= max[0]);
    debug_assert!(min[2] <= max[2]);
    Some((min, max))
}

fn build_set(
    primitive_count: usize,
    chunk_size: f32,
    bounds: impl Fn(usize) -> Option<(Vec3, Vec3)>,
) -> Result<SetChunks, SplatError> {
    debug_assert!(chunk_size.is_finite() && chunk_size > 0.0);
    let mut global_min = [f32::INFINITY; 3];
    let mut global_max = [f32::NEG_INFINITY; 3];
    let mut any = false;
    for index in 0..primitive_count {
        if let Some((min, max)) = bounds(index) {
            any = true;
            global_min = [
                global_min[0].min(min[0]),
                global_min[1].min(min[1]),
                global_min[2].min(min[2]),
            ];
            global_max = [
                global_max[0].max(max[0]),
                global_max[1].max(max[1]),
                global_max[2].max(max[2]),
            ];
        }
    }
    if !any {
        return Ok(SetChunks::empty(primitive_count));
    }
    let dims = grid_dims(global_min, global_max, chunk_size)?;
    let total = dims[0].saturating_mul(dims[1]).saturating_mul(dims[2]);
    if total > MAX_CHUNKS {
        return Err(SplatError::InvalidChunking {
            detail: "chunk grid exceeds the bounded chunk budget",
        });
    }
    let mut chunks = vec![Chunk::empty(); total];
    for index in 0..primitive_count {
        let Some((min, max)) = bounds(index) else {
            continue;
        };
        let centre = [
            (min[0] + max[0]) * 0.5,
            (min[1] + max[1]) * 0.5,
            (min[2] + max[2]) * 0.5,
        ];
        let axis = [
            axis_index(centre[0], global_min[0], chunk_size, dims[0]),
            axis_index(centre[1], global_min[1], chunk_size, dims[1]),
            axis_index(centre[2], global_min[2], chunk_size, dims[2]),
        ];
        let linear = axis[2]
            .saturating_mul(dims[1])
            .saturating_add(axis[1])
            .saturating_mul(dims[0])
            .saturating_add(axis[0]);
        let chunk = &mut chunks[linear];
        chunk.include(min, max);
        if let Ok(prim_idx) = u32::try_from(index) {
            chunk.indices.push(prim_idx);
        }
    }
    debug_assert_eq!(chunks.len(), total);
    Ok(SetChunks {
        primitive_count,
        chunks,
    })
}

fn grid_dims(min: Vec3, max: Vec3, chunk_size: f32) -> Result<[usize; 3], SplatError> {
    let mut dims = [1_usize; 3];
    for axis in 0..3 {
        let extent = (max[axis] - min[axis]).max(0.0);
        let cells = (extent / chunk_size).ceil();
        if !cells.is_finite() || cells > MAX_CHUNK_AXIS as f32 {
            return Err(SplatError::InvalidChunking {
                detail: "chunk axis exceeds the bounded axis budget",
            });
        }
        dims[axis] = (cells as usize).max(1);
    }
    Ok(dims)
}

fn axis_index(value: f32, origin: f32, chunk_size: f32, dim: usize) -> usize {
    let relative = (value - origin) / chunk_size;
    if !relative.is_finite() {
        return 0;
    }
    (relative.floor() as isize).clamp(0, dim as isize - 1) as usize
}

/// Whether the chunk's conservative world bounds can touch the viewport.
pub(crate) fn chunk_may_be_visible(
    view: &View,
    camera: &Camera,
    viewport: Viewport,
    chunk: &Chunk,
) -> bool {
    debug_assert!(viewport.width > 0 && viewport.height > 0);
    if chunk.is_empty() {
        return false;
    }
    debug_assert!(camera.far > view.near);
    let mut any_in_front = false;
    let mut any_within_far = false;
    let mut straddles_near = false;
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for corner in corners(chunk.min, chunk.max) {
        let position = view.view_position(corner);
        if !position[2].is_finite() {
            return true;
        }
        if position[2] > view.near {
            any_in_front = true;
        } else {
            straddles_near = true;
        }
        if position[2] <= camera.far {
            any_within_far = true;
        }
        if position[2] > view.near {
            let projected = view.project_view_position(position);
            if projected.x.is_finite() && projected.y.is_finite() {
                min_x = min_x.min(projected.x);
                max_x = max_x.max(projected.x);
                min_y = min_y.min(projected.y);
                max_y = max_y.max(projected.y);
            } else {
                return true;
            }
        }
    }
    if !any_in_front || !any_within_far {
        return false;
    }
    if straddles_near {
        return true;
    }
    let margin = CHUNK_SCREEN_MARGIN_PX;
    max_x >= -margin
        && min_x <= viewport.width as f32 + margin
        && max_y >= -margin
        && min_y <= viewport.height as f32 + margin
}

fn corners(min: Vec3, max: Vec3) -> [Vec3; 8] {
    [
        [min[0], min[1], min[2]],
        [max[0], min[1], min[2]],
        [min[0], max[1], min[2]],
        [max[0], max[1], min[2]],
        [min[0], min[1], max[2]],
        [max[0], min[1], max[2]],
        [min[0], max[1], max[2]],
        [max[0], max[1], max[2]],
    ]
}
