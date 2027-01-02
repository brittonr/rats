//! `.off` / COFF text mesh loader.
//!
//! One record per line, `#` comments, `OFF` or `COFF` header. Vertex lines are
//! `x y z [nx ny nz] [r g b [a]]`; face lines are `3 i j k [r g b [a]]`.
//! Colours may be fractions in `[0, 1]` or integers in `[0, 255]`; values over
//! one are divided by 255. Only triangular faces are accepted.

use super::LoadLimits;
use crate::error::SplatError;
use crate::primitive::{MeshVertex, PrimitiveSet, SplatScene, TriangleMesh};

const FORMAT: &str = "off";

pub(crate) fn load(bytes: &[u8], limits: &LoadLimits) -> Result<SplatScene, SplatError> {
    let text = std::str::from_utf8(bytes).map_err(|_| SplatError::Malformed {
        format: FORMAT,
        detail: "payload is not valid UTF-8".to_string(),
    })?;
    let mut lines = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    let header = lines.next().ok_or_else(|| SplatError::Malformed {
        format: FORMAT,
        detail: "empty file".to_string(),
    })?;
    let mut header_parts = header.split_ascii_whitespace();
    let magic = header_parts.next().unwrap_or_default();
    if !matches!(magic, "OFF" | "COFF") {
        return Err(SplatError::Unsupported {
            format: FORMAT,
            detail: format!("header {magic:?}; only OFF and COFF are supported"),
        });
    }
    let inline: Vec<&str> = header_parts.collect();
    let counts: Vec<&str> = if inline.len() >= 2 {
        inline
    } else {
        lines
            .next()
            .ok_or_else(|| SplatError::Malformed {
                format: FORMAT,
                detail: "missing counts line".to_string(),
            })?
            .split_ascii_whitespace()
            .collect()
    };
    if counts.len() < 2 {
        return Err(SplatError::Malformed {
            format: FORMAT,
            detail: "counts line needs vertex and face counts".to_string(),
        });
    }
    let vertex_count = parse_count(counts[0], limits, true)?;
    let face_count = parse_count(counts[1], limits, false)?;
    debug_assert!(vertex_count as u64 <= limits.max_vertices);
    let mut vertices = Vec::with_capacity(vertex_count);
    for index in 0..vertex_count {
        let line = lines.next().ok_or_else(|| SplatError::Truncated {
            format: FORMAT,
            needed: vertex_count.saturating_sub(index) as u64,
            available: 0,
        })?;
        let tokens: Vec<&str> = line.split_ascii_whitespace().collect();
        let position = [
            parse_float(tokens.first().copied(), "vertex x")?,
            parse_float(tokens.get(1).copied(), "vertex y")?,
            parse_float(tokens.get(2).copied(), "vertex z")?,
        ];
        if !position.iter().all(|value| value.is_finite()) {
            let index_u32 = u32::try_from(index).map_err(|_| SplatError::Malformed {
                format: FORMAT,
                detail: "vertex index exceeds u32".to_string(),
            })?;
            return Err(SplatError::NonFinite { index: index_u32 });
        }
        let color = match tokens.len() {
            3 => [1.0, 1.0, 1.0, 1.0],
            6 => [
                parse_color(tokens[3])?,
                parse_color(tokens[4])?,
                parse_color(tokens[5])?,
                1.0,
            ],
            7 => [
                parse_color(tokens[3])?,
                parse_color(tokens[4])?,
                parse_color(tokens[5])?,
                parse_color(tokens[6])?,
            ],
            9 => [
                parse_color(tokens[6])?,
                parse_color(tokens[7])?,
                parse_color(tokens[8])?,
                1.0,
            ],
            10 => [
                parse_color(tokens[6])?,
                parse_color(tokens[7])?,
                parse_color(tokens[8])?,
                parse_color(tokens[9])?,
            ],
            other => {
                return Err(SplatError::Malformed {
                    format: FORMAT,
                    detail: format!("vertex line has {other} tokens"),
                });
            }
        };
        vertices.push(MeshVertex { position, color });
    }
    let mut faces = Vec::with_capacity(face_count);
    let mut face_colors = Vec::with_capacity(face_count);
    let mut any_face_color = false;
    for index in 0..face_count {
        let line = lines.next().ok_or_else(|| SplatError::Truncated {
            format: FORMAT,
            needed: face_count.saturating_sub(index) as u64,
            available: 0,
        })?;
        let tokens: Vec<&str> = line.split_ascii_whitespace().collect();
        let corner_count = parse_count(tokens.first().copied().unwrap_or_default(), limits, false)?;
        if corner_count != 3 {
            return Err(SplatError::Unsupported {
                format: FORMAT,
                detail: "only triangular faces are supported".to_string(),
            });
        }
        let mut face = [0_u32; 3];
        for (corner, target) in face.iter_mut().enumerate() {
            let text =
                tokens
                    .get(corner.saturating_add(1))
                    .ok_or_else(|| SplatError::Malformed {
                        format: FORMAT,
                        detail: "face line has fewer than three indices".to_string(),
                    })?;
            let value = text.parse::<u32>().map_err(|_| SplatError::Malformed {
                format: FORMAT,
                detail: format!("invalid face index {text:?}"),
            })?;
            *target = value;
        }
        let color = match tokens.len() {
            4 => [1.0, 1.0, 1.0, 1.0],
            7 => {
                any_face_color = true;
                [
                    parse_color(tokens[4])?,
                    parse_color(tokens[5])?,
                    parse_color(tokens[6])?,
                    1.0,
                ]
            }
            8 => {
                any_face_color = true;
                [
                    parse_color(tokens[4])?,
                    parse_color(tokens[5])?,
                    parse_color(tokens[6])?,
                    parse_color(tokens[7])?,
                ]
            }
            other => {
                return Err(SplatError::Malformed {
                    format: FORMAT,
                    detail: format!("face line has {other} tokens"),
                });
            }
        };
        faces.push(face);
        face_colors.push(color);
    }
    let count = u32::try_from(vertices.len()).map_err(|_| SplatError::Malformed {
        format: FORMAT,
        detail: "vertex count does not fit u32".to_string(),
    })?;
    for face in &faces {
        for index in face {
            if *index >= count {
                return Err(SplatError::IndexOutOfRange {
                    index: *index,
                    count,
                });
            }
        }
    }
    if !any_face_color {
        face_colors.clear();
    }
    debug_assert_eq!(vertices.len(), vertex_count);
    Ok(SplatScene::new().with_set(PrimitiveSet::Mesh(TriangleMesh {
        vertices,
        faces,
        face_colors,
    })))
}

fn parse_count(text: &str, limits: &LoadLimits, vertices: bool) -> Result<usize, SplatError> {
    let value = text.parse::<u64>().map_err(|_| SplatError::Malformed {
        format: FORMAT,
        detail: format!("invalid element count {text:?}"),
    })?;
    let limit = if vertices {
        limits.max_vertices
    } else {
        limits.max_faces
    };
    if value > limit {
        return Err(if vertices {
            SplatError::VertexBudgetExceeded {
                count: value,
                limit,
            }
        } else {
            SplatError::FaceBudgetExceeded {
                count: value,
                limit,
            }
        });
    }
    let parsed = usize::try_from(value).map_err(|_| SplatError::Malformed {
        format: FORMAT,
        detail: "count does not fit usize".to_string(),
    })?;
    debug_assert!(value <= limit);
    debug_assert!(parsed as u64 == value);
    Ok(parsed)
}

fn parse_float(text: Option<&str>, label: &str) -> Result<f32, SplatError> {
    let text = text.ok_or_else(|| SplatError::Malformed {
        format: FORMAT,
        detail: format!("missing {label}"),
    })?;
    text.parse::<f32>().map_err(|_| SplatError::Malformed {
        format: FORMAT,
        detail: format!("invalid {label} {text:?}"),
    })
}

fn parse_color(text: &str) -> Result<f32, SplatError> {
    let value = text.parse::<f32>().map_err(|_| SplatError::Malformed {
        format: FORMAT,
        detail: format!("invalid colour {text:?}"),
    })?;
    let normalized = if value > 1.0 { value / 255.0 } else { value };
    Ok(normalized.clamp(0.0, 1.0))
}
