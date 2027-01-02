//! Niantic SPZ loader (version 2) and deterministic gzip export helper.
//!
//! Supported layout: 16-byte header, then structure-of-arrays positions
//! (24-bit signed fixed point), alphas (`u8`), colours (`u8` SH DC), scales
//! (`u8` log scale), rotations (`u8` x/y/z with reconstructed w). Degree-0
//! only; higher spherical-harmonic degrees are rejected rather than silently
//! dropped. Version 3's packed smallest-three rotations and version 4's
//! plaintext header are out of scope and return a typed error.

use std::io::{Read, Write};

use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;

use super::LoadLimits;
use crate::error::SplatError;
use crate::math::{SH_C0, normalize_quaternion};
use crate::primitive::{Gaussian, GaussianCloud, PrimitiveSet, SplatScene};

const FORMAT: &str = "spz";
const MAGIC: u32 = 0x5053_474e;
const HEADER_BYTES: usize = 16;
const VERSION: u32 = 2;
const COLOR_SCALE: f32 = 0.15;

pub(crate) fn load(bytes: &[u8], limits: &LoadLimits) -> Result<SplatScene, SplatError> {
    let data = decompress(bytes, limits)?;
    if data.len() < HEADER_BYTES {
        return Err(SplatError::Truncated {
            format: FORMAT,
            needed: HEADER_BYTES as u64,
            available: data.len() as u64,
        });
    }
    let magic = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    if magic != MAGIC {
        return Err(SplatError::Malformed {
            format: FORMAT,
            detail: "bad NGSP magic".to_string(),
        });
    }
    let version = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    if version != VERSION {
        return Err(SplatError::Unsupported {
            format: FORMAT,
            detail: format!("container version {version}; only version 2 is implemented"),
        });
    }
    let point_count = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
    if u64::from(point_count) > limits.max_primitives {
        return Err(SplatError::PrimitiveBudgetExceeded {
            count: u64::from(point_count),
            limit: limits.max_primitives,
        });
    }
    let sh_degree = data[12];
    if sh_degree != 0 {
        return Err(SplatError::Unsupported {
            format: FORMAT,
            detail: format!("spherical-harmonics degree {sh_degree}; degree 0 is implemented"),
        });
    }
    let fractional_bits = data[13];
    if fractional_bits > 24 {
        return Err(SplatError::Malformed {
            format: FORMAT,
            detail: "fractional bits exceed 24".to_string(),
        });
    }
    let count = usize::try_from(point_count).map_err(|_| SplatError::Malformed {
        format: FORMAT,
        detail: "point count does not fit usize".to_string(),
    })?;
    let positions_bytes = count.checked_mul(9).ok_or_else(|| SplatError::Malformed {
        format: FORMAT,
        detail: "position array length overflow".to_string(),
    })?;
    let triple_bytes = count.checked_mul(3).ok_or_else(|| SplatError::Malformed {
        format: FORMAT,
        detail: "triple array length overflow".to_string(),
    })?;
    let expected = HEADER_BYTES
        .checked_add(positions_bytes)
        .and_then(|value| value.checked_add(count))
        .and_then(|value| value.checked_add(triple_bytes))
        .and_then(|value| value.checked_add(triple_bytes))
        .and_then(|value| value.checked_add(triple_bytes))
        .ok_or_else(|| SplatError::Malformed {
            format: FORMAT,
            detail: "payload length overflow".to_string(),
        })?;
    if data.len() < expected {
        return Err(SplatError::Truncated {
            format: FORMAT,
            needed: expected as u64,
            available: data.len() as u64,
        });
    }
    debug_assert!(data.len() >= expected);
    let position_offset = HEADER_BYTES;
    let alpha_offset = position_offset.saturating_add(positions_bytes);
    let color_offset = alpha_offset.saturating_add(count);
    let scale_offset = color_offset.saturating_add(triple_bytes);
    let rotation_offset = scale_offset.saturating_add(triple_bytes);
    let position_scale = 1.0 / (1_u32 << fractional_bits) as f32;
    let mut gaussians = GaussianCloud::with_capacity(count);
    for index_u32 in 0..point_count {
        let index = usize::try_from(index_u32).map_err(|_| SplatError::Malformed {
            format: FORMAT,
            detail: "point index does not fit usize".to_string(),
        })?;
        let base = position_offset.saturating_add(index.saturating_mul(9));
        let base3 = base.saturating_add(3);
        let base6 = base.saturating_add(6);
        let base9 = base.saturating_add(9);
        let position = [
            read_fixed24(&data[base..base3]) * position_scale,
            read_fixed24(&data[base3..base6]) * position_scale,
            read_fixed24(&data[base6..base9]) * position_scale,
        ];
        if !position.iter().all(|value| value.is_finite()) {
            return Err(SplatError::NonFinite { index: index_u32 });
        }
        let opacity = f32::from(data[alpha_offset.saturating_add(index)]) / 255.0;
        let idx3 = index.saturating_mul(3);
        let c_base = color_offset.saturating_add(idx3);
        let color = [
            decode_color(data[c_base]),
            decode_color(data[c_base.saturating_add(1)]),
            decode_color(data[c_base.saturating_add(2)]),
        ];
        let s_base = scale_offset.saturating_add(idx3);
        let scale = [
            decode_scale(data[s_base]),
            decode_scale(data[s_base.saturating_add(1)]),
            decode_scale(data[s_base.saturating_add(2)]),
        ];
        if !scale.iter().all(|value| value.is_finite() && *value > 0.0) {
            return Err(SplatError::NonFinite { index: index_u32 });
        }
        let r_base = rotation_offset.saturating_add(idx3);
        let x = decode_rotation(data[r_base]);
        let y = decode_rotation(data[r_base.saturating_add(1)]);
        let z = decode_rotation(data[r_base.saturating_add(2)]);
        let w = (1.0 - x * x - y * y - z * z).max(0.0).sqrt();
        gaussians.push(Gaussian {
            position,
            scale,
            rotation: normalize_quaternion([x, y, z, w]),
            opacity,
            color,
            higher_sh: None,
        });
    }
    debug_assert_eq!(gaussians.len(), count);
    Ok(SplatScene::new().with_set(PrimitiveSet::Gaussians(gaussians)))
}

fn read_fixed24(bytes: &[u8]) -> f32 {
    let mut value = i32::from(bytes[0]) | (i32::from(bytes[1]) << 8) | (i32::from(bytes[2]) << 16);
    if value & 0x80_0000 != 0 {
        value |= -0x100_0000;
    }
    value as f32
}

fn decode_color(value: u8) -> f32 {
    let dc = (f32::from(value) / 255.0 - 0.5) / COLOR_SCALE;
    (0.5 + SH_C0 * dc).clamp(0.0, 1.0)
}

fn decode_scale(value: u8) -> f32 {
    (f32::from(value) / 16.0 - 10.0).exp()
}

fn decode_rotation(value: u8) -> f32 {
    f32::from(value) / 127.5 - 1.0
}

fn decompress(bytes: &[u8], limits: &LoadLimits) -> Result<Vec<u8>, SplatError> {
    if !bytes.starts_with(&[0x1f, 0x8b]) {
        return Ok(bytes.to_vec());
    }
    let read_limit = limits.max_decompressed_bytes.saturating_add(1);
    debug_assert!(read_limit >= limits.max_decompressed_bytes);
    let decoder = GzDecoder::new(bytes);
    let mut output = Vec::new();
    decoder
        .take(read_limit)
        .read_to_end(&mut output)
        .map_err(|error| SplatError::Decompression {
            detail: error.to_string(),
        })?;
    if output.len() as u64 > limits.max_decompressed_bytes {
        return Err(SplatError::InputTooLarge {
            limit: limits.max_decompressed_bytes,
            actual: output.len() as u64,
        });
    }
    debug_assert!(output.len() as u64 <= limits.max_decompressed_bytes);
    Ok(output)
}

/// Encodes raw SPZ bytes with a zero-mtime gzip wrapper.
pub(crate) fn compress(raw: &[u8]) -> Result<Vec<u8>, SplatError> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::new(6));
    encoder
        .write_all(raw)
        .map_err(|error| SplatError::Decompression {
            detail: error.to_string(),
        })?;
    encoder.finish().map_err(|error| SplatError::Decompression {
        detail: error.to_string(),
    })
}

pub(crate) fn encode_scale(scale: f32) -> u8 {
    ((scale.max(1e-6).ln() + 10.0) * 16.0)
        .round()
        .clamp(0.0, 255.0) as u8
}

pub(crate) fn encode_color(color: f32) -> u8 {
    let dc = (color.clamp(0.0, 1.0) - 0.5) / SH_C0;
    ((dc * COLOR_SCALE + 0.5) * 255.0).round().clamp(0.0, 255.0) as u8
}

pub(crate) fn encode_rotation(component: f32) -> u8 {
    ((component.clamp(-1.0, 1.0) + 1.0) * 127.5)
        .round()
        .clamp(0.0, 255.0) as u8
}
