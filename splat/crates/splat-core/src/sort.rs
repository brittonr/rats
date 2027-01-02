//! Deterministic per-primitive depth sorting.
//!
//! Gaussians and soft triangles are sorted front to back with a stable
//! two-pass 16-bit radix sort over quantized view depth. Stable radix order
//! preserves submission order for equal keys, which is exactly what a naive
//! comparison sort on `(key, index)` produces. Opaque meshes are never sorted.

use crate::camera::{Camera, View};
use crate::error::SplatError;
use crate::primitive::{PrimitiveSet, SplatScene};

/// Minimum primitives per worker thread before spawning parallel sort tasks.
const PARALLEL_SORT_MIN_PER_THREAD: usize = 65_536;
/// Maximum worker threads spawned for parallel sort/cull/raster stages.
const MAX_WORKER_THREADS: usize = 16;

/// Chooses a bounded worker thread count for `work_items`.
#[must_use]
pub(crate) fn worker_thread_count(work_items: usize, min_per_thread: usize) -> usize {
    if min_per_thread == 0 || work_items < min_per_thread.saturating_mul(2) {
        return 1;
    }
    let available = std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1)
        .clamp(1, MAX_WORKER_THREADS);
    let needed = work_items / min_per_thread;
    available.min(needed).max(1)
}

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
#[inline]
#[must_use]
pub fn quantize_depth(depth: f32, near: f32, far: f32) -> u16 {
    if !depth.is_finite() {
        return u16::MAX;
    }
    let span = far - near;
    if !span.is_finite() || span <= 0.0 {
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

fn sort_set(set: &PrimitiveSet, view: &View, near: f32, far: f32) -> SortOrder {
    debug_assert!(far > near);
    let order = match set {
        PrimitiveSet::Gaussians(cloud) => sort_positions_fused(cloud.positions(), view, near, far),
        PrimitiveSet::SoftTriangles(items) => {
            let mut keys = Vec::with_capacity(items.len());
            for triangle in items {
                let depth_sum = view.view_depth(triangle.vertices[0])
                    + view.view_depth(triangle.vertices[1])
                    + view.view_depth(triangle.vertices[2]);
                keys.push(quantize_depth(depth_sum / 3.0, near, far));
            }
            radix_sort(&keys)
        }
        PrimitiveSet::Mesh(_) => return SortOrder::Submission,
    };
    debug_assert_eq!(order.len(), set.len());
    SortOrder::Radix(order)
}

/// Fused position depth projection, quantization, and 16-bit stable radix sort.
///
/// Streams only the contiguous 12-byte positions array without allocating an
/// intermediate `Vec<f32>` of depths.
fn sort_positions_fused(positions: &[[f32; 3]], view: &View, near: f32, far: f32) -> Vec<u32> {
    let len = positions.len();
    debug_assert!(far > near);
    if len == 0 {
        return Vec::new();
    }
    if len == 1 {
        return vec![0];
    }
    let threads = worker_thread_count(len, PARALLEL_SORT_MIN_PER_THREAD);
    if threads <= 1 {
        let mut keys = Vec::with_capacity(len);
        let mut counts_lo = [0_usize; 256];
        let mut counts_hi = [0_usize; 256];
        for &pos in positions {
            let key = quantize_depth(view.view_depth(pos), near, far);
            keys.push(key);
            let lo = usize::from(key & 0xff);
            let hi = usize::from(key >> 8);
            counts_lo[lo] = counts_lo[lo].wrapping_add(1);
            counts_hi[hi] = counts_hi[hi].wrapping_add(1);
        }
        let result = radix_sort_with_histograms(&keys, counts_lo, counts_hi);
        debug_assert_eq!(result.len(), len);
        return result;
    }

    let chunk_size = len.div_ceil(threads);
    let mut parts: Vec<LocalBucketPart> = Vec::with_capacity(threads);
    std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(threads);
        let mut base = 0_u32;
        for pos_chunk in positions.chunks(chunk_size) {
            let start_idx = base;
            let chunk_len_u32 = u32::try_from(pos_chunk.len()).ok();
            debug_assert!(chunk_len_u32.is_some());
            if let Some(delta) = chunk_len_u32 {
                base = base.saturating_add(delta);
            }
            handles.push(
                scope.spawn(move || bucket_positions_chunk(pos_chunk, start_idx, view, near, far)),
            );
        }
        for handle in handles {
            if let Ok(part) = handle.join() {
                parts.push(part);
            }
        }
    });
    let result = merge_bucket_parts_parallel(len, &parts, threads);
    debug_assert_eq!(result.len(), len);
    result
}

/// Stable LSD radix sort over 16-bit keys, returning ordered indices.
#[must_use]
pub fn radix_sort(keys: &[u16]) -> Vec<u32> {
    let len = keys.len();
    debug_assert!(u32::try_from(len).is_ok());
    if len == 0 {
        return Vec::new();
    }
    if len == 1 {
        return vec![0];
    }
    let threads = worker_thread_count(len, PARALLEL_SORT_MIN_PER_THREAD);
    if threads <= 1 {
        let mut counts_lo = [0_usize; 256];
        let mut counts_hi = [0_usize; 256];
        for &key in keys {
            let lo = usize::from(key & 0xff);
            let hi = usize::from(key >> 8);
            counts_lo[lo] = counts_lo[lo].wrapping_add(1);
            counts_hi[hi] = counts_hi[hi].wrapping_add(1);
        }
        let result = radix_sort_with_histograms(keys, counts_lo, counts_hi);
        debug_assert_eq!(result.len(), len);
        return result;
    }

    let chunk_size = len.div_ceil(threads);
    let mut parts: Vec<LocalBucketPart> = Vec::with_capacity(threads);
    std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(threads);
        let mut base = 0_u32;
        for key_chunk in keys.chunks(chunk_size) {
            let start_idx = base;
            let chunk_len_u32 = u32::try_from(key_chunk.len()).ok();
            debug_assert!(chunk_len_u32.is_some());
            if let Some(delta) = chunk_len_u32 {
                base = base.saturating_add(delta);
            }
            handles.push(scope.spawn(move || bucket_keys_chunk(key_chunk, start_idx)));
        }
        for handle in handles {
            if let Ok(part) = handle.join() {
                parts.push(part);
            }
        }
    });
    let result = merge_bucket_parts_parallel(len, &parts, threads);
    debug_assert_eq!(result.len(), len);
    result
}

/// Single-threaded 2-pass LSD radix sort using precomputed low/high histograms.
///
/// Pass 0 scatters `0..len` directly without allocating an initial index array.
/// Pass 1 is skipped if all keys share one high byte.
fn radix_sort_with_histograms(
    keys: &[u16],
    mut counts_lo: [usize; 256],
    mut counts_hi: [usize; 256],
) -> Vec<u32> {
    let len = keys.len();
    debug_assert!(len >= 2);
    let hi_uniform = counts_hi.contains(&len);
    let lo_uniform = counts_lo.contains(&len);

    if lo_uniform && hi_uniform {
        let mut out = Vec::with_capacity(len);
        let mut idx = 0_u32;
        for _ in 0..len {
            out.push(idx);
            idx = idx.saturating_add(1);
        }
        return out;
    }

    prefix_sum_256(&mut counts_lo);
    if hi_uniform {
        let mut pass0 = vec![0_u32; len];
        let mut idx = 0_u32;
        for &key in keys {
            let bucket = usize::from(key & 0xff);
            let dst = counts_lo[bucket];
            counts_lo[bucket] = dst.wrapping_add(1);
            pass0[dst] = idx;
            idx = idx.saturating_add(1);
        }
        debug_assert_eq!(pass0.len(), len);
        return pass0;
    }

    let mut pass0 = vec![(0_u8, 0_u32); len];
    if lo_uniform {
        let mut idx = 0_u32;
        for (&key, slot) in keys.iter().zip(pass0.iter_mut()) {
            let [_, hi_byte] = key.to_le_bytes();
            *slot = (hi_byte, idx);
            idx = idx.saturating_add(1);
        }
    } else {
        let mut idx = 0_u32;
        for &key in keys {
            let [lo_byte, hi_byte] = key.to_le_bytes();
            let bucket = usize::from(lo_byte);
            let dst = counts_lo[bucket];
            counts_lo[bucket] = dst.wrapping_add(1);
            pass0[dst] = (hi_byte, idx);
            idx = idx.saturating_add(1);
        }
    }

    prefix_sum_256(&mut counts_hi);
    let mut pass1 = vec![0_u32; len];
    for &(hi_byte, index) in &pass0 {
        let bucket = usize::from(hi_byte);
        let dst = counts_hi[bucket];
        counts_hi[bucket] = dst.wrapping_add(1);
        pass1[dst] = index;
    }
    debug_assert_eq!(pass1.len(), len);
    pass1
}

/// Sorts `(key, index)` pairs from pre-split slices into front-to-back indices.
///
/// When `indices_strictly_ascending` is true, each slice and the concatenation
/// across slices is already ordered by ascending `index`, so stable 16-bit
/// radix sort on `key` produces the exact `(key, index)` order in O(N).
/// Otherwise, each 8-bit high bucket is sorted on `(key, index)` in parallel.
#[must_use]
pub(crate) fn radix_sort_keyed_chunks(
    chunks: &[Vec<(u16, u32)>],
    indices_strictly_ascending: bool,
) -> Vec<u32> {
    let total: usize = chunks.iter().map(Vec::len).sum();
    debug_assert!(u32::try_from(total).is_ok());
    if total == 0 {
        return Vec::new();
    }
    if total == 1 {
        for chunk in chunks {
            if let Some(&(_, index)) = chunk.first() {
                return vec![index];
            }
        }
        return Vec::new();
    }
    let threads = worker_thread_count(total, PARALLEL_SORT_MIN_PER_THREAD);
    if !indices_strictly_ascending {
        return sort_unordered_keyed_chunks(chunks, total, threads);
    }
    if threads <= 1 {
        return radix_sort_ordered_pairs_serial(chunks, total);
    }

    let mut parts: Vec<LocalBucketPart> = Vec::with_capacity(chunks.len());
    std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(chunks.len());
        for chunk in chunks {
            if chunk.is_empty() {
                continue;
            }
            handles.push(scope.spawn(move || bucket_pairs_chunk(chunk)));
        }
        for handle in handles {
            if let Ok(part) = handle.join() {
                parts.push(part);
            }
        }
    });
    let result = merge_bucket_parts_parallel(total, &parts, threads);
    debug_assert_eq!(result.len(), total);
    result
}

fn radix_sort_ordered_pairs_serial(chunks: &[Vec<(u16, u32)>], total: usize) -> Vec<u32> {
    debug_assert!(total >= 2);
    let mut counts_lo = [0_usize; 256];
    let mut counts_hi = [0_usize; 256];
    for chunk in chunks {
        for &(key, _) in chunk {
            let lo = usize::from(key & 0xff);
            let hi = usize::from(key >> 8);
            counts_lo[lo] = counts_lo[lo].wrapping_add(1);
            counts_hi[hi] = counts_hi[hi].wrapping_add(1);
        }
    }
    let hi_uniform = counts_hi.contains(&total);
    prefix_sum_256(&mut counts_lo);
    if hi_uniform {
        let mut out = vec![0_u32; total];
        for chunk in chunks {
            for &(key, index) in chunk {
                let bucket = usize::from(key & 0xff);
                let dst = counts_lo[bucket];
                counts_lo[bucket] = dst.wrapping_add(1);
                out[dst] = index;
            }
        }
        debug_assert_eq!(out.len(), total);
        return out;
    }

    let mut pass0 = vec![(0_u8, 0_u32); total];
    for chunk in chunks {
        for &(key, index) in chunk {
            let [lo_byte, hi_byte] = key.to_le_bytes();
            let bucket = usize::from(lo_byte);
            let dst = counts_lo[bucket];
            counts_lo[bucket] = dst.wrapping_add(1);
            pass0[dst] = (hi_byte, index);
        }
    }
    prefix_sum_256(&mut counts_hi);
    let mut out = vec![0_u32; total];
    for &(hi, index) in &pass0 {
        let bucket = usize::from(hi);
        let dst = counts_hi[bucket];
        counts_hi[bucket] = dst.wrapping_add(1);
        out[dst] = index;
    }
    debug_assert_eq!(out.len(), total);
    out
}

fn sort_unordered_keyed_chunks(
    chunks: &[Vec<(u16, u32)>],
    total: usize,
    threads: usize,
) -> Vec<u32> {
    debug_assert!(total >= 2);
    if total < PARALLEL_SORT_MIN_PER_THREAD || threads <= 1 {
        let mut flat = Vec::with_capacity(total);
        for chunk in chunks {
            flat.extend_from_slice(chunk);
        }
        flat.sort_unstable();
        let out: Vec<u32> = flat.into_iter().map(|(_, index)| index).collect();
        debug_assert_eq!(out.len(), total);
        return out;
    }

    let mut counts_hi = [0_usize; 256];
    for chunk in chunks {
        for &(key, _) in chunk {
            let hi = usize::from(key >> 8);
            counts_hi[hi] = counts_hi[hi].wrapping_add(1);
        }
    }
    let mut buckets: Vec<Vec<(u16, u32)>> =
        counts_hi.iter().map(|&c| Vec::with_capacity(c)).collect();
    for chunk in chunks {
        for &pair in chunk {
            buckets[usize::from(pair.0 >> 8)].push(pair);
        }
    }
    let mut output = vec![0_u32; total];
    let ranges = partition_bucket_ranges(&counts_hi, total, threads);
    std::thread::scope(|scope| {
        let mut rest = output.as_mut_slice();
        let mut bucket_iter = buckets.into_iter();
        for &(start_b, end_b, elem_count) in &ranges {
            let (slice, next_rest) = rest.split_at_mut(elem_count);
            rest = next_rest;
            let count_b = end_b.saturating_sub(start_b);
            let local_buckets: Vec<Vec<(u16, u32)>> = bucket_iter.by_ref().take(count_b).collect();
            scope.spawn(move || {
                let mut cursor = 0_usize;
                for mut bucket in local_buckets {
                    bucket.sort_unstable();
                    for (_, index) in bucket {
                        slice[cursor] = index;
                        cursor = cursor.wrapping_add(1);
                    }
                }
            });
        }
    });
    debug_assert_eq!(output.len(), total);
    output
}

/// Thread-local elements pre-partitioned into 256 high-byte buckets.
struct LocalBucketPart {
    /// Start offset of each high-byte bucket `[0..=256]` into `lo` and `idx`.
    bounds: [usize; 257],
    /// Low byte of each element's 16-bit key.
    lo: Vec<u8>,
    /// Original primitive index.
    idx: Vec<u32>,
}

fn bucket_positions_chunk(
    positions: &[[f32; 3]],
    base: u32,
    view: &View,
    near: f32,
    far: f32,
) -> LocalBucketPart {
    let len = positions.len();
    debug_assert!(far > near);
    let mut keys = Vec::with_capacity(len);
    let mut counts = [0_usize; 256];
    for &pos in positions {
        let key = quantize_depth(view.view_depth(pos), near, far);
        keys.push(key);
        let hi = usize::from(key >> 8);
        counts[hi] = counts[hi].wrapping_add(1);
    }
    let bounds = bounds_from_counts(&counts);
    let mut offsets = [0_usize; 256];
    offsets.copy_from_slice(&bounds[..256]);
    let mut lo = vec![0_u8; len];
    let mut idx = vec![0_u32; len];
    let mut cur_idx = base;
    for &key in &keys {
        let [lo_byte, hi_byte] = key.to_le_bytes();
        let hi = usize::from(hi_byte);
        let dst = offsets[hi];
        offsets[hi] = dst.wrapping_add(1);
        lo[dst] = lo_byte;
        idx[dst] = cur_idx;
        cur_idx = cur_idx.saturating_add(1);
    }
    debug_assert_eq!(bounds[256], len);
    LocalBucketPart { bounds, lo, idx }
}

fn bucket_keys_chunk(keys: &[u16], base: u32) -> LocalBucketPart {
    let len = keys.len();
    debug_assert!(u32::try_from(len).is_ok());
    let mut counts = [0_usize; 256];
    for &key in keys {
        let hi = usize::from(key >> 8);
        counts[hi] = counts[hi].wrapping_add(1);
    }
    let bounds = bounds_from_counts(&counts);
    let mut offsets = [0_usize; 256];
    offsets.copy_from_slice(&bounds[..256]);
    let mut lo = vec![0_u8; len];
    let mut idx = vec![0_u32; len];
    let mut cur_idx = base;
    for &key in keys {
        let [lo_byte, hi_byte] = key.to_le_bytes();
        let hi = usize::from(hi_byte);
        let dst = offsets[hi];
        offsets[hi] = dst.wrapping_add(1);
        lo[dst] = lo_byte;
        idx[dst] = cur_idx;
        cur_idx = cur_idx.saturating_add(1);
    }
    debug_assert_eq!(bounds[256], len);
    LocalBucketPart { bounds, lo, idx }
}

fn bucket_pairs_chunk(pairs: &[(u16, u32)]) -> LocalBucketPart {
    let len = pairs.len();
    debug_assert!(len > 0);
    let mut counts = [0_usize; 256];
    for &(key, _) in pairs {
        let hi = usize::from(key >> 8);
        counts[hi] = counts[hi].wrapping_add(1);
    }
    let bounds = bounds_from_counts(&counts);
    let mut offsets = [0_usize; 256];
    offsets.copy_from_slice(&bounds[..256]);
    let mut lo = vec![0_u8; len];
    let mut idx = vec![0_u32; len];
    for &(key, index) in pairs {
        let [lo_byte, hi_byte] = key.to_le_bytes();
        let hi = usize::from(hi_byte);
        let dst = offsets[hi];
        offsets[hi] = dst.wrapping_add(1);
        lo[dst] = lo_byte;
        idx[dst] = index;
    }
    debug_assert_eq!(bounds[256], len);
    LocalBucketPart { bounds, lo, idx }
}

fn merge_bucket_parts_parallel(
    total: usize,
    parts: &[LocalBucketPart],
    threads: usize,
) -> Vec<u32> {
    debug_assert!(threads >= 1);
    let mut bucket_totals = [0_usize; 256];
    for part in parts {
        for (b, slot) in bucket_totals.iter_mut().enumerate() {
            let count = part.bounds[b.wrapping_add(1)].saturating_sub(part.bounds[b]);
            *slot = slot.wrapping_add(count);
        }
    }
    let mut output = vec![0_u32; total];
    let ranges = partition_bucket_ranges(&bucket_totals, total, threads);
    std::thread::scope(|scope| {
        let mut rest = output.as_mut_slice();
        for &(start_b, end_b, elem_count) in &ranges {
            let (slice, next_rest) = rest.split_at_mut(elem_count);
            rest = next_rest;
            let bucket_totals_ref = &bucket_totals;
            scope.spawn(move || {
                let mut cursor = 0_usize;
                for (b, &count) in bucket_totals_ref
                    .iter()
                    .enumerate()
                    .take(end_b)
                    .skip(start_b)
                {
                    if count == 0 {
                        continue;
                    }
                    let dst = &mut slice[cursor..cursor.wrapping_add(count)];
                    cursor = cursor.wrapping_add(count);
                    merge_single_high_bucket(parts, b, count, dst);
                }
            });
        }
    });
    debug_assert_eq!(output.len(), total);
    output
}

fn merge_single_high_bucket(
    parts: &[LocalBucketPart],
    bucket: usize,
    count: usize,
    dst: &mut [u32],
) {
    debug_assert_eq!(dst.len(), count);
    debug_assert!(bucket < 256);
    let next_bucket = bucket.wrapping_add(1);
    let mut lo_counts = [0_usize; 256];
    for part in parts {
        let start = part.bounds[bucket];
        let end = part.bounds[next_bucket];
        for &lo_byte in &part.lo[start..end] {
            let slot = usize::from(lo_byte);
            lo_counts[slot] = lo_counts[slot].wrapping_add(1);
        }
    }
    if lo_counts.contains(&count) {
        let mut cursor = 0_usize;
        for part in parts {
            let start = part.bounds[bucket];
            let end = part.bounds[next_bucket];
            let slice = &part.idx[start..end];
            let next_cursor = cursor.wrapping_add(slice.len());
            dst[cursor..next_cursor].copy_from_slice(slice);
            cursor = next_cursor;
        }
        return;
    }
    prefix_sum_256(&mut lo_counts);
    for part in parts {
        let start = part.bounds[bucket];
        let end = part.bounds[next_bucket];
        let lo_slice = &part.lo[start..end];
        let idx_slice = &part.idx[start..end];
        for (&lo_byte, &index) in lo_slice.iter().zip(idx_slice.iter()) {
            let slot = usize::from(lo_byte);
            let out_pos = lo_counts[slot];
            lo_counts[slot] = out_pos.wrapping_add(1);
            dst[out_pos] = index;
        }
    }
}

fn bounds_from_counts(counts: &[usize; 256]) -> [usize; 257] {
    let mut bounds = [0_usize; 257];
    let mut offset = 0_usize;
    for (index, &count) in counts.iter().enumerate() {
        bounds[index] = offset;
        offset = offset.wrapping_add(count);
    }
    bounds[256] = offset;
    bounds
}

fn prefix_sum_256(counts: &mut [usize; 256]) {
    let mut offset = 0_usize;
    for slot in counts.iter_mut() {
        let current = *slot;
        *slot = offset;
        offset = offset.wrapping_add(current);
    }
}

/// Partitions the 256 high-byte buckets into contiguous ranges with roughly
/// equal element counts so each worker thread owns a disjoint output slice.
fn partition_bucket_ranges(
    bucket_totals: &[usize; 256],
    total: usize,
    threads: usize,
) -> Vec<(usize, usize, usize)> {
    debug_assert!(threads >= 1);
    let mut ranges = Vec::with_capacity(threads);
    let target = total.div_ceil(threads).max(1);
    let mut start_b = 0_usize;
    let mut accum = 0_usize;
    for (b, &bucket_count) in bucket_totals.iter().enumerate() {
        accum = accum.wrapping_add(bucket_count);
        let remaining_ranges = threads.saturating_sub(ranges.len());
        if remaining_ranges > 1 && accum >= target {
            let end_b = b.wrapping_add(1);
            ranges.push((start_b, end_b, accum));
            start_b = end_b;
            accum = 0;
        }
    }
    if start_b < 256 {
        ranges.push((start_b, 256, accum));
    }
    debug_assert_eq!(ranges.iter().map(|&(_, _, c)| c).sum::<usize>(), total);
    ranges
}
