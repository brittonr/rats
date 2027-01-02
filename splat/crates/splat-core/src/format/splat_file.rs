//! Fixed-record `.splat` loader.
//!
//! Each 32-byte little-endian record is:
//! - `position` as three `f32` values,
//! - `log_scale` as three `f32` values (exponentiated on load),
//! - straight-alpha colour as four `u8` values,
//! - rotation as four `u8` values in `(x, y, z, w)` order, decoded with
//!   `component = byte / 127.5 - 1` and normalized.

use super::LoadLimits;
use crate::error::SplatError;
use crate::math::normalize_quaternion;
use crate::primitive::{Gaussian, GaussianCloud, PrimitiveSet, SplatScene};

const FORMAT: &str = "splat";
pub(crate) const RECORD_BYTES: usize = 32;

pub(crate) fn load(bytes: &[u8], limits: &LoadLimits) -> Result<SplatScene, SplatError> {
    if !bytes.len().is_multiple_of(RECORD_BYTES) {
        return Err(SplatError::Malformed {
            format: FORMAT,
            detail: format!(
                "payload length {} is not a multiple of {RECORD_BYTES}",
                bytes.len()
            ),
        });
    }
    let count = bytes.len() / RECORD_BYTES;
    debug_assert_eq!(bytes.len() % RECORD_BYTES, 0);
    if count as u64 > limits.max_primitives {
        return Err(SplatError::PrimitiveBudgetExceeded {
            count: count as u64,
            limit: limits.max_primitives,
        });
    }
    let mut gaussians = GaussianCloud::with_capacity(count);
    for (index, record) in bytes.chunks_exact(RECORD_BYTES).enumerate() {
        let index_u32 = u32::try_from(index).map_err(|_| SplatError::PrimitiveBudgetExceeded {
            count: count as u64,
            limit: u64::from(u32::MAX),
        })?;
        let position = [
            read_f32(record, 0),
            read_f32(record, 4),
            read_f32(record, 8),
        ];
        let log_scale = [
            read_f32(record, 12),
            read_f32(record, 16),
            read_f32(record, 20),
        ];
        let scale = [log_scale[0].exp(), log_scale[1].exp(), log_scale[2].exp()];
        if !position.iter().all(|value| value.is_finite())
            || !scale.iter().all(|value| value.is_finite() && *value > 0.0)
        {
            return Err(SplatError::NonFinite { index: index_u32 });
        }
        let color = [
            f32::from(record[24]) / 255.0,
            f32::from(record[25]) / 255.0,
            f32::from(record[26]) / 255.0,
        ];
        let opacity = f32::from(record[27]) / 255.0;
        let rotation = normalize_quaternion([
            decode_byte(record[28]),
            decode_byte(record[29]),
            decode_byte(record[30]),
            decode_byte(record[31]),
        ]);
        gaussians.push(Gaussian {
            position,
            scale,
            rotation,
            opacity,
            color,
            higher_sh: None,
        });
    }
    debug_assert_eq!(gaussians.len(), count);
    Ok(SplatScene::new().with_set(PrimitiveSet::Gaussians(gaussians)))
}

fn read_f32(record: &[u8], offset: usize) -> f32 {
    f32::from_le_bytes([
        record[offset],
        record[offset.saturating_add(1)],
        record[offset.saturating_add(2)],
        record[offset.saturating_add(3)],
    ])
}

fn decode_byte(value: u8) -> f32 {
    f32::from(value) / 127.5 - 1.0
}

pub(crate) fn encode_byte(value: f32) -> u8 {
    ((value.clamp(-1.0, 1.0) + 1.0) * 127.5)
        .round()
        .clamp(0.0, 255.0) as u8
}
