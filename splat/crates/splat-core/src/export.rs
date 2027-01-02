//! Deterministic exporters for fixtures and round-trip tests.
//!
//! Every exporter accepts exactly one primitive set and returns owned bytes.
//! Gaussian scenes export to PLY, SPLAT and SPZ; mesh scenes export to
//! face-bearing PLY and OFF/COFF. Soft triangles have no interchange format
//! yet and return a typed error.

use crate::error::SplatError;
use crate::format::SplatFormat;
use crate::format::splat_file::encode_byte;
use crate::format::spz;
use crate::math::{SH_C0, logit};
use crate::primitive::{
    Gaussian, PrimitiveSet, ShCoefficients, SplatScene, TriangleMesh, basis_count,
};

/// Exports `scene` in `format`.
pub fn export(scene: &SplatScene, format: SplatFormat) -> Result<Vec<u8>, SplatError> {
    match format {
        SplatFormat::Ply => export_ply(scene),
        SplatFormat::Splat => export_splat(scene),
        SplatFormat::Spz => export_spz(scene),
        SplatFormat::Sog => Err(SplatError::Unsupported {
            format: "sog",
            detail: "SOG export is not implemented".to_string(),
        }),
        SplatFormat::Off => export_off(scene),
    }
}

fn single_set(scene: &SplatScene) -> Result<&PrimitiveSet, SplatError> {
    match scene.sets() {
        [set] => Ok(set),
        _ => Err(SplatError::Unsupported {
            format: "export",
            detail: "expected exactly one primitive set".to_string(),
        }),
    }
}

/// Exports a Gaussian or mesh scene as binary little-endian PLY.
pub fn export_ply(scene: &SplatScene) -> Result<Vec<u8>, SplatError> {
    match single_set(scene)? {
        PrimitiveSet::Gaussians(gaussians) => Ok(gaussian_ply(gaussians)),
        PrimitiveSet::Mesh(mesh) => Ok(mesh_ply(mesh)),
        PrimitiveSet::SoftTriangles(_) => Err(SplatError::UnsupportedExport {
            kind: crate::primitive::PrimitiveKind::SoftTriangle,
        }),
    }
}

fn gaussian_ply(gaussians: &[Gaussian]) -> Vec<u8> {
    let degree = gaussians
        .iter()
        .filter_map(|gaussian| gaussian.higher_sh.map(ShCoefficients::degree))
        .max()
        .unwrap_or(0);
    let per_channel = basis_count(degree);
    let rest_count = per_channel.saturating_mul(3);
    debug_assert!(degree <= crate::primitive::SH_MAX_DEGREE);
    let mut header = format!(
        "ply\nformat binary_little_endian 1.0\ncomment splat-core fixture\nelement vertex {}\n\
         property float x\nproperty float y\nproperty float z\n\
         property float scale_0\nproperty float scale_1\nproperty float scale_2\n\
         property float f_dc_0\nproperty float f_dc_1\nproperty float f_dc_2\n\
         property float opacity\n\
         property float rot_0\nproperty float rot_1\nproperty float rot_2\nproperty float rot_3\n",
        gaussians.len()
    );
    for index in 0..rest_count {
        header.push_str(&format!("property float f_rest_{index}\n"));
    }
    header.push_str("end_header\n");
    let floats_per_vertex = 17_usize.saturating_add(rest_count);
    let body_bytes = gaussians
        .len()
        .saturating_mul(floats_per_vertex)
        .saturating_mul(4);
    let mut out = Vec::with_capacity(header.len().saturating_add(body_bytes));
    out.extend_from_slice(header.as_bytes());
    for gaussian in gaussians {
        for value in gaussian.position {
            out.extend_from_slice(&value.to_le_bytes());
        }
        for scale in gaussian.scale {
            out.extend_from_slice(&scale.max(1.0e-6).ln().to_le_bytes());
        }
        for channel in gaussian.color {
            out.extend_from_slice(&((channel - 0.5) / SH_C0).to_le_bytes());
        }
        out.extend_from_slice(&logit(gaussian.opacity).to_le_bytes());
        out.extend_from_slice(&gaussian.rotation[3].to_le_bytes());
        out.extend_from_slice(&gaussian.rotation[0].to_le_bytes());
        out.extend_from_slice(&gaussian.rotation[1].to_le_bytes());
        out.extend_from_slice(&gaussian.rotation[2].to_le_bytes());
        for channel in 0..3 {
            for basis in 0..per_channel {
                let value = gaussian
                    .higher_sh
                    .map_or(0.0, |sh| sh.rest()[basis][channel]);
                out.extend_from_slice(&value.to_le_bytes());
            }
        }
    }
    debug_assert!(out.len() >= header.len());
    out
}

fn mesh_ply(mesh: &TriangleMesh) -> Vec<u8> {
    let has_face_colors = !mesh.face_colors.is_empty();
    debug_assert!(!has_face_colors || mesh.face_colors.len() >= mesh.faces.len());
    let mut header = format!(
        "ply\nformat binary_little_endian 1.0\ncomment splat-core fixture\n\
         element vertex {}\n\
         property float x\nproperty float y\nproperty float z\n\
         property uchar red\nproperty uchar green\nproperty uchar blue\nproperty uchar alpha\n\
         element face {}\nproperty list uchar int vertex_indices\n",
        mesh.vertices.len(),
        mesh.faces.len()
    );
    if has_face_colors {
        header.push_str(
            "property uchar red\nproperty uchar green\nproperty uchar blue\nproperty uchar alpha\n",
        );
    }
    header.push_str("end_header\n");
    let capacity = header
        .len()
        .saturating_add(mesh.vertices.len().saturating_mul(16))
        .saturating_add(mesh.faces.len().saturating_mul(16));
    let mut out = Vec::with_capacity(capacity);
    out.extend_from_slice(header.as_bytes());
    for vertex in &mesh.vertices {
        for value in vertex.position {
            out.extend_from_slice(&value.to_le_bytes());
        }
        for channel in vertex.color {
            out.push(to_u8(channel));
        }
    }
    for (face_index, face) in mesh.faces.iter().enumerate() {
        out.push(3);
        for index in face {
            out.extend_from_slice(&(*index as i32).to_le_bytes());
        }
        if let Some(color) = mesh.face_colors.get(face_index) {
            for channel in color {
                out.push(to_u8(*channel));
            }
        }
    }
    debug_assert!(out.len() >= header.len());
    out
}

/// Exports a Gaussian scene as fixed 32-byte `.splat` records.
pub fn export_splat(scene: &SplatScene) -> Result<Vec<u8>, SplatError> {
    let PrimitiveSet::Gaussians(gaussians) = single_set(scene)? else {
        return Err(SplatError::UnsupportedExport {
            kind: single_set(scene)?.kind(),
        });
    };
    reject_higher_sh(gaussians, "splat")?;
    let expected = gaussians.len().saturating_mul(32);
    debug_assert_eq!(expected % 32, 0);
    let mut out = Vec::with_capacity(expected);
    for gaussian in gaussians {
        for value in gaussian.position {
            out.extend_from_slice(&value.to_le_bytes());
        }
        for scale in gaussian.scale {
            out.extend_from_slice(&scale.max(1.0e-6).ln().to_le_bytes());
        }
        out.push(to_u8(gaussian.color[0]));
        out.push(to_u8(gaussian.color[1]));
        out.push(to_u8(gaussian.color[2]));
        out.push(to_u8(gaussian.opacity));
        for component in gaussian.rotation {
            out.push(encode_byte(component));
        }
    }
    debug_assert_eq!(out.len(), expected);
    Ok(out)
}

/// Exports a Gaussian scene as gzip-wrapped SPZ version 2.
pub fn export_spz(scene: &SplatScene) -> Result<Vec<u8>, SplatError> {
    let PrimitiveSet::Gaussians(gaussians) = single_set(scene)? else {
        return Err(SplatError::UnsupportedExport {
            kind: single_set(scene)?.kind(),
        });
    };
    reject_higher_sh(gaussians, "spz")?;
    let count = u32::try_from(gaussians.len()).map_err(|_| SplatError::Unsupported {
        format: "spz",
        detail: "Gaussian count does not fit u32".to_string(),
    })?;
    let expected = 16_usize.saturating_add(gaussians.len().saturating_mul(19));
    debug_assert!(expected >= 16);
    let mut raw = Vec::with_capacity(expected);
    raw.extend_from_slice(&0x5053_474e_u32.to_le_bytes());
    raw.extend_from_slice(&2_u32.to_le_bytes());
    raw.extend_from_slice(&count.to_le_bytes());
    raw.extend_from_slice(&[0, 12, 0, 0]);
    for gaussian in gaussians {
        for axis in gaussian.position {
            let fixed = (axis * 4096.0).round().clamp(-8_388_608.0, 8_388_607.0) as i32;
            raw.extend_from_slice(&fixed.to_le_bytes()[..3]);
        }
    }
    for gaussian in gaussians {
        raw.push(to_u8(gaussian.opacity));
    }
    for gaussian in gaussians {
        raw.push(spz::encode_color(gaussian.color[0]));
        raw.push(spz::encode_color(gaussian.color[1]));
        raw.push(spz::encode_color(gaussian.color[2]));
    }
    for gaussian in gaussians {
        raw.push(spz::encode_scale(gaussian.scale[0]));
        raw.push(spz::encode_scale(gaussian.scale[1]));
        raw.push(spz::encode_scale(gaussian.scale[2]));
    }
    for gaussian in gaussians {
        let mut rotation = gaussian.rotation;
        if rotation[3] < 0.0 {
            for component in &mut rotation {
                *component = -*component;
            }
        }
        raw.push(spz::encode_rotation(rotation[0]));
        raw.push(spz::encode_rotation(rotation[1]));
        raw.push(spz::encode_rotation(rotation[2]));
    }
    debug_assert_eq!(raw.len(), expected);
    spz::compress(&raw)
}

fn reject_higher_sh(gaussians: &[Gaussian], format: &'static str) -> Result<(), SplatError> {
    if gaussians
        .iter()
        .any(|gaussian| gaussian.higher_sh.is_some())
    {
        return Err(SplatError::Unsupported {
            format,
            detail: "higher-order spherical harmonics".to_string(),
        });
    }
    Ok(())
}

/// Exports a mesh as text OFF, or COFF when face colours are present.
pub fn export_off(scene: &SplatScene) -> Result<Vec<u8>, SplatError> {
    let PrimitiveSet::Mesh(mesh) = single_set(scene)? else {
        return Err(SplatError::UnsupportedExport {
            kind: single_set(scene)?.kind(),
        });
    };
    let color_per_face = !mesh.face_colors.is_empty();
    debug_assert!(!color_per_face || mesh.face_colors.len() >= mesh.faces.len());
    let mut text = String::new();
    text.push_str(if color_per_face { "COFF\n" } else { "OFF\n" });
    text.push_str(&format!("{} {} 0\n", mesh.vertices.len(), mesh.faces.len()));
    for vertex in &mesh.vertices {
        text.push_str(&format!(
            "{} {} {} {} {} {}\n",
            vertex.position[0],
            vertex.position[1],
            vertex.position[2],
            vertex.color[0],
            vertex.color[1],
            vertex.color[2]
        ));
    }
    for (face_index, face) in mesh.faces.iter().enumerate() {
        if color_per_face {
            let color = mesh.face_colors[face_index];
            text.push_str(&format!(
                "3 {} {} {} {} {} {} {}\n",
                face[0], face[1], face[2], color[0], color[1], color[2], color[3]
            ));
        } else {
            text.push_str(&format!("3 {} {} {}\n", face[0], face[1], face[2]));
        }
    }
    debug_assert!(!text.is_empty());
    Ok(text.into_bytes())
}

fn to_u8(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0 + 0.5).floor() as u8
}
