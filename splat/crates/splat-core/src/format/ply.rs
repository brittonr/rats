//! PLY loader for 3DGS Gaussians and coloured face-bearing meshes.
//!
//! Supports `binary_little_endian 1.0` and `ascii 1.0`. Gaussian vertex-only
//! files use the 3DGS property names (`scale_0..2`, `rot_0..3`, `opacity`,
//! `f_dc_0..2`). Mesh files use `vertex`/`face` elements with `red`, `green`,
//! `blue` vertex colours and a `vertex_indices` face list. Face colours are
//! read when present.
//!
//! Colour and transform conventions:
//! - `f_dc_*` is an SH degree-0 coefficient, converted with `0.5 + C0 * dc`.
//! - `scale_*` is a log scale, exponentiated on load.
//! - `opacity` is a logit, passed through a sigmoid.
//! - `rot_0..3` is `(w, x, y, z)` and normalized to internal `(x, y, z, w)`.

use super::LoadLimits;
use crate::error::SplatError;
use crate::math::{SH_C0, normalize_quaternion, sigmoid};
use crate::primitive::{
    Gaussian, GaussianCloud, MeshVertex, PrimitiveSet, SH_REST_COEFFICIENTS, ShCoefficients,
    SplatScene, TriangleMesh,
};

const FORMAT: &str = "ply";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlyFormat {
    Ascii,
    BinaryLittleEndian,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlyType {
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    F32,
    F64,
}

impl PlyType {
    fn parse(text: &str) -> Option<Self> {
        match text {
            "char" | "int8" => Some(Self::I8),
            "uchar" | "uint8" => Some(Self::U8),
            "short" | "int16" => Some(Self::I16),
            "ushort" | "uint16" => Some(Self::U16),
            "int" | "int32" => Some(Self::I32),
            "uint" | "uint32" => Some(Self::U32),
            "float" | "float32" => Some(Self::F32),
            "double" | "float64" => Some(Self::F64),
            _ => None,
        }
    }

    const fn size(self) -> usize {
        match self {
            Self::I8 | Self::U8 => 1,
            Self::I16 | Self::U16 => 2,
            Self::I32 | Self::U32 | Self::F32 => 4,
            Self::F64 => 8,
        }
    }

    const fn is_integer(self) -> bool {
        !matches!(self, Self::F32 | Self::F64)
    }

    const fn maximum(self) -> f64 {
        match self {
            Self::I8 => i8::MAX as f64,
            Self::U8 => u8::MAX as f64,
            Self::I16 => i16::MAX as f64,
            Self::U16 => u16::MAX as f64,
            Self::I32 => i32::MAX as f64,
            Self::U32 => u32::MAX as f64,
            Self::F32 | Self::F64 => 1.0,
        }
    }
}

struct Property {
    name: String,
    data_type: PlyType,
    list_count_type: Option<PlyType>,
}

struct Element {
    name: String,
    count: u64,
    properties: Vec<Property>,
}

struct Header {
    format: PlyFormat,
    elements: Vec<Element>,
}

fn parse_header<'a>(
    bytes: &'a [u8],
    limits: &LoadLimits,
) -> Result<(Header, &'a [u8]), SplatError> {
    let end = bytes
        .windows(10)
        .position(|window| window == b"end_header")
        .ok_or_else(|| SplatError::Malformed {
            format: FORMAT,
            detail: "missing end_header".to_string(),
        })?;
    if end as u64 > limits.max_header_bytes {
        return Err(SplatError::HeaderTooLarge {
            limit: limits.max_header_bytes,
        });
    }
    let line_end = bytes[end..]
        .iter()
        .position(|byte| *byte == b'\n')
        .map(|offset| end.saturating_add(offset).saturating_add(1))
        .ok_or_else(|| SplatError::Malformed {
            format: FORMAT,
            detail: "missing newline after end_header".to_string(),
        })?;
    debug_assert!(line_end <= bytes.len());
    let text = std::str::from_utf8(&bytes[..end]).map_err(|_| SplatError::Malformed {
        format: FORMAT,
        detail: "header is not valid UTF-8".to_string(),
    })?;
    let mut lines = text.lines();
    if lines.next().map(str::trim) != Some("ply") {
        return Err(SplatError::Malformed {
            format: FORMAT,
            detail: "missing ply magic line".to_string(),
        });
    }
    let mut format = None;
    let mut elements: Vec<Element> = Vec::with_capacity(4);
    const MAX_HEADER_ELEMENTS: usize = 64;
    for line in lines {
        let line = line.trim();
        if line.is_empty() || line.starts_with("comment") || line.starts_with("obj_info") {
            continue;
        }
        let mut parts = line.split_ascii_whitespace();
        match parts.next() {
            Some("format") => {
                let kind = parts.next().unwrap_or_default();
                let version = parts.next().unwrap_or_default();
                if version != "1.0" {
                    return Err(SplatError::Unsupported {
                        format: FORMAT,
                        detail: format!("PLY version {version}"),
                    });
                }
                format = Some(match kind {
                    "ascii" => PlyFormat::Ascii,
                    "binary_little_endian" => PlyFormat::BinaryLittleEndian,
                    other => {
                        return Err(SplatError::Unsupported {
                            format: FORMAT,
                            detail: format!("PLY body format {other}"),
                        });
                    }
                });
            }
            Some("element") => {
                if elements.len() >= MAX_HEADER_ELEMENTS {
                    return Err(SplatError::HeaderTooLarge {
                        limit: limits.max_header_bytes,
                    });
                }
                let name = parts.next().unwrap_or_default().to_string();
                let count_text = parts.next().unwrap_or_default();
                let count = count_text
                    .parse::<u64>()
                    .map_err(|_| SplatError::Malformed {
                        format: FORMAT,
                        detail: format!("element {name} has a non-numeric count"),
                    })?;
                elements.push(Element {
                    name,
                    count,
                    properties: Vec::new(),
                });
            }
            Some("property") => {
                let element = elements.last_mut().ok_or_else(|| SplatError::Malformed {
                    format: FORMAT,
                    detail: "property before any element".to_string(),
                })?;
                let first = parts.next().unwrap_or_default();
                if first == "list" {
                    let count_type =
                        PlyType::parse(parts.next().unwrap_or_default()).ok_or_else(|| {
                            SplatError::Malformed {
                                format: FORMAT,
                                detail: "unknown list count type".to_string(),
                            }
                        })?;
                    let data_type =
                        PlyType::parse(parts.next().unwrap_or_default()).ok_or_else(|| {
                            SplatError::Malformed {
                                format: FORMAT,
                                detail: "unknown list value type".to_string(),
                            }
                        })?;
                    element.properties.push(Property {
                        name: parts.next().unwrap_or_default().to_string(),
                        data_type,
                        list_count_type: Some(count_type),
                    });
                } else {
                    let data_type = PlyType::parse(first).ok_or_else(|| SplatError::Malformed {
                        format: FORMAT,
                        detail: "unknown property type".to_string(),
                    })?;
                    element.properties.push(Property {
                        name: parts.next().unwrap_or_default().to_string(),
                        data_type,
                        list_count_type: None,
                    });
                }
            }
            Some(_) => {}
            None => {}
        }
    }
    let format = format.ok_or_else(|| SplatError::Malformed {
        format: FORMAT,
        detail: "missing format line".to_string(),
    })?;
    for element in &elements {
        if element.name == "vertex" && element.count > limits.max_vertices {
            return Err(SplatError::VertexBudgetExceeded {
                count: element.count,
                limit: limits.max_vertices,
            });
        }
        if element.name == "face" && element.count > limits.max_faces {
            return Err(SplatError::FaceBudgetExceeded {
                count: element.count,
                limit: limits.max_faces,
            });
        }
        if element.name != "vertex"
            && element.name != "face"
            && element.count > limits.max_primitives
        {
            return Err(SplatError::PrimitiveBudgetExceeded {
                count: element.count,
                limit: limits.max_primitives,
            });
        }
    }
    debug_assert!(end as u64 <= limits.max_header_bytes);
    Ok((Header { format, elements }, &bytes[line_end..]))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VertexMode {
    Gaussian,
    Mesh,
}

pub(crate) fn load(bytes: &[u8], limits: &LoadLimits) -> Result<SplatScene, SplatError> {
    let (header, body) = parse_header(bytes, limits)?;
    debug_assert!(body.len() <= bytes.len());
    let vertex_properties = header
        .elements
        .iter()
        .find(|element| element.name == "vertex")
        .map(|element| &element.properties[..])
        .unwrap_or(&[]);
    let has_faces = header.elements.iter().any(|element| element.name == "face");
    let is_gaussian = [
        "x", "y", "z", "scale_0", "scale_1", "scale_2", "rot_0", "rot_1", "rot_2", "rot_3",
        "opacity",
    ]
    .iter()
    .all(|name| {
        vertex_properties
            .iter()
            .any(|property| property.name == *name)
    });
    let has_colours = ["red", "green", "blue"].iter().all(|name| {
        vertex_properties
            .iter()
            .any(|property| property.name == *name)
    });
    let mode = if is_gaussian {
        VertexMode::Gaussian
    } else if has_faces && has_colours {
        VertexMode::Mesh
    } else {
        return Err(SplatError::Unsupported {
            format: FORMAT,
            detail: "neither a 3DGS Gaussian vertex layout nor a coloured face-bearing mesh"
                .to_string(),
        });
    };
    let mut reader = Reader::new(body, header.format);
    let mut gaussians = GaussianCloud::new();
    let mut vertices = Vec::new();
    let mut faces: Vec<[u32; 3]> = Vec::new();
    let mut face_colors: Vec<[f32; 4]> = Vec::new();
    let mut any_face_color = false;
    for element in &header.elements {
        match element.name.as_str() {
            "vertex" => read_vertices(
                &mut reader,
                element,
                limits,
                mode,
                &mut gaussians,
                &mut vertices,
            )?,
            "face" => {
                let mut pending: (Vec<[f32; 4]>, Vec<[u32; 3]>) = (Vec::new(), Vec::new());
                read_faces(
                    &mut reader,
                    element,
                    limits,
                    mode,
                    &mut pending,
                    &mut any_face_color,
                )?;
                if mode == VertexMode::Mesh {
                    faces = pending.1;
                    face_colors = pending.0;
                }
            }
            _ => skip_element(&mut reader, element, limits)?,
        }
    }
    if mode == VertexMode::Gaussian {
        return Ok(SplatScene::new().with_set(PrimitiveSet::Gaussians(gaussians)));
    }
    let vertex_count = u32::try_from(vertices.len()).map_err(|_| SplatError::Malformed {
        format: FORMAT,
        detail: "vertex count does not fit u32 indices".to_string(),
    })?;
    for face in &faces {
        for index in face {
            if *index >= vertex_count {
                return Err(SplatError::IndexOutOfRange {
                    index: *index,
                    count: vertex_count,
                });
            }
        }
    }
    if !any_face_color {
        face_colors.clear();
    }
    debug_assert_eq!(usize::try_from(vertex_count), Ok(vertices.len()));
    Ok(SplatScene::new().with_set(PrimitiveSet::Mesh(TriangleMesh {
        vertices,
        faces,
        face_colors,
    })))
}

fn read_vertices(
    reader: &mut Reader<'_>,
    element: &Element,
    limits: &LoadLimits,
    mode: VertexMode,
    gaussians: &mut GaussianCloud,
    vertices: &mut Vec<MeshVertex>,
) -> Result<(), SplatError> {
    let count = usize::try_from(element.count).map_err(|_| SplatError::Malformed {
        format: FORMAT,
        detail: "vertex count does not fit usize".to_string(),
    })?;
    if count as u64 > limits.max_vertices {
        return Err(SplatError::VertexBudgetExceeded {
            count: count as u64,
            limit: limits.max_vertices,
        });
    }
    debug_assert!(count as u64 <= limits.max_vertices);
    match mode {
        VertexMode::Gaussian => gaussians.reserve(count),
        VertexMode::Mesh => vertices.reserve(count),
    }
    for index in 0..count {
        let index_u32 = u32::try_from(index).map_err(|_| SplatError::Malformed {
            format: FORMAT,
            detail: "vertex index exceeds u32".to_string(),
        })?;
        let mut x = 0.0_f64;
        let mut y = 0.0_f64;
        let mut z = 0.0_f64;
        let mut colour = [1.0_f32; 4];
        let mut scale = [0.0_f64; 3];
        let mut rotation = [0.0_f64; 4];
        let mut opacity = 0.0_f64;
        let mut dc = [None; 3];
        let mut rest: Vec<f32> = Vec::with_capacity(SH_REST_COEFFICIENTS.saturating_mul(3));
        for property in &element.properties {
            if property.list_count_type.is_some() {
                return Err(SplatError::Unsupported {
                    format: FORMAT,
                    detail: "list property in the vertex element".to_string(),
                });
            }
            let value = reader.read_scalar(property.data_type, FORMAT)?;
            match property.name.as_str() {
                "x" => x = value,
                "y" => y = value,
                "z" => z = value,
                "red" => colour[0] = colour_component(value, property.data_type),
                "green" => colour[1] = colour_component(value, property.data_type),
                "blue" => colour[2] = colour_component(value, property.data_type),
                "alpha" => colour[3] = colour_component(value, property.data_type),
                "scale_0" => scale[0] = value,
                "scale_1" => scale[1] = value,
                "scale_2" => scale[2] = value,
                "rot_0" => rotation[0] = value,
                "rot_1" => rotation[1] = value,
                "rot_2" => rotation[2] = value,
                "rot_3" => rotation[3] = value,
                "opacity" => opacity = value,
                "f_dc_0" => dc[0] = Some(value),
                "f_dc_1" => dc[1] = Some(value),
                "f_dc_2" => dc[2] = Some(value),
                other => {
                    if let Some(suffix) = other.strip_prefix("f_rest_") {
                        let property_index =
                            suffix.parse::<usize>().map_err(|_| SplatError::Malformed {
                                format: FORMAT,
                                detail: format!("non-numeric SH property {other}"),
                            })?;
                        if property_index != rest.len() {
                            return Err(SplatError::Malformed {
                                format: FORMAT,
                                detail: format!(
                                    "SH property {other} out of order; expected f_rest_{}",
                                    rest.len()
                                ),
                            });
                        }
                        if rest.len() >= SH_REST_COEFFICIENTS.saturating_mul(3) {
                            return Err(SplatError::Unsupported {
                                format: FORMAT,
                                detail: format!(
                                    "f_rest exceeds {} values",
                                    SH_REST_COEFFICIENTS.saturating_mul(3)
                                ),
                            });
                        }
                        rest.push(value as f32);
                    }
                }
            }
        }
        let position = [x as f32, y as f32, z as f32];
        if !position.iter().all(|value| value.is_finite()) {
            return Err(SplatError::NonFinite { index: index_u32 });
        }
        match mode {
            VertexMode::Gaussian => {
                let linear_scale = [
                    scale[0].exp() as f32,
                    scale[1].exp() as f32,
                    scale[2].exp() as f32,
                ];
                if !linear_scale
                    .iter()
                    .all(|value| value.is_finite() && *value > 0.0)
                {
                    return Err(SplatError::NonFinite { index: index_u32 });
                }
                let colour = match (dc[0], dc[1], dc[2]) {
                    (Some(red), Some(green), Some(blue)) => [
                        (0.5 + SH_C0 * red as f32).clamp(0.0, 1.0),
                        (0.5 + SH_C0 * green as f32).clamp(0.0, 1.0),
                        (0.5 + SH_C0 * blue as f32).clamp(0.0, 1.0),
                    ],
                    _ => [colour[0], colour[1], colour[2]],
                };
                let rotation = normalize_quaternion([
                    rotation[1] as f32,
                    rotation[2] as f32,
                    rotation[3] as f32,
                    rotation[0] as f32,
                ]);
                let higher_sh = decode_rest_sh(&rest, index_u32)?;
                gaussians.push(Gaussian {
                    position,
                    scale: linear_scale,
                    rotation,
                    opacity: sigmoid(opacity as f32),
                    color: colour,
                    higher_sh,
                });
            }
            VertexMode::Mesh => {
                vertices.push(MeshVertex {
                    position,
                    color: colour,
                });
            }
        }
    }
    debug_assert!(gaussians.len() >= count || vertices.len() >= count);
    Ok(())
}

/// Decodes 3DGS `f_rest_*` values, which are channel-major and may hold
/// degrees 1 (9 values), 2 (24) or 3 (45).
fn decode_rest_sh(values: &[f32], index: u32) -> Result<Option<ShCoefficients>, SplatError> {
    let (degree, per_channel) = match values.len() {
        0 => return Ok(None),
        9 => (1, 3),
        24 => (2, 8),
        45 => (3, 15),
        other => {
            return Err(SplatError::Unsupported {
                format: FORMAT,
                detail: format!("f_rest carries {other} values; expected 9, 24 or 45"),
            });
        }
    };
    debug_assert!(per_channel <= SH_REST_COEFFICIENTS);
    debug_assert_eq!(values.len(), per_channel.saturating_mul(3));
    let mut channel_major = [[0.0_f32; SH_REST_COEFFICIENTS]; 3];
    for (channel, channel_row) in channel_major.iter_mut().enumerate() {
        for (basis, slot_val) in channel_row.iter_mut().take(per_channel).enumerate() {
            let slot = channel.saturating_mul(per_channel).saturating_add(basis);
            *slot_val = values[slot];
        }
    }
    ShCoefficients::from_channel_major(degree, channel_major)
        .map(Some)
        .ok_or(SplatError::NonFinite { index })
}

fn read_faces(
    reader: &mut Reader<'_>,
    element: &Element,
    limits: &LoadLimits,
    mode: VertexMode,
    pending: &mut (Vec<[f32; 4]>, Vec<[u32; 3]>),
    any_face_color: &mut bool,
) -> Result<(), SplatError> {
    let count = usize::try_from(element.count).map_err(|_| SplatError::Malformed {
        format: FORMAT,
        detail: "face count does not fit usize".to_string(),
    })?;
    if count as u64 > limits.max_faces {
        return Err(SplatError::FaceBudgetExceeded {
            count: count as u64,
            limit: limits.max_faces,
        });
    }
    debug_assert!(count as u64 <= limits.max_faces);
    if mode == VertexMode::Mesh {
        pending.0.reserve(count);
        pending.1.reserve(count);
    }
    for _ in 0..count {
        let mut indices = [0_u32; 3];
        let mut found = false;
        let mut face_color = [1.0_f32; 4];
        for property in &element.properties {
            if let Some(count_type) = property.list_count_type {
                let list_length = reader.read_list_count(count_type, FORMAT)?;
                if list_length > limits.max_faces {
                    return Err(SplatError::FaceBudgetExceeded {
                        count: list_length,
                        limit: limits.max_faces,
                    });
                }
                if property.name == "vertex_indices" || property.name == "vertex_index" {
                    if list_length != 3 {
                        return Err(SplatError::Unsupported {
                            format: FORMAT,
                            detail: "only triangular faces are supported".to_string(),
                        });
                    }
                    for index in &mut indices {
                        *index = reader.read_index(property.data_type, FORMAT)?;
                    }
                    found = true;
                } else {
                    for _ in 0..list_length {
                        let _ = reader.read_scalar(property.data_type, FORMAT)?;
                    }
                }
            } else {
                let value = reader.read_scalar(property.data_type, FORMAT)?;
                match property.name.as_str() {
                    "red" => face_color[0] = colour_component(value, property.data_type),
                    "green" => face_color[1] = colour_component(value, property.data_type),
                    "blue" => face_color[2] = colour_component(value, property.data_type),
                    "alpha" => face_color[3] = colour_component(value, property.data_type),
                    _ => {}
                }
            }
        }
        if !found {
            return Err(SplatError::Malformed {
                format: FORMAT,
                detail: "face element has no triangular index list".to_string(),
            });
        }
        if mode == VertexMode::Mesh {
            if element
                .properties
                .iter()
                .any(|property| matches!(property.name.as_str(), "red" | "green" | "blue"))
            {
                *any_face_color = true;
            }
            pending.0.push(face_color);
            pending.1.push(indices);
        }
    }
    debug_assert_eq!(pending.0.len(), pending.1.len());
    Ok(())
}

fn skip_element(
    reader: &mut Reader<'_>,
    element: &Element,
    limits: &LoadLimits,
) -> Result<(), SplatError> {
    let count = usize::try_from(element.count).map_err(|_| SplatError::Malformed {
        format: FORMAT,
        detail: "element count does not fit usize".to_string(),
    })?;
    if count as u64 > limits.max_primitives {
        return Err(SplatError::PrimitiveBudgetExceeded {
            count: count as u64,
            limit: limits.max_primitives,
        });
    }
    debug_assert!(count as u64 <= limits.max_primitives);
    for _ in 0..count {
        for property in &element.properties {
            if let Some(count_type) = property.list_count_type {
                let list_length = reader.read_list_count(count_type, FORMAT)?;
                if list_length > limits.max_faces {
                    return Err(SplatError::FaceBudgetExceeded {
                        count: list_length,
                        limit: limits.max_faces,
                    });
                }
                for _ in 0..list_length {
                    let _ = reader.read_scalar(property.data_type, FORMAT)?;
                }
            } else {
                let _ = reader.read_scalar(property.data_type, FORMAT)?;
            }
        }
    }
    debug_assert_eq!(count as u64, element.count);
    Ok(())
}

fn colour_component(value: f64, data_type: PlyType) -> f32 {
    let normalized = if data_type.is_integer() {
        value / data_type.maximum()
    } else if value > 1.0 {
        value / 255.0
    } else {
        value
    };
    (normalized as f32).clamp(0.0, 1.0)
}

enum Reader<'a> {
    Binary {
        data: &'a [u8],
        offset: usize,
    },
    Ascii {
        tokens: std::str::SplitAsciiWhitespace<'a>,
    },
}

impl<'a> Reader<'a> {
    fn new(body: &'a [u8], format: PlyFormat) -> Self {
        match format {
            PlyFormat::BinaryLittleEndian => Self::Binary {
                data: body,
                offset: 0,
            },
            PlyFormat::Ascii => {
                let text = std::str::from_utf8(body).unwrap_or_default();
                Self::Ascii {
                    tokens: text.split_ascii_whitespace(),
                }
            }
        }
    }

    fn read_scalar(&mut self, data_type: PlyType, format: &'static str) -> Result<f64, SplatError> {
        match self {
            Self::Ascii { tokens } => {
                let token = tokens.next().ok_or(SplatError::Truncated {
                    format,
                    needed: 1,
                    available: 0,
                })?;
                token.parse::<f64>().map_err(|_| SplatError::Malformed {
                    format,
                    detail: format!("non-numeric token {token:?}"),
                })
            }
            Self::Binary { data, offset } => {
                let size = data_type.size();
                let end = offset.checked_add(size).ok_or(SplatError::Truncated {
                    format,
                    needed: u64::MAX,
                    available: data.len() as u64,
                })?;
                if end > data.len() {
                    return Err(SplatError::Truncated {
                        format,
                        needed: end as u64,
                        available: data.len() as u64,
                    });
                }
                let bytes = &data[*offset..end];
                *offset = end;
                Ok(match data_type {
                    PlyType::I8 => f64::from(i8::from_le_bytes([bytes[0]])),
                    PlyType::U8 => f64::from(bytes[0]),
                    PlyType::I16 => f64::from(i16::from_le_bytes([bytes[0], bytes[1]])),
                    PlyType::U16 => f64::from(u16::from_le_bytes([bytes[0], bytes[1]])),
                    PlyType::I32 => {
                        f64::from(i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
                    }
                    PlyType::U32 => {
                        f64::from(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
                    }
                    PlyType::F32 => {
                        f64::from(f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
                    }
                    PlyType::F64 => f64::from_le_bytes([
                        bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6],
                        bytes[7],
                    ]),
                })
            }
        }
    }

    fn read_list_count(
        &mut self,
        data_type: PlyType,
        format: &'static str,
    ) -> Result<u64, SplatError> {
        let value = self.read_scalar(data_type, format)?;
        if !value.is_finite() || value < 0.0 || value.fract() != 0.0 {
            return Err(SplatError::Malformed {
                format,
                detail: "non-integer list length".to_string(),
            });
        }
        Ok(value as u64)
    }

    fn read_index(&mut self, data_type: PlyType, format: &'static str) -> Result<u32, SplatError> {
        let value = self.read_scalar(data_type, format)?;
        if !value.is_finite() || value < 0.0 || value.fract() != 0.0 || value > f64::from(u32::MAX)
        {
            return Err(SplatError::Malformed {
                format,
                detail: "invalid vertex index".to_string(),
            });
        }
        Ok(value as u32)
    }
}
