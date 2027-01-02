//! Worker sort protocol for web Gaussian splats.
//!
//! The worker owns the Gaussian positions it was started with. A camera change
//! ships only the view basis; the worker builds the quantized 16-bit depth keys,
//! runs a stable counting sort and returns the front-to-back permutation. That
//! keeps every one-million-element pass off the main thread.
//!
//! The Rust [`stable_radix_order`] stays the independent oracle: the renderer
//! asks for two oracle responses per mount, compares the worker's keys and
//! order against the host-computed pair, and then accepts the worker's
//! self-checked monotonic order for later camera changes.

/// Message kind that transfers the Gaussian positions once.
pub const SORT_SCENE_KIND: &str = "splat-scene";
/// Message kind the worker expects for one camera.
pub const SORT_REQUEST_KIND: &str = "splat-sort";
/// Message kind the worker returns.
pub const SORT_RESPONSE_KIND: &str = "splat-sorted";

/// JavaScript worker source. The main thread builds a Blob URL from this.
///
/// The worker receives one `Float32Array` of packed positions at start, then
/// one small camera object per sort. It returns an `Uint32Array` permutation,
/// transferred back, plus its own quantized keys when the request asks for an
/// independent oracle comparison.
pub const SORT_WORKER_SOURCE: &str = r#"
"use strict";
let positions = null;
let count = 0;

// Mirrors splat_core::quantize_depth in f32.
function quantize(depth, near, far) {
  if (!Number.isFinite(depth)) {
    return 65535;
  }
  const span = Math.fround(far - near);
  if (!(span > 0)) {
    return 0;
  }
  const normalized = Math.fround(Math.fround(depth - near) / span);
  if (normalized <= 0) {
    return 0;
  }
  if (normalized >= 1) {
    return 65535;
  }
  return Math.trunc(Math.fround(Math.fround(normalized * 65535) + 0.5));
}

self.onmessage = function (event) {
  const data = event.data;
  if (!data) {
    return;
  }
  if (data.kind === "splat-scene") {
    positions = data.positions;
    count = Math.floor(positions.length / 3);
    return;
  }
  if (data.kind !== "splat-sort" || positions === null) {
    return;
  }
  const started = performance.now();
  const camera = data.camera;
  const px = camera.position[0];
  const py = camera.position[1];
  const pz = camera.position[2];
  const fx = camera.forward[0];
  const fy = camera.forward[1];
  const fz = camera.forward[2];
  const near = camera.near;
  const far = camera.far;
  const keys = new Uint16Array(count);
  for (let index = 0; index < count; index += 1) {
    const base = index * 3;
    const dx = Math.fround(positions[base] - px);
    const dy = Math.fround(positions[base + 1] - py);
    const dz = Math.fround(positions[base + 2] - pz);
    const depth = Math.fround(
      Math.fround(Math.fround(dx * fx) + Math.fround(dy * fy)) + Math.fround(dz * fz)
    );
    keys[index] = quantize(depth, near, far);
  }
  const counts = new Uint32Array(65536);
  for (let index = 0; index < count; index += 1) {
    counts[keys[index]] += 1;
  }
  let total = 0;
  for (let bucket = 0; bucket < 65536; bucket += 1) {
    const current = counts[bucket];
    counts[bucket] = total;
    total += current;
  }
  const order = new Uint32Array(count);
  for (let index = 0; index < count; index += 1) {
    const bucket = keys[index];
    order[counts[bucket]] = index;
    counts[bucket] += 1;
  }
  // Stable counting sort by construction emits each index once; this pass
  // proves the emitted keys are non-decreasing before the order leaves the
  // worker.
  let valid = true;
  let last = 0;
  for (let position = 0; position < count; position += 1) {
    const key = keys[order[position]];
    if (key < last) {
      valid = false;
      break;
    }
    last = key;
  }
  const response = {
    kind: "splat-sorted",
    order: order,
    valid: valid,
    worker_ms: performance.now() - started
  };
  const transfer = [order.buffer];
  if (data.oracle) {
    response.keys = keys;
    transfer.push(keys.buffer);
  }
  self.postMessage(response, transfer);
};
"#;

/// Stable front-to-back permutation for quantized depth keys.
///
/// Equal keys keep submission order, matching the CPU radix sort and the
/// JavaScript worker above.
#[must_use]
pub fn stable_radix_order(keys: &[u16]) -> Vec<u32> {
    let mut counts = vec![0_u32; 65_536];
    for key in keys {
        counts[*key as usize] += 1;
    }
    let mut total = 0_u32;
    for count in &mut counts {
        let current = *count;
        *count = total;
        total = total.saturating_add(current);
    }
    let mut order = vec![0_u32; keys.len()];
    for (index, key) in keys.iter().enumerate() {
        let bucket = *key as usize;
        if let (Some(slot), Ok(value)) = (order.get_mut(counts[bucket] as usize), u32::try_from(index)) {
            *slot = value;
            counts[bucket] += 1;
        }
    }
    order
}

/// Packs scene Gaussian positions into the worker's interleaved array.
#[must_use]
pub fn worker_positions(scene: &splat_core::SplatScene) -> Vec<f32> {
    let Some(splat_core::PrimitiveSet::Gaussians(items)) = scene.sets().first() else {
        return Vec::new();
    };
    let mut positions = Vec::with_capacity(items.len() * 3);
    for position in items.positions() {
        positions.extend_from_slice(position);
    }
    positions
}
