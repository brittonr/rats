//! Loader dispatch and format-selection helpers.

pub mod limits;
pub mod off;
pub mod ply;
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
        SplatFormat::Off => off::load(bytes, limits),
    }
}

/// Detects PLY, SPZ and OFF/C OFF inputs by their signatures.
///
/// `.splat` has no signature, so callers must pass [`SplatFormat::Splat`]
/// explicitly for those bytes. Returns `None` when no signature matches.
#[must_use]
pub fn detect_format(bytes: &[u8]) -> Option<SplatFormat> {
    if bytes.starts_with(b"ply\n") || bytes.starts_with(b"ply\r\n") {
        return Some(SplatFormat::Ply);
    }
    if bytes.starts_with(&[0x1f, 0x8b]) {
        return Some(SplatFormat::Spz);
    }
    let trimmed = bytes
        .iter()
        .position(|byte| !byte.is_ascii_whitespace())
        .map_or(&[][..], |offset| &bytes[offset..]);
    for signature in [b"COFF".as_slice(), b"OFF".as_slice(), b"NOFF".as_slice()] {
        if trimmed.starts_with(signature) {
            return Some(SplatFormat::Off);
        }
    }
    None
}
