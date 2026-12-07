//! Worker sort protocol for web Gaussian splats.
//!
//! The worker receives quantized 16-bit depth keys and returns a stable
//! front-to-back index permutation. A stable counting sort over 65,536 keys
//! reproduces `splat-core`'s two-pass radix order without shipping the scene
//! to JavaScript.

/// Message kind the worker expects.
pub const SORT_REQUEST_KIND: &str = "splat-sort";
/// Message kind the worker returns.
pub const SORT_RESPONSE_KIND: &str = "splat-sorted";

/// JavaScript worker source. The main thread builds a Blob URL from this.
///
/// The worker allocates no scene data: it receives one `Uint32Array` of
/// quantized keys and returns one `Uint32Array` of indices, transferred back.
pub const SORT_WORKER_SOURCE: &str = r#"
self.onmessage = function (event) {
  const data = event.data;
  if (!data || data.kind !== "splat-sort") {
    return;
  }
  const keys = data.keys;
  const count = keys.length;
  const counts = new Uint32Array(65536);
  for (let index = 0; index < count; index += 1) {
    counts[keys[index] & 0xffff] += 1;
  }
  let total = 0;
  for (let bucket = 0; bucket < 65536; bucket += 1) {
    const current = counts[bucket];
    counts[bucket] = total;
    total += current;
  }
  const order = new Uint32Array(count);
  for (let index = 0; index < count; index += 1) {
    const bucket = keys[index] & 0xffff;
    order[counts[bucket]] = index;
    counts[bucket] += 1;
  }
  self.postMessage({ kind: "splat-sorted", order: order }, [order.buffer]);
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
