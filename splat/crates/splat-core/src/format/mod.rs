//! Loader dispatch and format-selection helpers.

pub mod limits;
pub mod off;
pub mod ply;
#[cfg(feature = "sog")]
pub mod sog;
pub mod splat_file;
pub mod spz;

use crate::error::SplatError;
use crate::primitive::SplatScene;

pub use limits::LoadLimits;

/// The file formats understood by the shared loaders.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplatFormat {
    /// PLY: binary little-endian or ASCII, vertex-only Gaussians or a
    /// face-bearing coloured mesh.
    Ply,
    /// `.splat`: fixed 32-byte records.
    Splat,
    /// `.spz`: gzip-compressed Niantic Gaussian stream, versions 1-3 header
    /// layouts are rejected unless they are the supported version 2 layout.
    Spz,
    /// `.sog`: PlayCanvas bundled SOG archive (a ZIP holding `meta.json` plus
    /// lossless WebP property planes), versions 2 and 3. Available only when
    /// the `sog` feature is enabled.
    Sog,
    /// `.off` / COFF: text triangle mesh with optional vertex or face colour.
    Off,
}

/// Loads `bytes` as `format` under `limits`.
///
/// # Errors
///
/// Returns typed errors for oversized, truncated, malformed, or unsupported
/// input. Never panics on malformed bytes.
pub fn load_scene(
    bytes: &[u8],
    format: SplatFormat,
    limits: &LoadLimits,
) -> Result<SplatScene, SplatError> {
    limits.check_input_len(bytes.len())?;
    match format {
        SplatFormat::Ply => ply::load(bytes, limits),
        SplatFormat::Splat => splat_file::load(bytes, limits),
        SplatFormat::Spz => spz::load(bytes, limits),
        #[cfg(feature = "sog")]
        SplatFormat::Sog => sog::load(bytes, limits),
        #[cfg(not(feature = "sog"))]
        SplatFormat::Sog => Err(SplatError::Unsupported {
            format: "sog",
            detail: "built without the `sog` feature".to_string(),
        }),
        SplatFormat::Off => off::load(bytes, limits),
    }
}

/// Detects PLY, SPZ and OFF/C OFF inputs by their signatures.
///
/// `.splat` has no signature, so callers must pass [`SplatFormat::Splat`]
/// explicitly for those bytes. A ZIP archive is reported as
/// [`SplatFormat::Sog`] only when its first local header names `meta.json`;
/// other ZIPs have no SOG signature. Returns `None` when no signature matches.
#[must_use]
pub fn detect_format(bytes: &[u8]) -> Option<SplatFormat> {
    if bytes.is_empty() {
        return None;
    }
    debug_assert!(!bytes.is_empty());
    if bytes.starts_with(b"ply\n") || bytes.starts_with(b"ply\r\n") {
        return Some(SplatFormat::Ply);
    }
    if bytes.starts_with(&[0x1f, 0x8b]) {
        return Some(SplatFormat::Spz);
    }
    if bytes.starts_with(&[0x50, 0x4b, 0x03, 0x04]) && first_zip_entry_is_meta_json(bytes) {
        return Some(SplatFormat::Sog);
    }
    let trimmed = bytes
        .iter()
        .position(|byte| !byte.is_ascii_whitespace())
        .map_or(&[][..], |offset| &bytes[offset..]);
    debug_assert!(trimmed.len() <= bytes.len());
    for signature in [b"COFF".as_slice(), b"OFF".as_slice(), b"NOFF".as_slice()] {
        if trimmed.starts_with(signature) {
            return Some(SplatFormat::Off);
        }
    }
    None
}

/// Peeks at the first local file header's name without allocating.
fn first_zip_entry_is_meta_json(bytes: &[u8]) -> bool {
    let Some(length_bytes) = bytes.get(26..28) else {
        return false;
    };
    let length = usize::from(u16::from_le_bytes([length_bytes[0], length_bytes[1]]));
    let Some(end) = 30_usize.checked_add(length) else {
        return false;
    };
    bytes.get(30..end) == Some(b"meta.json".as_slice())
}
