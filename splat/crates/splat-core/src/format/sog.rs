//! PlayCanvas SOG (Spatially Ordered Gaussians) loader for bundled `.sog` ZIP archives.
//!
//! # Specification followed
//!
//! Retrieved 2026-12-07 from the PlayCanvas specification repository and its
//! reference implementation, pinned at these commits:
//!
//! - SOG **version 3** (current): `playcanvas/developer-site`,
//!   `docs/user-manual/gaussian-splatting/formats/sog.md`,
//!   <https://github.com/playcanvas/developer-site/blob/d02ff7d4befa1bae44f5969b0ad104666b0ea628/docs/user-manual/gaussian-splatting/formats/sog.md>
//! - SOG **version 2**: `playcanvas/developer-site`,
//!   `docs/user-manual/gaussian-splatting/formats/sog-v2.md`,
//!   <https://github.com/playcanvas/developer-site/blob/d02ff7d4befa1bae44f5969b0ad104666b0ea628/docs/user-manual/gaussian-splatting/formats/sog-v2.md>
//! - Reference reader: `playcanvas/splat-transform`,
//!   `src/lib/readers/read-sog.ts`,
//!   <https://github.com/playcanvas/splat-transform/blob/6a750f9a468ec3560a86a37d137d4132f6167938/src/lib/readers/read-sog.ts>
//!
//! The `playcanvas/sog` repository named by the original issue no longer
//! resolves (HTTP 404 on 2026-12-07); the format is now specified under
//! `playcanvas/developer-site` and implemented by `playcanvas/splat-transform`.
//! [`SPEC_REVISION`] records the revision string in code.
//!
//! # Supported surface
//!
//! Only the **bundled** layout (§1.3) is accepted: the caller supplies one ZIP
//! holding `meta.json` and the property planes at the archive root. The
//! multi-file directory layout needs file-system access, which this crate
//! deliberately does not have; callers with a directory can bundle it
//! themselves.
//!
//! | Attribute | Encoding implemented |
//! | --- | --- |
//! | positions | `means_l`/`means_u` 16-bit planes, per-axis `mins`/`maxs` log-domain range, `sign(n)·(exp(|n|)−1)` |
//! | scales | `scales` codebook indices, `exp(codebook[i])` to linear scale |
//! | rotations v2 | smallest-three, mode byte 252..=255, normalized |
//! | rotations v3 | 24-bit exponential map, normalized |
//! | colour | `0.5 + SH_C0 · sh0.codebook[i]`, clamped to `[0, 1]` |
//! | opacity v2 | `byte / 255` |
//! | opacity v3 | `(byte / 204)²`, clamped to `[0, 1]` (the format allows up to 1.5625) |
//! | SH degrees 1..3 | `shN` palette: label → centroid texel → codebook, channel-major `f_rest` order |
//!
//! # Refused, with a typed error
//!
//! - SOG **version 1** (`playcanvas/sogs`, no `version` field), and any
//!   version other than 2 or 3: [`SplatError::Unsupported`].
//! - `shN.bands == 4` (version 3's degree-4 palette): splat-core caps SH at
//!   degree [`crate::primitive::SH_MAX_DEGREE`] (3), so it is refused with
//!   [`SplatError::Unsupported`] rather than silently truncated.
//! - `model: "2dgs"`: splat-core stores 3D Gaussians, so 2D Gaussians are
//!   refused with [`SplatError::Unsupported`]; `"antialiased"` is training
//!   metadata and is accepted.
//! - ZIP64 archives, multi-disk archives, encrypted entries, and any
//!   compression method other than stored or deflate:
//!   [`SplatError::Unsupported`].
//! - Lossy or animated WebP planes (the spec requires lossless planes):
//!   [`SplatError::Unsupported`].
//! - Unknown `meta.json` fields, missing required fields, and values outside
//!   their documented ranges: [`SplatError::Malformed`].
//!
//! Blind data (`blind`, §3.7) and `extras`/`comments` are accepted as
//! documented but not surfaced: splat-core has no blind channels, and SOG is
//! lossy by design. `opacity.max` is validated and otherwise ignored; decoded
//! opacities are clamped into splat-core's `[0, 1]` contract.
//!
//! # Bounds
//!
//! Every allocation is charged to [`LoadLimits`] *before* it happens:
//!
//! - the encoded archive to [`LoadLimits::max_input_bytes`];
//! - the archive to at most [`MAX_ARCHIVE_ENTRIES`] entries;
//! - the sum of the central directory's declared uncompressed entry sizes to
//!   [`LoadLimits::max_decompressed_bytes`], checked before any entry is
//!   inflated (an overrun reports [`SplatError::InputTooLarge`] with that
//!   limit, matching the SPZ loader);
//! - `meta.json` to [`LoadLimits::max_header_bytes`] (it is a few kilobytes of
//!   codebooks in practice);
//! - every decoded RGBA plane to the remaining decompressed budget, and its
//!   pixel count to `min(max_decompressed_bytes / 4, MAX_PLANE_PIXELS)` where
//!   [`MAX_PLANE_PIXELS`] is the 16384×16384 WebGL2 texture ceiling;
//! - the Gaussian count to [`LoadLimits::max_primitives`].
//!
//! Nothing in this module indexes without a bounds check and no input can make
//! it panic.

use std::io::{Cursor, Read};

use flate2::Crc;
use flate2::read::DeflateDecoder;
use image_webp::WebPDecoder;
use serde_json::{Map, Value};

use super::LoadLimits;
use crate::error::SplatError;
use crate::math::{SH_C0, normalize_quaternion};
use crate::primitive::{
    Gaussian, GaussianCloud, PrimitiveSet, SH_REST_COEFFICIENTS, ShCoefficients, SplatScene,
    basis_count,
};

/// Revision of the SOG specification this loader was written against.
///
/// `playcanvas/developer-site` at commit `d02ff7d4` (2026-12-04), SOG documents
/// version 3 and version 2; retrieved 2026-12-07.
pub const SPEC_REVISION: &str =
    "playcanvas/developer-site@d02ff7d4 SOG v3+v2, retrieved 2026-12-07";

const FORMAT: &str = "sog";
const META_NAME: &str = "meta.json";
/// Hard cap on archive entries: `meta.json`, the five per-Gaussian planes, the
/// two optional SH palette planes, and any blind textures all fit inside it.
pub const MAX_ARCHIVE_ENTRIES: u64 = 64;
/// Hard cap on one decoded plane's pixel count: the WebGL2 16384×16384 texture ceiling.
pub const MAX_PLANE_PIXELS: u64 = 1 << 28;
const CODEBOOK_LEN: usize = 256;
const PALETTE_ROW_ENTRIES: usize = 64;
const MAX_NAME_BYTES: usize = 255;

const ZIP_LOCAL_HEADER: u32 = 0x0403_4b50;
const ZIP_CENTRAL_HEADER: u32 = 0x0201_4b50;
const ZIP_END_OF_DIRECTORY: u32 = 0x0605_4b50;
const ZIP_METHOD_STORED: u16 = 0;
const ZIP_METHOD_DEFLATE: u16 = 8;
const ZIP_ENCRYPTED: u16 = 0x0001;
const ZIP64_SENTINEL_16: u16 = 0xffff;
const ZIP64_SENTINEL_32: u32 = 0xffff_ffff;
const ZIP_END_BYTES: usize = 22;
const ZIP_MAX_COMMENT_BYTES: usize = 65_535;
const ZIP_LOCAL_HEADER_BYTES: usize = 30;
const ZIP_CENTRAL_HEADER_BYTES: usize = 46;

const SQRT_2: f32 = std::f32::consts::SQRT_2;
const FRAC_PI_2: f32 = std::f32::consts::FRAC_PI_2;

/// Loads one bundled `.sog` archive into a Gaussian scene.
///
/// # Errors
///
/// Returns typed errors for an oversized archive, a malformed or truncated ZIP
/// container, a `meta.json` outside the supported surface, a corrupt or lossy
/// WebP plane, a property plane too small for `meta.count`, or a Gaussian
/// count over [`LoadLimits::max_primitives`]. Never panics on malformed bytes.
pub fn load(bytes: &[u8], limits: &LoadLimits) -> Result<SplatScene, SplatError> {
    limits.check_input_len(bytes.len())?;
    debug_assert!(bytes.len() as u64 <= limits.max_input_bytes);
    let archive = Zip::parse(bytes, limits)?;
    let meta_entry = archive.entry(META_NAME)?;
    if bytes_u64(meta_entry.uncompressed_size)? > limits.max_header_bytes {
        return Err(SplatError::HeaderTooLarge {
            limit: limits.max_header_bytes,
        });
    }
    let meta_bytes = read_entry(meta_entry)?;
    let meta = Meta::parse(&meta_bytes)?;
    let count = bytes_u64(meta.count)?;
    if count > limits.max_primitives {
        return Err(SplatError::PrimitiveBudgetExceeded {
            count,
            limit: limits.max_primitives,
        });
    }
    debug_assert!(count <= limits.max_primitives);
    decode_scene(&meta, &archive, limits)
}

// ---------------------------------------------------------------------------
// Bounded ZIP reader
// ---------------------------------------------------------------------------

fn malformed(detail: impl Into<String>) -> SplatError {
    SplatError::Malformed {
        format: FORMAT,
        detail: detail.into(),
    }
}

fn unsupported(detail: impl Into<String>) -> SplatError {
    SplatError::Unsupported {
        format: FORMAT,
        detail: detail.into(),
    }
}

fn decompression(detail: String) -> SplatError {
    SplatError::Decompression { detail }
}

fn bytes_u64(value: usize) -> Result<u64, SplatError> {
    u64::try_from(value).map_err(|_| malformed("byte length exceeds u64"))
}

fn non_finite(index: usize) -> SplatError {
    match u32::try_from(index) {
        Ok(index) => SplatError::NonFinite { index },
        Err(_) => malformed("non-finite Gaussian index exceeds u32"),
    }
}

fn zip_u16(bytes: &[u8], offset: usize) -> Result<u16, SplatError> {
    let end = offset
        .checked_add(2)
        .ok_or_else(|| malformed("ZIP structure offset overflow"))?;
    let slice = bytes
        .get(offset..end)
        .ok_or_else(|| malformed("truncated ZIP structure"))?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn zip_u32(bytes: &[u8], offset: usize) -> Result<u32, SplatError> {
    let end = offset
        .checked_add(4)
        .ok_or_else(|| malformed("ZIP structure offset overflow"))?;
    let slice = bytes
        .get(offset..end)
        .ok_or_else(|| malformed("truncated ZIP structure"))?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn zip_usize(value: u32) -> Result<usize, SplatError> {
    usize::try_from(value).map_err(|_| malformed("ZIP offset does not fit this platform"))
}

/// One archive member, borrowing its compressed bytes from the input.
struct ZipEntry<'a> {
    name: &'a str,
    method: u16,
    crc32: u32,
    uncompressed_size: usize,
    data: &'a [u8],
}

/// A bounded reader for the central directory of a non-ZIP64 archive.
struct Zip<'a> {
    entries: Vec<ZipEntry<'a>>,
}

impl<'a> Zip<'a> {
    /// Parses the end record and central directory, rejecting anything outside
    /// the supported ZIP subset before any member is inflated.
    fn parse(bytes: &'a [u8], limits: &LoadLimits) -> Result<Self, SplatError> {
        let end_record = find_end_record(bytes)?;
        debug_assert!(end_record < bytes.len());
        let disk = zip_u16(bytes, end_record.saturating_add(4))?;
        let directory_disk = zip_u16(bytes, end_record.saturating_add(6))?;
        let disk_entries = zip_u16(bytes, end_record.saturating_add(8))?;
        let total_entries = zip_u16(bytes, end_record.saturating_add(10))?;
        let directory_size = zip_u32(bytes, end_record.saturating_add(12))?;
        let directory_offset = zip_u32(bytes, end_record.saturating_add(16))?;
        if disk != 0 || directory_disk != 0 {
            return Err(unsupported("multi-disk ZIP archives"));
        }
        if total_entries == ZIP64_SENTINEL_16
            || disk_entries == ZIP64_SENTINEL_16
            || directory_size == ZIP64_SENTINEL_32
            || directory_offset == ZIP64_SENTINEL_32
        {
            return Err(unsupported("ZIP64 archives"));
        }
        if total_entries != disk_entries {
            return Err(malformed("ZIP end record disagrees on its entry count"));
        }
        let entry_count = usize::from(total_entries);
        if entry_count == 0 {
            return Err(malformed("ZIP archive has no entries"));
        }
        if u64::from(total_entries) > MAX_ARCHIVE_ENTRIES {
            return Err(malformed(format!(
                "archive has {entry_count} entries, over the {MAX_ARCHIVE_ENTRIES}-entry bound"
            )));
        }
        let directory_offset = zip_usize(directory_offset)?;
        let directory_size = zip_usize(directory_size)?;
        let directory_end = directory_offset
            .checked_add(directory_size)
            .ok_or_else(|| malformed("central directory length overflow"))?;
        if directory_end > end_record {
            return Err(malformed("central directory overlaps the end record"));
        }
        let mut entries = Vec::with_capacity(entry_count);
        let mut cursor = directory_offset;
        let mut declared_total = 0_u64;
        for _ in 0..entry_count {
            let header = cursor;
            if zip_u32(bytes, header)? != ZIP_CENTRAL_HEADER {
                return Err(malformed("bad central directory signature"));
            }
            let flags = zip_u16(bytes, header.saturating_add(8))?;
            let method = zip_u16(bytes, header.saturating_add(10))?;
            let crc32 = zip_u32(bytes, header.saturating_add(16))?;
            let compressed_size = zip_usize(zip_u32(bytes, header.saturating_add(20))?)?;
            let uncompressed_size = zip_usize(zip_u32(bytes, header.saturating_add(24))?)?;
            let name_length = usize::from(zip_u16(bytes, header.saturating_add(28))?);
            let extra_length = usize::from(zip_u16(bytes, header.saturating_add(30))?);
            let comment_length = usize::from(zip_u16(bytes, header.saturating_add(32))?);
            let local_offset = zip_usize(zip_u32(bytes, header.saturating_add(42))?)?;
            if name_length == 0 || name_length > MAX_NAME_BYTES {
                return Err(malformed(
                    "ZIP entry name length falls outside 1..=255 bytes",
                ));
            }
            let name_start = header
                .checked_add(ZIP_CENTRAL_HEADER_BYTES)
                .ok_or_else(|| malformed("central directory record overflow"))?;
            let name_end = name_start
                .checked_add(name_length)
                .ok_or_else(|| malformed("central directory record overflow"))?;
            if name_end > directory_end {
                return Err(malformed("truncated central directory record"));
            }
            let name = std::str::from_utf8(&bytes[name_start..name_end])
                .map_err(|_| malformed("ZIP entry name is not UTF-8"))?;
            cursor = name_end
                .checked_add(extra_length)
                .and_then(|value| value.checked_add(comment_length))
                .ok_or_else(|| malformed("central directory record overflow"))?;
            if cursor > directory_end {
                return Err(malformed("truncated central directory record"));
            }
            if flags & ZIP_ENCRYPTED != 0 {
                return Err(unsupported(format!("encrypted ZIP entry `{name}`")));
            }
            if method != ZIP_METHOD_STORED && method != ZIP_METHOD_DEFLATE {
                return Err(unsupported(format!(
                    "ZIP compression method {method} for entry `{name}`"
                )));
            }
            validate_entry_name(name)?;
            if entries
                .iter()
                .any(|entry: &ZipEntry<'a>| entry.name == name)
            {
                return Err(malformed(format!("duplicate ZIP entry `{name}`")));
            }
            let data = local_payload(
                bytes,
                local_offset,
                directory_offset,
                name,
                name_length,
                method,
                compressed_size,
            )?;
            if method == ZIP_METHOD_STORED && compressed_size != uncompressed_size {
                return Err(malformed(format!(
                    "stored entry `{name}` declares {compressed_size} compressed but \
                     {uncompressed_size} uncompressed bytes"
                )));
            }
            declared_total = declared_total
                .checked_add(bytes_u64(uncompressed_size)?)
                .ok_or_else(|| malformed("declared uncompressed size overflow"))?;
            if declared_total > limits.max_decompressed_bytes {
                return Err(SplatError::InputTooLarge {
                    limit: limits.max_decompressed_bytes,
                    actual: declared_total,
                });
            }
            entries.push(ZipEntry {
                name,
                method,
                crc32,
                uncompressed_size,
                data,
            });
        }
        if cursor != directory_end {
            return Err(malformed(
                "central directory size does not match its records",
            ));
        }
        debug_assert_eq!(entries.len(), entry_count);
        Ok(Self { entries })
    }

    fn entry(&'a self, name: &str) -> Result<&'a ZipEntry<'a>, SplatError> {
        self.entries
            .iter()
            .find(|entry| entry.name == name)
            .ok_or_else(|| malformed(format!("archive has no `{name}` entry")))
    }
}

/// Scans backwards over the bounded comment window for the end record that
/// ends exactly at the end of the input.
fn find_end_record(bytes: &[u8]) -> Result<usize, SplatError> {
    if bytes.len() < ZIP_END_BYTES {
        return Err(malformed(
            "not a ZIP archive: shorter than the 22-byte end record",
        ));
    }
    let last = bytes.len().saturating_sub(ZIP_END_BYTES);
    let first = last.saturating_sub(ZIP_MAX_COMMENT_BYTES);
    debug_assert!(first <= last);
    for position in (first..=last).rev() {
        if zip_u32(bytes, position)? != ZIP_END_OF_DIRECTORY {
            continue;
        }
        let comment_length = usize::from(zip_u16(bytes, position.saturating_add(20))?);
        if position
            .checked_add(ZIP_END_BYTES)
            .and_then(|value| value.checked_add(comment_length))
            == Some(bytes.len())
        {
            debug_assert!(position.saturating_add(ZIP_END_BYTES) <= bytes.len());
            return Ok(position);
        }
    }
    Err(malformed(
        "not a ZIP archive: no end-of-central-directory record",
    ))
}

/// Resolves one central-directory record to its local payload slice, checking
/// that the local header agrees with the central directory.
fn local_payload<'a>(
    bytes: &'a [u8],
    local_offset: usize,
    directory_offset: usize,
    name: &str,
    name_length: usize,
    method: u16,
    compressed_size: usize,
) -> Result<&'a [u8], SplatError> {
    debug_assert!(directory_offset <= bytes.len());
    let local_end = local_offset
        .checked_add(ZIP_LOCAL_HEADER_BYTES)
        .ok_or_else(|| malformed("local header offset overflow"))?;
    if local_end > directory_offset {
        return Err(malformed(format!(
            "local header for `{name}` overlaps the central directory"
        )));
    }
    if zip_u32(bytes, local_offset)? != ZIP_LOCAL_HEADER {
        return Err(malformed(format!(
            "bad local header signature for `{name}`"
        )));
    }
    let local_flags = zip_u16(bytes, local_offset.saturating_add(6))?;
    let local_method = zip_u16(bytes, local_offset.saturating_add(8))?;
    let local_name_length = usize::from(zip_u16(bytes, local_offset.saturating_add(26))?);
    let local_extra_length = usize::from(zip_u16(bytes, local_offset.saturating_add(28))?);
    if local_flags & ZIP_ENCRYPTED != 0 {
        return Err(unsupported(format!("encrypted ZIP entry `{name}`")));
    }
    if local_method != method {
        return Err(malformed(format!(
            "entry `{name}` disagrees between local (`{local_method}`) and central (`{method}`) methods"
        )));
    }
    if local_name_length != name_length {
        return Err(malformed(format!(
            "entry `{name}` disagrees between local and central name lengths"
        )));
    }
    let local_name_end = local_end
        .checked_add(local_name_length)
        .ok_or_else(|| malformed("local header offset overflow"))?;
    if local_name_end > directory_offset {
        return Err(malformed(format!("truncated local header for `{name}`")));
    }
    if bytes[local_end..local_name_end] != *name.as_bytes() {
        return Err(malformed(format!(
            "entry `{name}` disagrees between local and central names"
        )));
    }
    let data_start = local_name_end
        .checked_add(local_extra_length)
        .ok_or_else(|| malformed("local header offset overflow"))?;
    let data_end = data_start
        .checked_add(compressed_size)
        .ok_or_else(|| malformed("entry payload length overflow"))?;
    if data_end > directory_offset {
        return Err(malformed(format!(
            "entry `{name}` payload runs into the central directory"
        )));
    }
    debug_assert_eq!(data_end.saturating_sub(data_start), compressed_size);
    Ok(&bytes[data_start..data_end])
}

fn validate_entry_name(name: &str) -> Result<(), SplatError> {
    if name.is_empty() || name.len() > MAX_NAME_BYTES {
        return Err(malformed("ZIP entry name is empty or over 255 bytes"));
    }
    if name.starts_with('/') || name.contains('\\') || name.contains('\0') {
        return Err(malformed(format!(
            "ZIP entry name `{name}` is not a plain archive path"
        )));
    }
    if name
        .split('/')
        .any(|segment| segment == "." || segment == "..")
    {
        return Err(malformed(format!(
            "ZIP entry name `{name}` contains a relative path segment"
        )));
    }
    Ok(())
}

/// Inflates one member, bounding the output by the size the central directory
/// declared and verifying the CRC-32.
fn read_entry(entry: &ZipEntry<'_>) -> Result<Vec<u8>, SplatError> {
    let declared = entry.uncompressed_size;
    debug_assert!(!entry.name.is_empty());
    let mut output = Vec::new();
    if entry.method == ZIP_METHOD_STORED {
        output.extend_from_slice(entry.data);
    } else {
        let limit = bytes_u64(declared)?
            .checked_add(1)
            .ok_or_else(|| malformed("entry size overflow"))?;
        DeflateDecoder::new(entry.data)
            .take(limit)
            .read_to_end(&mut output)
            .map_err(|error| decompression(format!("entry `{}`: {error}", entry.name)))?;
    }
    if output.len() != declared {
        return Err(malformed(format!(
            "entry `{}` inflated to {} bytes but the central directory declares {declared}",
            entry.name,
            output.len()
        )));
    }
    let mut crc = Crc::new();
    crc.update(&output);
    if crc.sum() != entry.crc32 {
        return Err(malformed(format!(
            "entry `{}` failed its CRC-32 check",
            entry.name
        )));
    }
    debug_assert_eq!(output.len(), declared);
    Ok(output)
}

// ---------------------------------------------------------------------------
// Bounded WebP property planes
// ---------------------------------------------------------------------------

/// One decoded property plane, always widened to RGBA.
///
/// The spec says planes whose table entry lists only R,G,B are written with
/// A = 255, so a three-channel plane is expanded here and the alpha byte reads
/// 255, exactly as the reference reader does.
struct Plane {
    width: usize,
    height: usize,
    rgba: Vec<u8>,
}

impl Plane {
    fn pixel(&self, index: usize) -> Option<[u8; 4]> {
        let offset = index.checked_mul(4)?;
        let end = offset.checked_add(4)?;
        let bytes = self.rgba.get(offset..end)?;
        Some([bytes[0], bytes[1], bytes[2], bytes[3]])
    }

    fn pixels(&self) -> usize {
        self.width.saturating_mul(self.height)
    }
}

/// Tracks the decompressed budget shared by the ZIP members and the decoded planes.
struct Budget {
    limit: u64,
    used: u64,
}

impl Budget {
    const fn new(limit: u64) -> Self {
        Self { limit, used: 0 }
    }

    fn charge(&mut self, bytes: u64) -> Result<(), SplatError> {
        let used = self
            .used
            .checked_add(bytes)
            .ok_or_else(|| malformed("decoded plane byte count overflow"))?;
        if used > self.limit {
            return Err(SplatError::InputTooLarge {
                limit: self.limit,
                actual: used,
            });
        }
        self.used = used;
        Ok(())
    }
}

/// Decodes one lossless WebP plane into an RGBA buffer charged to `budget`.
fn decode_plane(
    entry: &ZipEntry<'_>,
    limits: &LoadLimits,
    budget: &mut Budget,
) -> Result<Plane, SplatError> {
    let name = entry.name;
    debug_assert!(!name.is_empty());
    // The WebP file itself is a ZIP member, so inflate it first; its declared
    // size was already charged against `max_decompressed_bytes` while parsing.
    let plane_file = read_entry(entry)?;
    let mut decoder = WebPDecoder::new(Cursor::new(plane_file.as_slice()))
        .map_err(|error| decompression(format!("`{name}`: {error}")))?;
    let (width, height) = decoder.dimensions();
    if width == 0 || height == 0 {
        return Err(malformed(format!(
            "plane `{name}` has zero extent {width}x{height}"
        )));
    }
    let pixels = u64::from(width)
        .checked_mul(u64::from(height))
        .ok_or_else(|| malformed(format!("plane `{name}` pixel count overflow")))?;
    if pixels > MAX_PLANE_PIXELS {
        return Err(SplatError::PixelBudgetExceeded {
            pixels,
            limit: MAX_PLANE_PIXELS,
        });
    }
    let plane_bytes = pixels
        .checked_mul(4)
        .ok_or_else(|| malformed("decoded plane length overflow"))?;
    if plane_bytes > limits.max_decompressed_bytes {
        return Err(SplatError::InputTooLarge {
            limit: limits.max_decompressed_bytes,
            actual: plane_bytes,
        });
    }
    budget.charge(plane_bytes)?;
    if decoder.is_animated() {
        return Err(unsupported(format!("animated WebP plane `{name}`")));
    }
    if decoder.is_lossy() {
        return Err(unsupported(format!(
            "lossy WebP plane `{name}`; SOG property planes must be lossless"
        )));
    }
    let width = usize::try_from(width)
        .map_err(|_| malformed(format!("plane `{name}` is too wide for this platform")))?;
    let height = usize::try_from(height)
        .map_err(|_| malformed(format!("plane `{name}` is too tall for this platform")))?;
    let length = usize::try_from(plane_bytes)
        .map_err(|_| malformed(format!("plane `{name}` is too large for this platform")))?;
    let mut rgba = vec![0_u8; length];
    if decoder.has_alpha() {
        decoder
            .read_image(&mut rgba)
            .map_err(|error| decompression(format!("`{name}`: {error}")))?;
    } else {
        let rgb_len = pixels
            .checked_mul(3)
            .and_then(|value| usize::try_from(value).ok())
            .ok_or_else(|| malformed(format!("plane `{name}` is too large for this platform")))?;
        let mut rgb = vec![0_u8; rgb_len];
        decoder
            .read_image(&mut rgb)
            .map_err(|error| decompression(format!("`{name}`: {error}")))?;
        for (pixel, source) in rgba
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(rgb.as_chunks::<3>().0)
        {
            pixel[..3].copy_from_slice(source);
            pixel[3] = 255;
        }
    }
    debug_assert_eq!(rgba.len(), width.saturating_mul(height).saturating_mul(4));
    Ok(Plane {
        width,
        height,
        rgba,
    })
}

fn plane_pixel(plane: &Plane, index: usize, name: &str) -> Result<[u8; 4], SplatError> {
    plane
        .pixel(index)
        .ok_or_else(|| malformed(format!("plane `{name}` is smaller than meta.count")))
}

// ---------------------------------------------------------------------------
// meta.json
// ---------------------------------------------------------------------------

const META_FIELDS: &[&str] = &[
    "version", "asset", "count", "model", "means", "scales", "quats", "sh0", "opacity", "shN",
    "blind", "extras", "comments",
];

/// Typed view of `meta.json` for the versions this loader supports.
struct Meta {
    version: u32,
    count: usize,
    means_mins: [f32; 3],
    means_maxs: [f32; 3],
    means_files: [String; 2],
    scales_codebook: [f32; CODEBOOK_LEN],
    scales_file: String,
    quats_file: String,
    sh0_codebook: [f32; CODEBOOK_LEN],
    sh0_file: String,
    sh_n: Option<ShN>,
}

/// The optional higher-order SH palette, degrees 1 to 3.
struct ShN {
    count: usize,
    bands: u8,
    codebook: [f32; CODEBOOK_LEN],
    files: [String; 2],
}

impl Meta {
    fn parse(bytes: &[u8]) -> Result<Self, SplatError> {
        let value: Value = serde_json::from_slice(bytes)
            .map_err(|error| malformed(format!("meta.json is not valid JSON: {error}")))?;
        debug_assert!(!bytes.is_empty());
        let meta = expect_object(&value, META_NAME, META_FIELDS)?;
        let version = u32::try_from(integer(required(meta, "version", META_NAME)?, "version")?)
            .map_err(|_| malformed("version is out of range"))?;
        if version != 2 && version != 3 {
            return Err(unsupported(format!(
                "SOG container version {version}; versions 2 and 3 are implemented"
            )));
        }
        let count = usize::try_from(integer(required(meta, "count", META_NAME)?, "count")?)
            .map_err(|_| malformed("count is out of range for this platform"))?;
        if let Some(asset) = meta.get("asset") {
            let asset = expect_object(asset, "asset", &["generator"])?;
            if let Some(generator) = asset.get("generator") {
                string(generator, "asset.generator")?;
            }
        }
        if let Some(model) = meta.get("model") {
            match string(model, "model")? {
                "antialiased" => {}
                "2dgs" => {
                    return Err(unsupported(
                        "model \"2dgs\": splat-core stores 3D Gaussians only",
                    ));
                }
                other => return Err(malformed(format!("unknown model `{other}`"))),
            }
        }
        let means = expect_object(
            required(meta, "means", META_NAME)?,
            "means",
            &["mins", "maxs", "files"],
        )?;
        let means_mins = fixed_numbers::<3>(required(means, "mins", "means")?, "means.mins")?;
        let means_maxs = fixed_numbers::<3>(required(means, "maxs", "means")?, "means.maxs")?;
        for axis in 0..3 {
            if means_maxs[axis] < means_mins[axis] {
                return Err(malformed(format!(
                    "means.maxs[{axis}] is below means.mins[{axis}]"
                )));
            }
        }
        let means_files = files::<2>(required(means, "files", "means")?, "means.files")?;
        let scales = expect_object(
            required(meta, "scales", META_NAME)?,
            "scales",
            &["codebook", "files"],
        )?;
        let scales_codebook = codebook(required(scales, "codebook", "scales")?, "scales.codebook")?;
        let [scales_file] = files::<1>(required(scales, "files", "scales")?, "scales.files")?;
        let quats = expect_object(required(meta, "quats", META_NAME)?, "quats", &["files"])?;
        let [quats_file] = files::<1>(required(quats, "files", "quats")?, "quats.files")?;
        let sh0 = expect_object(
            required(meta, "sh0", META_NAME)?,
            "sh0",
            &["codebook", "files"],
        )?;
        let sh0_codebook = codebook(required(sh0, "codebook", "sh0")?, "sh0.codebook")?;
        let [sh0_file] = files::<1>(required(sh0, "files", "sh0")?, "sh0.files")?;
        if let Some(opacity) = meta.get("opacity") {
            if version != 3 {
                return Err(malformed("`opacity` is a version 3 field"));
            }
            let opacity = expect_object(opacity, "opacity", &["max"])?;
            let max = number(required(opacity, "max", "opacity")?, "opacity.max")?;
            if !(max > 1.0 && max <= 1.5625 + 1.0e-4) {
                return Err(malformed("opacity.max must lie in (1, 1.5625]"));
            }
        }
        let sh_n = match meta.get("shN") {
            None => None,
            Some(value) => Some(parse_sh_n(value, version)?),
        };
        if let Some(blind) = meta.get("blind") {
            if version != 3 {
                return Err(malformed("`blind` is a version 3 field"));
            }
            for item in expect_array(blind, "blind")? {
                expect_object(item, "blind entry", &["files", "fields"])?;
            }
        }
        if let Some(comments) = meta.get("comments") {
            for item in expect_array(comments, "comments")? {
                string(item, "comments entry")?;
            }
        }
        debug_assert!(version == 2 || version == 3);
        Ok(Self {
            version,
            count,
            means_mins,
            means_maxs,
            means_files,
            scales_codebook,
            scales_file,
            quats_file,
            sh0_codebook,
            sh0_file,
            sh_n,
        })
    }
}

fn parse_sh_n(value: &Value, version: u32) -> Result<ShN, SplatError> {
    debug_assert!(version == 2 || version == 3);
    let sh_n = expect_object(value, "shN", &["count", "bands", "codebook", "files"])?;
    let count = usize::try_from(integer(required(sh_n, "count", "shN")?, "shN.count")?)
        .map_err(|_| malformed("shN.count is out of range for this platform"))?;
    if count == 0 {
        return Err(malformed("shN.count must be at least 1"));
    }
    if count > 1 << 24 {
        return Err(malformed("shN.count exceeds the 2^24 palette limit"));
    }
    let bands = u8::try_from(integer(required(sh_n, "bands", "shN")?, "shN.bands")?)
        .map_err(|_| malformed("shN.bands is out of range"))?;
    let max_bands = if version == 3 { 4 } else { 3 };
    if bands == 0 || bands > max_bands {
        return Err(malformed(format!(
            "shN.bands {bands} falls outside 1..={max_bands} for SOG version {version}"
        )));
    }
    if bands == 4 {
        return Err(unsupported(
            "shN.bands 4 (SH degree 4) exceeds splat-core's degree-3 ceiling",
        ));
    }
    let codebook = codebook(required(sh_n, "codebook", "shN")?, "shN.codebook")?;
    let files = files::<2>(required(sh_n, "files", "shN")?, "shN.files")?;
    debug_assert!((1..=3).contains(&bands));
    Ok(ShN {
        count,
        bands,
        codebook,
        files,
    })
}

fn required<'a>(
    map: &'a Map<String, Value>,
    key: &str,
    what: &str,
) -> Result<&'a Value, SplatError> {
    map.get(key)
        .ok_or_else(|| malformed(format!("missing required field `{key}` in {what}")))
}

fn expect_object<'a>(
    value: &'a Value,
    what: &str,
    allowed: &[&str],
) -> Result<&'a Map<String, Value>, SplatError> {
    let Some(map) = value.as_object() else {
        return Err(malformed(format!("{what} must be a JSON object")));
    };
    for key in map.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(malformed(format!("unknown field `{key}` in {what}")));
        }
    }
    Ok(map)
}

fn expect_array<'a>(value: &'a Value, what: &str) -> Result<&'a [Value], SplatError> {
    value
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| malformed(format!("{what} must be a JSON array")))
}

fn number(value: &Value, what: &str) -> Result<f32, SplatError> {
    let Some(number) = value.as_f64() else {
        return Err(malformed(format!("{what} must be a number")));
    };
    let number = number as f32;
    if !number.is_finite() {
        return Err(malformed(format!("{what} is not finite")));
    }
    Ok(number)
}

fn integer(value: &Value, what: &str) -> Result<u64, SplatError> {
    value
        .as_u64()
        .ok_or_else(|| malformed(format!("{what} must be a non-negative integer")))
}

fn string<'a>(value: &'a Value, what: &str) -> Result<&'a str, SplatError> {
    value
        .as_str()
        .ok_or_else(|| malformed(format!("{what} must be a string")))
}

fn fixed_numbers<const N: usize>(value: &Value, what: &str) -> Result<[f32; N], SplatError> {
    let array = expect_array(value, what)?;
    if array.len() != N {
        return Err(malformed(format!("{what} must hold {N} numbers")));
    }
    let mut numbers = [0.0_f32; N];
    for (slot, item) in numbers.iter_mut().zip(array) {
        *slot = number(item, what)?;
    }
    Ok(numbers)
}

fn codebook(value: &Value, what: &str) -> Result<[f32; CODEBOOK_LEN], SplatError> {
    let array = expect_array(value, what)?;
    if array.len() != CODEBOOK_LEN {
        return Err(malformed(format!(
            "{what} must hold {CODEBOOK_LEN} numbers"
        )));
    }
    let mut codebook = [0.0_f32; CODEBOOK_LEN];
    for (slot, item) in codebook.iter_mut().zip(array) {
        *slot = number(item, what)?;
    }
    Ok(codebook)
}

fn files<const N: usize>(value: &Value, what: &str) -> Result<[String; N], SplatError> {
    let array = expect_array(value, what)?;
    if array.len() != N {
        return Err(malformed(format!("{what} must list exactly {N} file(s)")));
    }
    let mut names: [String; N] = std::array::from_fn(|_| String::new());
    for (slot, item) in names.iter_mut().zip(array) {
        *slot = entry_name(item, what)?;
    }
    Ok(names)
}

fn entry_name(value: &Value, what: &str) -> Result<String, SplatError> {
    let name = string(value, what)?;
    validate_entry_name(name)
        .map_err(|_| malformed(format!("{what} holds an unusable archive path: `{name}`")))?;
    Ok(name.to_string())
}

// ---------------------------------------------------------------------------
// Gaussian decoding
// ---------------------------------------------------------------------------

struct Planes {
    means_l: Plane,
    means_u: Plane,
    scales: Plane,
    quats: Plane,
    sh0: Plane,
}

/// The decoded SH palette planes plus their balance metadata.
struct ShPalette<'a> {
    version: u32,
    sh_n: &'a ShN,
    coefficients: usize,
    centroids: Plane,
    labels: Plane,
}

impl ShPalette<'_> {
    fn coefficients(&self, index: usize) -> Result<ShCoefficients, SplatError> {
        debug_assert!(self.coefficients <= SH_REST_COEFFICIENTS);
        let label = plane_pixel(&self.labels, index, "shN labels")?;
        let mut packed = u32::from(label[0]) | (u32::from(label[1]) << 8);
        if self.version == 3 {
            packed |= u32::from(label[2]) << 16;
        }
        let label = usize::try_from(packed)
            .map_err(|_| malformed("SH palette label does not fit this platform"))?;
        if label >= self.sh_n.count {
            return Err(malformed(format!(
                "SH palette label {label} is out of range for {} entries",
                self.sh_n.count
            )));
        }
        debug_assert!(label < self.sh_n.count);
        let row = label / PALETTE_ROW_ENTRIES;
        let column_start = (label % PALETTE_ROW_ENTRIES)
            .checked_mul(self.coefficients)
            .ok_or_else(|| malformed("SH palette column overflow"))?;
        // Gather one RGB triple per coefficient, then transpose into
        // splat-core's channel-major rest layout.
        let mut columns = [[0.0_f32; 3]; SH_REST_COEFFICIENTS];
        for (coefficient, column) in columns.iter_mut().take(self.coefficients).enumerate() {
            let pixel_index = row
                .checked_mul(self.centroids.width)
                .and_then(|base| {
                    column_start
                        .checked_add(coefficient)
                        .and_then(|at| base.checked_add(at))
                })
                .ok_or_else(|| malformed("SH palette index overflow"))?;
            let pixel = self
                .centroids
                .pixel(pixel_index)
                .ok_or_else(|| malformed("SH palette entry lies outside the centroids plane"))?;
            for (slot, channel) in column.iter_mut().zip(pixel) {
                *slot = self.sh_n.codebook[usize::from(channel)];
            }
        }
        let mut channel_major = [[0.0_f32; SH_REST_COEFFICIENTS]; 3];
        for (basis, column) in columns.iter().take(self.coefficients).enumerate() {
            for (channel, value) in column.iter().enumerate() {
                channel_major[channel][basis] = *value;
            }
        }
        ShCoefficients::from_channel_major(self.sh_n.bands, channel_major)
            .ok_or_else(|| malformed("SH palette holds values splat-core cannot represent"))
    }
}

fn decode_scene(
    meta: &Meta,
    archive: &Zip<'_>,
    limits: &LoadLimits,
) -> Result<SplatScene, SplatError> {
    let mut budget = Budget::new(limits.max_decompressed_bytes);
    let means_l = decode_plane(archive.entry(&meta.means_files[0])?, limits, &mut budget)?;
    let means_u = decode_plane(archive.entry(&meta.means_files[1])?, limits, &mut budget)?;
    let scales = decode_plane(archive.entry(&meta.scales_file)?, limits, &mut budget)?;
    let quats = decode_plane(archive.entry(&meta.quats_file)?, limits, &mut budget)?;
    let sh0 = decode_plane(archive.entry(&meta.sh0_file)?, limits, &mut budget)?;
    for plane in [&means_u, &scales, &quats, &sh0] {
        if plane.width != means_l.width || plane.height != means_l.height {
            return Err(malformed(format!(
                "property planes disagree on their extent: {}x{} versus {}x{}",
                means_l.width, means_l.height, plane.width, plane.height
            )));
        }
    }
    if meta.count > means_l.pixels() {
        return Err(malformed(format!(
            "meta.count {} exceeds the {} pixels in the property planes",
            meta.count,
            means_l.pixels()
        )));
    }
    let palette = match &meta.sh_n {
        None => None,
        Some(sh_n) => Some(decode_palette(sh_n, meta, archive, limits, &mut budget)?),
    };
    let planes = Planes {
        means_l,
        means_u,
        scales,
        quats,
        sh0,
    };
    debug_assert!(meta.count <= planes.means_l.pixels());
    let mut gaussians = GaussianCloud::new();
    gaussians
        .try_reserve_exact(meta.count)
        .map_err(|_| decompression("cannot allocate the Gaussian buffer".to_string()))?;
    for index in 0..meta.count {
        if gaussians.len() < meta.count {
            gaussians.push(decode_gaussian(index, meta, &planes, palette.as_ref())?);
        }
    }
    debug_assert_eq!(gaussians.len(), meta.count);
    Ok(SplatScene::new().with_set(PrimitiveSet::Gaussians(gaussians)))
}

fn decode_palette<'a>(
    sh_n: &'a ShN,
    meta: &Meta,
    archive: &Zip<'_>,
    limits: &LoadLimits,
    budget: &mut Budget,
) -> Result<ShPalette<'a>, SplatError> {
    let coefficients = basis_count(sh_n.bands);
    debug_assert!(coefficients <= SH_REST_COEFFICIENTS);
    let centroids = decode_plane(archive.entry(&sh_n.files[0])?, limits, budget)?;
    if centroids.width != PALETTE_ROW_ENTRIES.saturating_mul(coefficients) {
        return Err(malformed(format!(
            "shN centroids width {} does not match the {} x {coefficients} palette",
            centroids.width, PALETTE_ROW_ENTRIES
        )));
    }
    // The palette holds 64 entries per row, so the plane's height is its row count.
    let rows = centroids.height;
    let capacity = rows
        .checked_mul(PALETTE_ROW_ENTRIES)
        .ok_or_else(|| malformed("shN palette capacity overflow"))?;
    if capacity < sh_n.count {
        return Err(malformed(format!(
            "shN centroids holds {capacity} palette entries, fewer than the {} shN.count declares",
            sh_n.count
        )));
    }
    let labels = decode_plane(archive.entry(&sh_n.files[1])?, limits, budget)?;
    if labels.pixels() < meta.count {
        return Err(malformed(format!(
            "shN labels holds {} pixels, fewer than meta.count {}",
            labels.pixels(),
            meta.count
        )));
    }
    debug_assert!(labels.pixels() >= meta.count);
    Ok(ShPalette {
        version: meta.version,
        sh_n,
        coefficients,
        centroids,
        labels,
    })
}

fn decode_gaussian(
    index: usize,
    meta: &Meta,
    planes: &Planes,
    palette: Option<&ShPalette<'_>>,
) -> Result<Gaussian, SplatError> {
    debug_assert!(index < meta.count);
    let low = plane_pixel(&planes.means_l, index, "means_l")?;
    let high = plane_pixel(&planes.means_u, index, "means_u")?;
    let mut position = [0.0_f32; 3];
    for axis in 0..3 {
        let quantized = u16::from(high[axis]) << 8 | u16::from(low[axis]);
        let unit = f32::from(quantized) / 65535.0;
        let log_axis =
            meta.means_mins[axis] + (meta.means_maxs[axis] - meta.means_mins[axis]) * unit;
        position[axis] = unlog_transform(log_axis);
    }
    if !position.iter().all(|value| value.is_finite()) {
        return Err(non_finite(index));
    }
    let scale_bytes = plane_pixel(&planes.scales, index, "scales")?;
    let mut scale = [0.0_f32; 3];
    for axis in 0..3 {
        scale[axis] = meta.scales_codebook[usize::from(scale_bytes[axis])].exp();
    }
    if !scale.iter().all(|value| value.is_finite() && *value > 0.0) {
        return Err(non_finite(index));
    }
    let quat_bytes = plane_pixel(&planes.quats, index, "quats")?;
    let rotation = if meta.version == 3 {
        exp_map_quaternion(quat_bytes)
    } else {
        smallest_three_quaternion(quat_bytes)?
    };
    let base = plane_pixel(&planes.sh0, index, "sh0")?;
    let mut color = [0.0_f32; 3];
    for channel in 0..3 {
        let coefficient = meta.sh0_codebook[usize::from(base[channel])];
        color[channel] = (0.5 + SH_C0 * coefficient).clamp(0.0, 1.0);
    }
    if !color.iter().all(|value| value.is_finite()) {
        return Err(non_finite(index));
    }
    let opacity = if meta.version == 3 {
        let value = f32::from(base[3]) / 204.0;
        (value * value).clamp(0.0, 1.0)
    } else {
        f32::from(base[3]) / 255.0
    };
    let higher_sh = match palette {
        None => None,
        Some(palette) => Some(palette.coefficients(index)?),
    };
    debug_assert!((0.0..=1.0).contains(&opacity));
    Ok(Gaussian {
        position,
        scale,
        rotation,
        opacity,
        color,
        higher_sh,
    })
}

/// Inverse of the encoder's `sign(x)·ln(|x|+1)` position transform.
fn unlog_transform(value: f32) -> f32 {
    if value == 0.0 {
        0.0
    } else {
        value.signum() * (value.abs().exp() - 1.0)
    }
}

/// SOG version 2 orientation: three signed bytes in [-√2/2, √2/2] plus a mode
/// byte naming the omitted (largest-magnitude, non-negative) component.
fn smallest_three_quaternion(bytes: [u8; 4]) -> Result<[f32; 4], SplatError> {
    let mode_byte = bytes[3];
    if !(252..=255).contains(&mode_byte) {
        return Err(malformed(format!(
            "quaternion mode byte {mode_byte} falls outside 252..=255"
        )));
    }
    let mode = usize::from(mode_byte.saturating_sub(252));
    debug_assert!(mode < 4);
    let component = |byte: u8| (f32::from(byte) / 255.0 - 0.5) * 2.0 / SQRT_2;
    let kept = [
        component(bytes[0]),
        component(bytes[1]),
        component(bytes[2]),
    ];
    // Packed order is (w, x, y, z); the mode names the omitted component.
    const KEPT_SLOTS: [[usize; 3]; 4] = [[1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2]];
    let mut wxyz = [0.0_f32; 4];
    for slot in 0..3 {
        wxyz[KEPT_SLOTS[mode][slot]] = kept[slot];
    }
    let remaining = 1.0 - (kept[0] * kept[0] + kept[1] * kept[1] + kept[2] * kept[2]);
    wxyz[mode] = remaining.max(0.0).sqrt();
    let normalized = normalize_quaternion([wxyz[1], wxyz[2], wxyz[3], wxyz[0]]);
    debug_assert!(normalized.iter().all(|v| v.is_finite()));
    Ok(normalized)
}

/// SOG version 3 orientation: a 24-bit exponential map in the RGB bytes.
fn exp_map_quaternion(bytes: [u8; 4]) -> [f32; 4] {
    let component = |byte: u8| (f32::from(byte) - 128.0) / 127.0;
    let px = component(bytes[0]);
    let py = component(bytes[1]);
    let pz = component(bytes[2]);
    let radius = (px * px + py * py + pz * pz).sqrt();
    let theta = FRAC_PI_2 * radius;
    let scale = if radius > 1.0e-12 {
        theta.sin() / radius
    } else {
        FRAC_PI_2
    };
    normalize_quaternion([px * scale, py * scale, pz * scale, theta.cos()])
}
