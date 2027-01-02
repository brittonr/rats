//! Deterministic per-primitive depth sorting.
//!
//! Gaussians and soft triangles are sorted front to back with a stable
//! two-pass 16-bit radix sort over quantized view depth. Stable radix order
//! preserves submission order for equal keys, which is exactly what a naive
//! comparison sort on `(key, index)` produces. Opaque meshes are never sorted.

use crate::camera::Camera;
use crate::error::SplatError;
use crate::primitive::{PrimitiveSet, SplatScene};

/// Ordering produced for one primitive set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SortOrder {
    /// Front-to-back primitive indices.
    Radix(Vec<u32>),
    /// Submission order; opaque meshes are drawn through a depth buffer.
    Submission,
}

impl SortOrder {
    /// The ordered indices, when this set was sorted.
    #[must_use]
    pub fn indices(&self) -> Option<&[u32]> {
        match self {
            Self::Radix(indices) => Some(indices),
            Self::Submission => None,
        }
    }
}

/// Per-set ordering for a whole scene.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortedScene {
    orders: Vec<SortOrder>,
}

impl SortedScene {
    /// The ordering for set `index`.
    #[must_use]
    pub fn order(&self, index: usize) -> Option<&SortOrder> {
        self.orders.get(index)
    }

    /// The ordered indices for set `index`, if it was sorted.
    #[must_use]
    pub fn indices(&self, index: usize) -> Option<&[u32]> {
        self.order(index).and_then(SortOrder::indices)
    }

    /// Whether set `index` required and received a depth sort.
    #[must_use]
    pub fn is_sorted(&self, index: usize) -> bool {
        matches!(self.order(index), Some(SortOrder::Radix(_)))
    }

    /// Number of per-set orderings.
    #[must_use]
    pub fn len(&self) -> usize {
        self.orders.len()
    }

    /// Whether the scene had no sets.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.orders.is_empty()
    }

    /// All per-set orderings in scene order.
    #[must_use]
    pub fn orders(&self) -> &[SortOrder] {
        &self.orders
    }
}

/// Quantizes view depth into the 16-bit radix key, near to far.
///
/// Non-finite depths sort last. Depths at or behind the near plane clamp to
/// key 0; depths at or beyond the far plane clamp to 65535.
#[must_use]
pub fn quantize_depth(depth: f32, near: f32, far: f32) -> u16 {
    if !depth.is_finite() {
        return u16::MAX;
    }
    let span = far - near;
    if !(span > 0.0) {
        return 0;
    }
    let normalized = (depth - near) / span;
    if normalized <= 0.0 {
        0
    } else if normalized >= 1.0 {
        u16::MAX
    } else {
        (normalized * f32::from(u16::MAX) + 0.5) as u16
    }
}

/// Sorts every set in `scene` for `camera`.
///
/// # Errors
///
/// Returns [`SplatError::InvalidCamera`] when the camera basis or clip range is
/// degenerate.
pub fn sort_scene(scene: &SplatScene, camera: &Camera) -> Result<SortedScene, SplatError> {
    #[cfg(feature = "tracing")]
    let _span = tracing::info_span!(
        "splat.depth_sort",
        component = "splat-core",
        sets = scene.sets().len() as u64
    )
    .entered();
    let view = camera.require_view(1, 1)?;
    let orders = scene
        .sets()
        .iter()
        .map(|set| sort_set(set, &view, camera.near, camera.far))
        .collect();
    Ok(SortedScene { orders })
}

fn sort_set(set: &PrimitiveSet, view: &crate::camera::View, near: f32, far: f32) -> SortOrder {
    let depths: Vec<f32> = match set {
        PrimitiveSet::Gaussians(items) => items
            .iter()
            .map(|gaussian| view.view_position(gaussian.position)[2])
            .collect(),
        PrimitiveSet::SoftTriangles(items) => items
            .iter()
            .map(|triangle| {
                let mut sum = [0.0_f32; 3];
                for vertex in triangle.vertices {
                    let position = view.view_position(vertex);
                    sum[0] += position[0];
                    sum[1] += position[1];
                    sum[2] += position[2];
                }
                sum[2] / 3.0
            })
            .collect(),
        PrimitiveSet::Mesh(_) => return SortOrder::Submission,
    };
    let keys: Vec<u16> = depths
        .into_iter()
        .map(|depth| quantize_depth(depth, near, far))
        .collect();
    SortOrder::Radix(radix_sort(&keys))
}

/// Stable LSD radix sort over 16-bit keys, returning ordered indices.
#[must_use]
pub fn radix_sort(keys: &[u16]) -> Vec<u32> {
    let mut indices: Vec<u32> = (0..keys.len() as u32).collect();
    if keys.len() < 2 {
        return indices;
    }
    let mut scratch = vec![0_u32; keys.len()];
    for shift in [0_u32, 8] {
        let mut counts = [0_usize; 256];
        for &index in &indices {
            let bucket = usize::from((keys[index as usize] >> shift) & 0xff);
            counts[bucket] += 1;
        }
        let mut offset = 0_usize;
        for count in &mut counts {
            let current = *count;
            *count = offset;
            offset += current;
        }
        for &index in &indices {
            let bucket = usize::from((keys[index as usize] >> shift) & 0xff);
            scratch[counts[bucket]] = index;
            counts[bucket] += 1;
        }
        std::mem::swap(&mut indices, &mut scratch);
    }
    indices
}
