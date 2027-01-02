//! Round-trip and typed-refusal tests for the bounded SOG loader.
//!
//! The writer below is a deterministic, spec-following encoder for the subset
//! the loader implements: it quantizes real `splat_core::fixture` scenes into
//! the version 2 and version 3 property planes, packs them into a ZIP, and the
//! assertions check the decoded scene against the *source* values within the
//! analytic quantization tolerances the writer reports. Nothing here compares
//! the loader against itself.

#![cfg(feature = "sog")]

use std::io::Write;

use flate2::Compression;
use flate2::Crc;
use flate2::write::DeflateEncoder;
use image_webp::{ColorType, WebPEncoder};
use serde_json::{Value, json};

use splat_core::format::sog;
use splat_core::{
    Gaussian, LoadLimits, PrimitiveSet, SH_REST_COEFFICIENTS, ShCoefficients, SplatError,
    SplatFormat, SplatScene, basis_count, detect_format, fixture, load_scene,
};

const META: &str = "meta.json";
/// `Y_0^0 = 1 / (2 * sqrt(pi))`, the degree-0 spherical-harmonic constant.
const SH_C0: f32 = 0.282_094_79;
const ZIP_LOCAL: [u8; 4] = [0x50, 0x4b, 0x03, 0x04];
const ZIP_CENTRAL: [u8; 4] = [0x50, 0x4b, 0x01, 0x02];
const ZIP_END: [u8; 4] = [0x50, 0x4b, 0x05, 0x06];

// ---------------------------------------------------------------------------
// Test-only SOG writer
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Method {
    Stored,
    Deflate,
}

/// Analytic quantization error bounds derived while encoding.
struct Tolerances {
    position: [f32; 3],
    /// One 16-bit step of the per-axis log-domain range.
    position_log_step: [f32; 3],
    scale: f32,
    color: f32,
    opacity: f32,
    sh: f32,
    rotation_degrees: f32,
}

struct Parts {
    meta: Value,
    /// Property planes in archive order, after `meta.json`.
    entries: Vec<(String, Vec<u8>)>,
    tolerances: Tolerances,
    /// One decoded RGBA buffer per plane, charged to the decompressed budget.
    decoded_bytes: u64,
}

impl Parts {
    fn meta_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(&self.meta).expect("meta.json serializes")
    }

    fn zip(&self, method: Method) -> Vec<u8> {
        let mut entries = Vec::with_capacity(self.entries.len() + 1);
        entries.push((META.to_string(), self.meta_bytes()));
        entries.extend(self.entries.iter().cloned());
        build_zip(&entries, method)
    }

    /// Sum of the central directory's declared uncompressed entry sizes.
    fn declared_total(&self) -> u64 {
        let meta = self.meta_bytes();
        self.entries
            .iter()
            .map(|(_, data)| u64::try_from(data.len()).unwrap_or(u64::MAX))
            .sum::<u64>()
            + u64::try_from(meta.len()).unwrap_or(u64::MAX)
    }
}

fn log_transform(value: f32) -> f32 {
    value.signum() * (value.abs() + 1.0).ln()
}

fn quantize_u16(value: f32, min: f32, max: f32) -> u16 {
    if max <= min {
        return 0;
    }
    let unit = ((value - min) / (max - min)).clamp(0.0, 1.0);
    (unit * 65535.0).round().clamp(0.0, 65535.0) as u16
}

fn quantize_codebook(value: f32, min: f32, max: f32) -> u8 {
    if max <= min {
        return 0;
    }
    let unit = ((value - min) / (max - min)).clamp(0.0, 1.0);
    (unit * 255.0).round().clamp(0.0, 255.0) as u8
}

fn codebook_entries(min: f32, max: f32) -> [f32; 256] {
    std::array::from_fn(|index| {
        let unit = index as f32 / 255.0;
        min + (max - min) * unit
    })
}

fn codebook_values(codebook: &[f32; 256]) -> Vec<f64> {
    codebook.iter().map(|value| f64::from(*value)).collect()
}

/// Widens a value range so the encoder never divides by zero.
fn usable_range(min: f32, max: f32) -> (f32, f32) {
    if max > min {
        (min, max)
    } else {
        (min, min + 1.0e-4)
    }
}

fn encode_smallest_three(rotation: [f32; 4]) -> [u8; 4] {
    let mut quaternion = rotation;
    let length = quaternion
        .iter()
        .map(|value| value * value)
        .sum::<f32>()
        .sqrt();
    if length > 0.0 {
        for value in &mut quaternion {
            *value /= length;
        }
    }
    let mut wxyz = [quaternion[3], quaternion[0], quaternion[1], quaternion[2]];
    let mut mode = 0_usize;
    for index in 1..4 {
        if wxyz[index].abs() > wxyz[mode].abs() {
            mode = index;
        }
    }
    // The omitted (largest-magnitude) component is reconstructed as
    // non-negative, so negate the quaternion when it is negative. `q` and `-q`
    // are the same rotation, so this only fixes the double-cover sign.
    if wxyz[mode] < 0.0 {
        wxyz = [-wxyz[0], -wxyz[1], -wxyz[2], -wxyz[3]];
    }
    let mut kept = [0.0_f32; 3];
    let mut slot = 0_usize;
    for (index, &component) in wxyz.iter().enumerate() {
        if index != mode {
            kept[slot] = component;
            slot += 1;
        }
    }
    let byte = |component: f32| {
        ((component * std::f32::consts::SQRT_2 + 1.0) * 0.5 * 255.0)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    [
        byte(kept[0]),
        byte(kept[1]),
        byte(kept[2]),
        252 + mode as u8,
    ]
}

fn encode_exp_map(rotation: [f32; 4]) -> [u8; 4] {
    let mut quaternion = rotation;
    let length = quaternion
        .iter()
        .map(|value| value * value)
        .sum::<f32>()
        .sqrt();
    if length <= 0.0 {
        return [128, 128, 128, 255];
    }
    let sign = if quaternion[3] < 0.0 {
        -1.0 / length
    } else {
        1.0 / length
    };
    for value in &mut quaternion {
        *value *= sign;
    }
    let vector = (quaternion[0] * quaternion[0]
        + quaternion[1] * quaternion[1]
        + quaternion[2] * quaternion[2])
        .sqrt();
    let scale = if vector > 1.0e-12 {
        vector.atan2(quaternion[3]) / vector / std::f32::consts::FRAC_PI_2
    } else {
        1.0 / std::f32::consts::FRAC_PI_2
    };
    let byte = |component: f32| {
        (component * scale * 127.0 + 128.0)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    [
        byte(quaternion[0]),
        byte(quaternion[1]),
        byte(quaternion[2]),
        255,
    ]
}

fn encode_webp(pixels: &[u8], width: usize, height: usize, color: ColorType) -> Vec<u8> {
    let mut output = Vec::new();
    WebPEncoder::new(&mut output)
        .encode(
            pixels,
            u32::try_from(width).expect("plane width"),
            u32::try_from(height).expect("plane height"),
            color,
        )
        .expect("lossless WebP encode");
    output
}

fn encode_parts(
    gaussians: &[Gaussian],
    version: u32,
    sh_degree: u8,
    plane_pixels: Option<(usize, usize)>,
) -> Parts {
    let count = gaussians.len();
    let (width, height) = plane_pixels.unwrap_or_else(|| {
        let width = count.clamp(1, 16);
        (width, count.div_ceil(width).max(1))
    });
    let pixels = width * height;
    // A short plane (used by the refusal tests) may cover fewer Gaussians than
    // the archive declares; only the covered pixels are written.
    let covered = count.min(pixels);
    let mut decoded_bytes = 0_u64;

    // Positions: symmetric log transform, per-axis 16-bit split planes.
    let logs: Vec<[f32; 3]> = gaussians
        .iter()
        .map(|gaussian| gaussian.position.map(log_transform))
        .collect();
    let mut means_mins = [0.0_f32; 3];
    let mut means_maxs = [1.0e-4_f32; 3];
    if let Some(first) = logs.first() {
        means_mins = *first;
        means_maxs = *first;
        for log in &logs {
            for axis in 0..3 {
                means_mins[axis] = means_mins[axis].min(log[axis]);
                means_maxs[axis] = means_maxs[axis].max(log[axis]);
            }
        }
    }
    for axis in 0..3 {
        let (min, max) = usable_range(means_mins[axis], means_maxs[axis]);
        means_mins[axis] = min;
        means_maxs[axis] = max;
    }
    let mut means_l = vec![0x7f_u8; pixels * 3];
    let mut means_u = vec![0x7f_u8; pixels * 3];
    for (index, log) in logs.iter().take(covered).enumerate() {
        for axis in 0..3 {
            let quantized = quantize_u16(log[axis], means_mins[axis], means_maxs[axis]);
            means_l[index * 3 + axis] = (quantized & 0xff) as u8;
            means_u[index * 3 + axis] = (quantized >> 8) as u8;
        }
    }

    // Scales: log-domain codebook.
    let scale_logs: Vec<[f32; 3]> = gaussians
        .iter()
        .map(|gaussian| gaussian.scale.map(f32::ln))
        .collect();
    let (mut scale_min, mut scale_max) = (0.0_f32, 1.0e-4_f32);
    if let Some(first) = scale_logs.first() {
        scale_min = first.iter().copied().fold(f32::INFINITY, f32::min);
        scale_max = first.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        for log in &scale_logs {
            for value in log {
                scale_min = scale_min.min(*value);
                scale_max = scale_max.max(*value);
            }
        }
    }
    let (scale_min, scale_max) = usable_range(scale_min, scale_max);
    let scale_codebook = codebook_entries(scale_min, scale_max);
    let mut scales = vec![0x7f_u8; pixels * 3];
    for (index, log) in scale_logs.iter().take(covered).enumerate() {
        for axis in 0..3 {
            scales[index * 3 + axis] = quantize_codebook(log[axis], scale_min, scale_max);
        }
    }

    // Colour: DC codebook.
    let dc: Vec<[f32; 3]> = gaussians
        .iter()
        .map(|gaussian| gaussian.color.map(|channel| (channel - 0.5) / SH_C0))
        .collect();
    let (mut dc_min, mut dc_max) = (0.0_f32, 1.0e-4_f32);
    if let Some(first) = dc.first() {
        dc_min = first.iter().copied().fold(f32::INFINITY, f32::min);
        dc_max = first.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        for value in &dc {
            for channel in value {
                dc_min = dc_min.min(*channel);
                dc_max = dc_max.max(*channel);
            }
        }
    }
    let (dc_min, dc_max) = usable_range(dc_min, dc_max);
    let dc_codebook = codebook_entries(dc_min, dc_max);
    let mut sh0 = vec![0x7f_u8; pixels * 4];
    for (index, value) in dc.iter().take(covered).enumerate() {
        for channel in 0..3 {
            sh0[index * 4 + channel] = quantize_codebook(value[channel], dc_min, dc_max);
        }
        let opacity = gaussians[index].opacity.clamp(0.0, 1.0);
        sh0[index * 4 + 3] = if version == 3 {
            (opacity.sqrt() * 204.0).round().clamp(0.0, 255.0) as u8
        } else {
            (opacity * 255.0).round() as u8
        };
    }

    // Orientation.
    let mut quats = vec![0x7f_u8; pixels * 4];
    for (index, gaussian) in gaussians.iter().take(covered).enumerate() {
        let encoded = if version == 3 {
            encode_exp_map(gaussian.rotation)
        } else {
            encode_smallest_three(gaussian.rotation)
        };
        quats[index * 4..index * 4 + 4].copy_from_slice(&encoded);
    }

    let mut entries = vec![
        (
            "means_l.webp".to_string(),
            encode_webp(&means_l, width, height, ColorType::Rgb8),
        ),
        (
            "means_u.webp".to_string(),
            encode_webp(&means_u, width, height, ColorType::Rgb8),
        ),
        (
            "scales.webp".to_string(),
            encode_webp(&scales, width, height, ColorType::Rgb8),
        ),
        (
            "quats.webp".to_string(),
            encode_webp(&quats, width, height, ColorType::Rgba8),
        ),
        (
            "sh0.webp".to_string(),
            encode_webp(&sh0, width, height, ColorType::Rgba8),
        ),
    ];
    decoded_bytes += u64::try_from(pixels * 4 * 5).unwrap_or(u64::MAX);

    let mut meta = json!({
        "version": version,
        "asset": {"generator": "splat-core sog test writer"},
        "count": count,
        "means": {
            "mins": means_mins.iter().map(|value| f64::from(*value)).collect::<Vec<f64>>(),
            "maxs": means_maxs.iter().map(|value| f64::from(*value)).collect::<Vec<f64>>(),
            "files": ["means_l.webp", "means_u.webp"],
        },
        "scales": {
            "codebook": codebook_values(&scale_codebook),
            "files": ["scales.webp"],
        },
        "quats": {"files": ["quats.webp"]},
        "sh0": {
            "codebook": codebook_values(&dc_codebook),
            "files": ["sh0.webp"],
        },
    });

    // Higher-order SH: one palette entry per Gaussian, degree `sh_degree`.
    let mut sh_tolerance = 0.0_f32;
    if sh_degree > 0 {
        let coefficients = basis_count(sh_degree);
        let mut rest_min = f32::INFINITY;
        let mut rest_max = f32::NEG_INFINITY;
        for gaussian in gaussians {
            let sh = gaussian
                .higher_sh
                .unwrap_or_else(|| panic!("sh_degree {sh_degree} needs rest coefficients"));
            for basis in 0..coefficients {
                for channel in 0..3 {
                    let value = sh.rest()[basis][channel];
                    rest_min = rest_min.min(value);
                    rest_max = rest_max.max(value);
                }
            }
        }
        let (rest_min, rest_max) = usable_range(
            if rest_min.is_finite() { rest_min } else { 0.0 },
            if rest_max.is_finite() {
                rest_max
            } else {
                1.0e-4
            },
        );
        let rest_codebook = codebook_entries(rest_min, rest_max);
        let palette_rows = count.div_ceil(64).max(1);
        let centroids_width = 64 * coefficients;
        let mut centroids = vec![0x7f_u8; centroids_width * palette_rows * 3];
        let mut labels = vec![0x7f_u8; pixels * 3];
        for (index, gaussian) in gaussians.iter().enumerate() {
            let sh = gaussian.higher_sh.expect("rest coefficients");
            let row = index / 64;
            let column_base = (index % 64) * coefficients;
            for basis in 0..coefficients {
                let pixel = row * centroids_width + column_base + basis;
                for channel in 0..3 {
                    centroids[pixel * 3 + channel] =
                        quantize_codebook(sh.rest()[basis][channel], rest_min, rest_max);
                }
            }
            if index < pixels {
                labels[index * 3] = (index & 0xff) as u8;
                labels[index * 3 + 1] = ((index >> 8) & 0xff) as u8;
                labels[index * 3 + 2] = if version == 3 {
                    ((index >> 16) & 0xff) as u8
                } else {
                    0
                };
            }
        }
        meta["shN"] = json!({
            "count": count,
            "bands": sh_degree,
            "codebook": codebook_values(&rest_codebook),
            "files": ["shN_centroids.webp", "shN_labels.webp"],
        });
        entries.push((
            "shN_centroids.webp".to_string(),
            encode_webp(&centroids, centroids_width, palette_rows, ColorType::Rgb8),
        ));
        entries.push((
            "shN_labels.webp".to_string(),
            encode_webp(&labels, width, height, ColorType::Rgb8),
        ));
        decoded_bytes += u64::try_from(centroids_width * palette_rows * 4).unwrap_or(u64::MAX);
        decoded_bytes += u64::try_from(pixels * 4).unwrap_or(u64::MAX);
        let rest_step = (rest_max - rest_min) / 255.0;
        sh_tolerance = 0.5 * rest_step + 1.0e-6;
    }

    let mut position = [0.0_f32; 3];
    let mut position_log_step = [0.0_f32; 3];
    for axis in 0..3 {
        let step = (means_maxs[axis] - means_mins[axis]) / 65535.0;
        position_log_step[axis] = step;
        let bound = means_mins[axis].abs().max(means_maxs[axis].abs());
        position[axis] = 0.5 * step * bound.exp() + 1.0e-5;
    }
    let scale_step = (scale_max - scale_min) / 255.0;
    let scale_bound = scale_min.abs().max(scale_max.abs());
    let scale_tolerance = (scale_bound + scale_step).exp() * 0.5 * scale_step + 1.0e-6;
    let color_tolerance = SH_C0 * 0.5 * (dc_max - dc_min) / 255.0 + 1.0e-5;
    let opacity_tolerance = if version == 3 {
        255.0 / (204.0 * 204.0) + 1.0e-6
    } else {
        1.0 / 510.0 + 1.0e-6
    };

    Parts {
        meta,
        entries,
        tolerances: Tolerances {
            position,
            position_log_step,
            scale: scale_tolerance,
            color: color_tolerance,
            opacity: opacity_tolerance,
            sh: sh_tolerance,
            rotation_degrees: if version == 3 { 1.5 } else { 2.5 },
        },
        decoded_bytes,
    }
}

// ---------------------------------------------------------------------------
// ZIP writer
// ---------------------------------------------------------------------------

fn crc32(data: &[u8]) -> u32 {
    let mut crc = Crc::new();
    crc.update(data);
    crc.sum()
}

fn deflate(data: &[u8]) -> Vec<u8> {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).expect("deflate write");
    encoder.finish().expect("deflate finish")
}

fn build_zip(entries: &[(String, Vec<u8>)], method: Method) -> Vec<u8> {
    let mut output = Vec::new();
    let mut directory = Vec::new();
    for (name, data) in entries {
        let offset = u32::try_from(output.len()).expect("archive offset");
        let (payload, method_code) = match method {
            Method::Stored => (data.clone(), 0_u16),
            Method::Deflate => (deflate(data), 8_u16),
        };
        let crc = crc32(data);
        let name_bytes = name.as_bytes();
        let name_length = u16::try_from(name_bytes.len()).expect("entry name length");
        let compressed_length = u32::try_from(payload.len()).expect("compressed length");
        let uncompressed_length = u32::try_from(data.len()).expect("uncompressed length");

        output.extend_from_slice(&ZIP_LOCAL);
        output.extend_from_slice(&20_u16.to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(&method_code.to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(&0x0021_u16.to_le_bytes());
        output.extend_from_slice(&crc.to_le_bytes());
        output.extend_from_slice(&compressed_length.to_le_bytes());
        output.extend_from_slice(&uncompressed_length.to_le_bytes());
        output.extend_from_slice(&name_length.to_le_bytes());
        output.extend_from_slice(&0_u16.to_le_bytes());
        output.extend_from_slice(name_bytes);
        output.extend_from_slice(&payload);

        directory.extend_from_slice(&ZIP_CENTRAL);
        directory.extend_from_slice(&20_u16.to_le_bytes());
        directory.extend_from_slice(&20_u16.to_le_bytes());
        directory.extend_from_slice(&0_u16.to_le_bytes());
        directory.extend_from_slice(&method_code.to_le_bytes());
        directory.extend_from_slice(&0_u16.to_le_bytes());
        directory.extend_from_slice(&0x0021_u16.to_le_bytes());
        directory.extend_from_slice(&crc.to_le_bytes());
        directory.extend_from_slice(&compressed_length.to_le_bytes());
        directory.extend_from_slice(&uncompressed_length.to_le_bytes());
        directory.extend_from_slice(&name_length.to_le_bytes());
        directory.extend_from_slice(&0_u16.to_le_bytes());
        directory.extend_from_slice(&0_u16.to_le_bytes());
        directory.extend_from_slice(&0_u16.to_le_bytes());
        directory.extend_from_slice(&0_u16.to_le_bytes());
        directory.extend_from_slice(&0_u32.to_le_bytes());
        directory.extend_from_slice(&offset.to_le_bytes());
        directory.extend_from_slice(name_bytes);
    }
    let directory_offset = u32::try_from(output.len()).expect("directory offset");
    let directory_size = u32::try_from(directory.len()).expect("directory size");
    let entry_count = u16::try_from(entries.len()).expect("entry count");
    output.extend_from_slice(&directory);
    output.extend_from_slice(&ZIP_END);
    output.extend_from_slice(&0_u16.to_le_bytes());
    output.extend_from_slice(&0_u16.to_le_bytes());
    output.extend_from_slice(&entry_count.to_le_bytes());
    output.extend_from_slice(&entry_count.to_le_bytes());
    output.extend_from_slice(&directory_size.to_le_bytes());
    output.extend_from_slice(&directory_offset.to_le_bytes());
    output.extend_from_slice(&0_u16.to_le_bytes());
    output
}

// ---------------------------------------------------------------------------
// Assertions
// ---------------------------------------------------------------------------

fn gaussians_of(scene: &SplatScene) -> Vec<Gaussian> {
    match scene.sets() {
        [PrimitiveSet::Gaussians(cloud)] => cloud.to_vec(),
        other => panic!("expected one Gaussian set, found {} sets", other.len()),
    }
}

fn assert_rotation(actual: [f32; 4], expected: [f32; 4], max_degrees: f32, index: usize) {
    assert!(
        actual.iter().all(|value| value.is_finite()),
        "gaussian {index} rotation is not finite"
    );
    let norm = actual.iter().map(|value| value * value).sum::<f32>().sqrt();
    assert!(
        (norm - 1.0).abs() < 1.0e-5,
        "gaussian {index} rotation norm {norm} is not unit"
    );
    let dot = (0..4)
        .map(|axis| actual[axis] * expected[axis])
        .sum::<f32>()
        .abs()
        .clamp(0.0, 1.0);
    let degrees = 2.0 * dot.acos().to_degrees();
    assert!(
        degrees <= max_degrees,
        "gaussian {index} rotation differs by {degrees} deg (max {max_degrees})"
    );
}

/// Checks every decoded field against the source and returns the largest
/// position delta, proving the quantization actually changed the values.
fn assert_scene_matches(source: &[Gaussian], decoded: &SplatScene, tolerance: &Tolerances) -> f32 {
    let actual = gaussians_of(decoded);
    assert_eq!(actual.len(), source.len(), "primitive count");
    let mut max_position_delta = 0.0_f32;
    for (index, (actual, expected)) in actual.iter().zip(source).enumerate() {
        for axis in 0..3 {
            assert!(
                actual.position[axis].is_finite(),
                "gaussian {index} position"
            );
            let delta = (actual.position[axis] - expected.position[axis]).abs();
            max_position_delta = max_position_delta.max(delta);
            assert!(
                delta <= tolerance.position[axis],
                "gaussian {index} position[{axis}] delta {delta} over tolerance {}",
                tolerance.position[axis]
            );
            // The spec quantizes the *log-domain* position to 16 bits, so the
            // log-domain error must stay inside half a step. Matching index to
            // index is what proves the ordering: a permutation would place a
            // neighbour's position here and blow both bounds.
            let log_delta = (log_transform(actual.position[axis])
                - log_transform(expected.position[axis]))
            .abs();
            assert!(
                log_delta <= 0.5 * tolerance.position_log_step[axis] + 2.0e-6,
                "gaussian {index} log position[{axis}] delta {log_delta} over half a step ({})",
                0.5 * tolerance.position_log_step[axis]
            );
            assert!(actual.scale[axis] > 0.0, "gaussian {index} scale[{axis}]");
            let scale_delta = (actual.scale[axis] - expected.scale[axis]).abs();
            assert!(
                scale_delta <= tolerance.scale,
                "gaussian {index} scale[{axis}] delta {scale_delta} over tolerance {}",
                tolerance.scale
            );
            let color_delta = (actual.color[axis] - expected.color[axis]).abs();
            assert!(
                color_delta <= tolerance.color,
                "gaussian {index} color[{axis}] delta {color_delta} over tolerance {}",
                tolerance.color
            );
            assert!(
                (0.0..=1.0).contains(&actual.color[axis]),
                "gaussian {index} colour outside [0, 1]"
            );
        }
        assert!(
            actual.opacity.is_finite() && (0.0..=1.0).contains(&actual.opacity),
            "gaussian {index} opacity outside [0, 1]"
        );
        let opacity_delta = (actual.opacity - expected.opacity).abs();
        assert!(
            opacity_delta <= tolerance.opacity,
            "gaussian {index} opacity delta {opacity_delta} over tolerance {}",
            tolerance.opacity
        );
        assert_rotation(
            actual.rotation,
            expected.rotation,
            tolerance.rotation_degrees,
            index,
        );
        match (expected.higher_sh, actual.higher_sh) {
            (None, None) => {}
            (Some(expected_sh), Some(actual_sh)) => {
                assert_eq!(
                    actual_sh.degree(),
                    expected_sh.degree(),
                    "gaussian {index} SH degree"
                );
                for basis in 0..basis_count(expected_sh.degree()) {
                    for channel in 0..3 {
                        let delta = (actual_sh.rest()[basis][channel]
                            - expected_sh.rest()[basis][channel])
                            .abs();
                        assert!(
                            delta <= tolerance.sh,
                            "gaussian {index} SH[{basis}][{channel}] delta {delta} over tolerance {}",
                            tolerance.sh
                        );
                    }
                }
            }
            (expected_sh, actual_sh) => panic!(
                "gaussian {index} SH presence changed: {:?} -> {:?}",
                expected_sh.map(|sh| sh.degree()),
                actual_sh.map(|sh| sh.degree())
            ),
        }
    }
    max_position_delta
}

fn degree_zero_scene(seed: u64, count: usize) -> Vec<Gaussian> {
    gaussians_of(&fixture::gaussian_cloud(seed, count))
}

fn degree_one_scene(seed: u64, count: usize) -> Vec<Gaussian> {
    let mut gaussians = degree_zero_scene(seed, count);
    for (index, gaussian) in gaussians.iter_mut().enumerate() {
        let mut channel_major = [[0.0_f32; SH_REST_COEFFICIENTS]; 3];
        for (channel, channel_row) in channel_major.iter_mut().enumerate() {
            for (basis, coeff) in channel_row.iter_mut().take(3).enumerate() {
                *coeff = 0.11
                    * (index as f32 + 1.0)
                    * ((basis as f32 + 1.0) * 0.37 - channel as f32 * 0.23);
            }
        }
        gaussian.higher_sh = Some(
            ShCoefficients::from_channel_major(1, channel_major).expect("degree 1 coefficients"),
        );
    }
    gaussians
}

fn limits() -> LoadLimits {
    LoadLimits::default()
}

fn expect_error(bytes: &[u8]) -> SplatError {
    sog::load(bytes, &limits()).expect_err("archive must be refused")
}

// ---------------------------------------------------------------------------
// Round trips
// ---------------------------------------------------------------------------

#[test]
fn version_3_degree_zero_round_trip() {
    let source = degree_zero_scene(0x50_47_00, 24);
    let parts = encode_parts(&source, 3, 0, None);
    let bytes = parts.zip(Method::Deflate);
    let decoded = sog::load(&bytes, &limits()).expect("version 3 SOG loads");
    let max_delta = assert_scene_matches(&source, &decoded, &parts.tolerances);
    assert!(max_delta > 0.0, "the archive must be quantized, not exact");
    assert!(
        max_delta
            <= parts
                .tolerances
                .position
                .iter()
                .copied()
                .fold(0.0, f32::max)
    );
    assert!(sog::SPEC_REVISION.contains("2026-12-07"));
}

#[test]
fn version_3_stored_entries_round_trip() {
    let source = degree_zero_scene(0x50_47_02, 19);
    let parts = encode_parts(&source, 3, 0, None);
    let bytes = parts.zip(Method::Stored);
    let decoded = sog::load(&bytes, &limits()).expect("stored-entry SOG loads");
    assert_scene_matches(&source, &decoded, &parts.tolerances);
}

#[test]
fn version_2_degree_zero_round_trip() {
    let source = degree_zero_scene(0x50_47_01, 24);
    let parts = encode_parts(&source, 2, 0, None);
    let bytes = parts.zip(Method::Deflate);
    let decoded = sog::load(&bytes, &limits()).expect("version 2 SOG loads");
    let max_delta = assert_scene_matches(&source, &decoded, &parts.tolerances);
    assert!(max_delta > 0.0, "the archive must be quantized, not exact");
}

#[test]
fn version_3_degree_one_sh_round_trip() {
    let source = degree_one_scene(0x50_47_03, 20);
    let parts = encode_parts(&source, 3, 1, None);
    let bytes = parts.zip(Method::Deflate);
    let decoded = sog::load(&bytes, &limits()).expect("degree 1 SOG loads");
    assert_scene_matches(&source, &decoded, &parts.tolerances);
    for gaussian in gaussians_of(&decoded) {
        let sh = gaussian.higher_sh.expect("decoded rest coefficients");
        assert_eq!(sh.degree(), 1);
        assert!(
            sh.shade([0.0, 0.0, 1.0])
                .iter()
                .all(|value| value.is_finite())
        );
    }
}

#[test]
fn version_2_degree_one_sh_round_trip() {
    let source = degree_one_scene(0x50_47_04, 8);
    let parts = encode_parts(&source, 2, 1, None);
    let bytes = parts.zip(Method::Deflate);
    let decoded = sog::load(&bytes, &limits()).expect("version 2 degree 1 SOG loads");
    assert_scene_matches(&source, &decoded, &parts.tolerances);
}

#[test]
fn quantization_tolerance_is_not_vacuous() {
    let source = degree_zero_scene(0x50_47_05, 16);
    let parts = encode_parts(&source, 3, 0, None);
    let bytes = parts.zip(Method::Deflate);
    let decoded = sog::load(&bytes, &limits()).expect("version 3 SOG loads");
    let actual = gaussians_of(&decoded);
    let mut shifted = source.clone();
    for gaussian in &mut shifted {
        gaussian.position[0] += 0.05;
    }
    for (index, gaussian) in actual.iter().enumerate() {
        let delta = (gaussian.position[0] - shifted[index].position[0]).abs();
        assert!(
            delta > parts.tolerances.position[0],
            "gaussian {index}: a 0.05 shift ({delta}) must exceed the {} quantization tolerance",
            parts.tolerances.position[0]
        );
    }
}

#[test]
fn round_trip_is_deterministic_and_stable() {
    let source = degree_zero_scene(0x50_47_06, 16);
    let parts = encode_parts(&source, 3, 0, None);
    let bytes = parts.zip(Method::Deflate);
    let first = sog::load(&bytes, &limits()).expect("first load");
    let again = sog::load(&bytes, &limits()).expect("second load");
    assert_eq!(first, again, "loading is deterministic");
    assert_eq!(
        parts.zip(Method::Deflate),
        bytes,
        "the writer is byte-deterministic"
    );

    let reencoded = encode_parts(&gaussians_of(&first), 3, 0, None);
    let second = sog::load(&reencoded.zip(Method::Deflate), &limits()).expect("second generation");
    assert_eq!(
        first, second,
        "a scene round-tripped twice must decode identically"
    );
    assert_scene_matches(&gaussians_of(&first), &second, &reencoded.tolerances);
}

// ---------------------------------------------------------------------------
// Detection and dispatch
// ---------------------------------------------------------------------------

#[test]
fn detects_and_dispatches_bundled_sog() {
    let source = degree_zero_scene(0x50_47_07, 8);
    let parts = encode_parts(&source, 3, 0, None);
    let bytes = parts.zip(Method::Stored);
    assert_eq!(detect_format(&bytes), Some(SplatFormat::Sog));
    let direct = sog::load(&bytes, &limits()).expect("direct load");
    let dispatched = load_scene(&bytes, SplatFormat::Sog, &limits()).expect("load_scene dispatch");
    assert_eq!(direct, dispatched);

    let other = build_zip(
        &[("notes.txt".to_string(), b"hello".to_vec())],
        Method::Stored,
    );
    assert_eq!(detect_format(&other), None);
    assert_eq!(detect_format(b"not a splat file"), None);
    assert_eq!(
        detect_format(&bytes[..20]),
        None,
        "truncated header peeks fail closed"
    );
}

// ---------------------------------------------------------------------------
// Typed refusals
// ---------------------------------------------------------------------------

#[test]
fn refuses_non_zip_bytes() {
    for bytes in [
        b"not a zip archive at all".as_slice(),
        b"".as_slice(),
        b"PK\x03\x04 truncated".as_slice(),
        &[0x50, 0x4b, 0x05, 0x06, 0, 0][..],
    ] {
        assert!(
            matches!(expect_error(bytes), SplatError::Malformed { .. }),
            "expected Malformed for {bytes:?}"
        );
    }
}

#[test]
fn refuses_missing_meta_json() {
    let bytes = build_zip(
        &[("other.txt".to_string(), b"hello".to_vec())],
        Method::Deflate,
    );
    match expect_error(&bytes) {
        SplatError::Malformed { format, detail } => {
            assert_eq!(format, "sog");
            assert!(detail.contains("meta.json"), "detail: {detail}");
        }
        other => panic!("expected Malformed, found {other:?}"),
    }
}

#[test]
fn refuses_unsupported_versions() {
    let source = degree_zero_scene(0x50_47_08, 4);
    for version in [1_u64, 4, 5] {
        let parts = encode_parts(&source, 3, 0, None);
        let mut meta = parts.meta.clone();
        meta["version"] = json!(version);
        let bytes = build_zip(
            &{
                let mut entries =
                    vec![(META.to_string(), serde_json::to_vec(&meta).expect("meta"))];
                entries.extend(parts.entries.iter().cloned());
                entries
            },
            Method::Deflate,
        );
        assert!(
            matches!(expect_error(&bytes), SplatError::Unsupported { .. }),
            "version {version} must be Unsupported"
        );
    }
}

#[test]
fn refuses_unknown_meta_fields() {
    let source = degree_zero_scene(0x50_47_09, 4);
    let parts = encode_parts(&source, 3, 0, None);
    let mut meta = parts.meta.clone();
    meta["mystery"] = json!(1);
    let bytes = build_zip(
        &{
            let mut entries = vec![(META.to_string(), serde_json::to_vec(&meta).expect("meta"))];
            entries.extend(parts.entries.iter().cloned());
            entries
        },
        Method::Deflate,
    );
    assert!(matches!(expect_error(&bytes), SplatError::Malformed { .. }));
}

#[test]
fn refuses_two_dgs_model() {
    let source = degree_zero_scene(0x50_47_0a, 4);
    let parts = encode_parts(&source, 3, 0, None);
    let mut meta = parts.meta.clone();
    meta["model"] = json!("2dgs");
    let bytes = build_zip(
        &{
            let mut entries = vec![(META.to_string(), serde_json::to_vec(&meta).expect("meta"))];
            entries.extend(parts.entries.iter().cloned());
            entries
        },
        Method::Deflate,
    );
    assert!(matches!(
        expect_error(&bytes),
        SplatError::Unsupported { .. }
    ));
}

#[test]
fn refuses_sh_degree_four_palette() {
    let source = degree_zero_scene(0x50_47_0b, 4);
    let parts = encode_parts(&source, 3, 0, None);
    let mut meta = parts.meta.clone();
    meta["shN"] = json!({"count": 1, "bands": 4});
    let bytes = build_zip(
        &{
            let mut entries = vec![(META.to_string(), serde_json::to_vec(&meta).expect("meta"))];
            entries.extend(parts.entries.iter().cloned());
            entries
        },
        Method::Deflate,
    );
    match expect_error(&bytes) {
        SplatError::Unsupported { detail, .. } => {
            assert!(detail.contains("degree 4"), "detail: {detail}");
        }
        other => panic!("expected Unsupported, found {other:?}"),
    }
}

#[test]
fn refuses_primitive_budget() {
    let source = degree_zero_scene(0x50_47_0c, 24);
    let parts = encode_parts(&source, 3, 0, None);
    let bytes = parts.zip(Method::Deflate);
    let tight = LoadLimits {
        max_primitives: 4,
        ..limits()
    };
    match sog::load(&bytes, &tight) {
        Err(SplatError::PrimitiveBudgetExceeded { count, limit }) => {
            assert_eq!(count, 24);
            assert_eq!(limit, 4);
        }
        other => panic!("expected PrimitiveBudgetExceeded, found {other:?}"),
    }
}

#[test]
fn refuses_decompressed_entry_budget() {
    let source = degree_zero_scene(0x50_47_0d, 8);
    let parts = encode_parts(&source, 3, 0, None);
    let bytes = parts.zip(Method::Deflate);
    let tight = LoadLimits {
        max_decompressed_bytes: 64,
        ..limits()
    };
    assert!(matches!(
        sog::load(&bytes, &tight),
        Err(SplatError::InputTooLarge { .. })
    ));
}

#[test]
fn refuses_archives_over_the_entry_bound() {
    let mut entries = Vec::new();
    for index in 0..65_u16 {
        entries.push((format!("file-{index}.bin"), vec![0_u8; 4]));
    }
    let bytes = build_zip(&entries, Method::Stored);
    match expect_error(&bytes) {
        SplatError::Malformed { detail, .. } => {
            assert!(detail.contains("64-entry bound"), "detail: {detail}");
        }
        other => panic!("expected Malformed, found {other:?}"),
    }
}

#[test]
fn refuses_encrypted_and_unknown_compression_entries() {
    let source = degree_zero_scene(0x50_47_13, 4);
    let parts = encode_parts(&source, 3, 0, None);
    let bytes = parts.zip(Method::Stored);
    // The central directory starts at the offset recorded 16 bytes into the
    // 22-byte end record, and its first flags/method fields sit at +8/+10.
    let end_record = bytes.len() - 22;
    let directory = usize::try_from(u32::from_le_bytes([
        bytes[end_record + 16],
        bytes[end_record + 17],
        bytes[end_record + 18],
        bytes[end_record + 19],
    ]))
    .expect("directory offset");

    let mut encrypted = bytes.clone();
    encrypted[directory + 8] |= 0x01;
    assert!(matches!(
        expect_error(&encrypted),
        SplatError::Unsupported { .. }
    ));

    let mut unsupported_method = bytes;
    unsupported_method[directory + 10] = 12;
    match expect_error(&unsupported_method) {
        SplatError::Unsupported { detail, .. } => {
            assert!(detail.contains("method 12"), "detail: {detail}");
        }
        other => panic!("expected Unsupported, found {other:?}"),
    }
}

#[test]
fn refuses_corrupt_webp_plane() {
    let source = degree_zero_scene(0x50_47_0e, 8);
    let parts = encode_parts(&source, 3, 0, None);
    let mut entries = parts.entries.clone();
    for (name, data) in &mut entries {
        if name == "means_l.webp" {
            *data = b"RIFF\x10\x00\x00\x00WEBPnot-a-real-lossless-frame".to_vec();
        }
    }
    let bytes = build_zip(
        &{
            let mut all = vec![(META.to_string(), parts.meta_bytes())];
            all.extend(entries);
            all
        },
        Method::Deflate,
    );
    assert!(
        matches!(expect_error(&bytes), SplatError::Decompression { .. }),
        "a corrupt WebP plane must fail as Decompression"
    );
}

#[test]
fn refuses_plane_too_small_for_count() {
    let source = degree_zero_scene(0x50_47_0f, 24);
    let parts = encode_parts(&source, 3, 0, Some((2, 2)));
    let bytes = parts.zip(Method::Deflate);
    match expect_error(&bytes) {
        SplatError::Malformed { detail, .. } => {
            assert!(detail.contains("meta.count"), "detail: {detail}");
        }
        other => panic!("expected Malformed, found {other:?}"),
    }
}

#[test]
fn accepts_a_valid_archive_with_exact_limits() {
    let source = degree_zero_scene(0x50_47_10, 12);
    let parts = encode_parts(&source, 3, 0, None);
    let bytes = parts.zip(Method::Deflate);
    let meta_length = u64::try_from(parts.meta_bytes().len()).expect("meta length");
    let exact = LoadLimits {
        max_input_bytes: u64::try_from(bytes.len()).expect("archive length"),
        // One limit must cover both the declared entry sizes (validated during
        // ZIP parsing) and the decoded plane buffers (charged while decoding).
        max_decompressed_bytes: parts.declared_total().max(parts.decoded_bytes),
        max_primitives: u64::try_from(source.len()).expect("count"),
        max_vertices: 8_000_000,
        max_faces: 16_000_000,
        max_header_bytes: meta_length,
    };
    sog::load(&bytes, &exact).expect("exact limits admit the archive");

    let shorter_input = LoadLimits {
        max_input_bytes: exact.max_input_bytes - 1,
        ..exact
    };
    assert!(matches!(
        sog::load(&bytes, &shorter_input),
        Err(SplatError::InputTooLarge { .. })
    ));
    let smaller_header = LoadLimits {
        max_header_bytes: exact.max_header_bytes - 1,
        ..exact
    };
    assert!(matches!(
        sog::load(&bytes, &smaller_header),
        Err(SplatError::HeaderTooLarge { .. })
    ));
    let smaller_decompressed = LoadLimits {
        max_decompressed_bytes: exact.max_decompressed_bytes - 1,
        ..exact
    };
    assert!(matches!(
        sog::load(&bytes, &smaller_decompressed),
        Err(SplatError::InputTooLarge { .. })
    ));
    let fewer_primitives = LoadLimits {
        max_primitives: exact.max_primitives - 1,
        ..exact
    };
    assert!(matches!(
        sog::load(&bytes, &fewer_primitives),
        Err(SplatError::PrimitiveBudgetExceeded { .. })
    ));
}

// ---------------------------------------------------------------------------
// Hostile-input sweeps
// ---------------------------------------------------------------------------

#[test]
fn truncated_prefixes_never_panic() {
    let source = degree_zero_scene(0x50_47_11, 8);
    let parts = encode_parts(&source, 3, 0, None);
    let bytes = parts.zip(Method::Deflate);
    for step in 0..64_usize {
        let cut = bytes.len() * step / 64;
        let result = sog::load(&bytes[..cut], &limits());
        assert!(
            result.is_err(),
            "a {cut}-byte prefix of a {} byte archive must be refused",
            bytes.len()
        );
    }
}

#[test]
fn corrupted_bytes_never_panic() {
    let source = degree_zero_scene(0x50_47_12, 8);
    let parts = encode_parts(&source, 3, 0, None);
    let bytes = parts.zip(Method::Deflate);
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    for _ in 0..64 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let position =
            usize::try_from(state % u64::try_from(bytes.len()).unwrap_or(1)).unwrap_or(0);
        let mut corrupted = bytes.clone();
        corrupted[position] ^= 0xa5;
        let _ = sog::load(&corrupted, &limits());
    }
}
