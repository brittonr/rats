//! Encoded-frame sampling primitive for mounted motion evidence.
//!
//! Motion evidence samples one small, caller-owned clip of the browser output
//! and records a content hash of the encoded frame. It is deliberately a
//! separate tool from the accessibility runtime harness: a pixel digest can
//! never substitute for an accessibility tree, and an accessibility tree can
//! never prove a held pose. The harness supplies its own CDP call closure, so
//! this crate owns only the capture method, the bounded decode, and the digest.

use base64::Engine as _;
use serde_json::Value;
use serde_json::json;

/// Largest encoded frame accepted from the browser, in bytes.
const MAX_FRAME_BYTES: usize = 2 * 1024 * 1024;
const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// One page-coordinate clip to sample.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clip {
    /// Left edge in CSS pixels, relative to the page.
    pub x: i32,
    /// Top edge in CSS pixels, relative to the page.
    pub y: i32,
    /// Clip width in CSS pixels.
    pub width: i32,
    /// Clip height in CSS pixels.
    pub height: i32,
}

/// Captures `clip` and returns the BLAKE3 hex digest of the encoded PNG frame.
///
/// `call` is the caller's CDP transport; this crate never opens a socket. The
/// decoded frame must be a real PNG and must stay below the size bound, so a
/// missing, empty, or oversized capture is a non-passing frame rather than a
/// digest of unrelated bytes.
pub fn frame_hash<F>(clip: Clip, mut call: F) -> Result<String, String>
where
    F: FnMut(&str, Value) -> Result<Value, String>,
{
    if clip.width <= 0 || clip.height <= 0 || clip.x < 0 || clip.y < 0 {
        return Err("motion-frame.clip-invalid".to_string());
    }
    let result = call(
        "Page.captureScreenshot",
        json!({
            "format": "png",
            "fromSurface": true,
            "captureBeyondViewport": true,
            "clip": {
                "x": clip.x,
                "y": clip.y,
                "width": clip.width,
                "height": clip.height,
                "scale": 1
            }
        }),
    )?;
    let encoded = result["data"]
        .as_str()
        .ok_or_else(|| "motion-frame.data-missing".to_string())?;
    hash_encoded_frame(encoded)
}

/// Decodes and validates one base64 PNG frame, then returns its BLAKE3 digest.
pub fn hash_encoded_frame(encoded: &str) -> Result<String, String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| "motion-frame.decode-failed".to_string())?;
    if bytes.is_empty() || bytes.len() > MAX_FRAME_BYTES {
        return Err("motion-frame.size-invalid".to_string());
    }
    if !bytes.starts_with(&PNG_SIGNATURE) {
        return Err("motion-frame.not-png".to_string());
    }
    Ok(blake3::hash(&bytes).to_hex().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(bytes: &[u8]) -> String {
        base64::engine::general_purpose::STANDARD.encode(bytes)
    }

    #[test]
    fn a_png_frame_hashes_to_the_digest_of_its_decoded_bytes() {
        let bytes = b"\x89PNG\r\n\x1a\nbounded-frame-payload";
        assert_eq!(
            hash_encoded_frame(&encoded(bytes)).unwrap(),
            blake3::hash(bytes).to_hex().to_string()
        );
    }

    #[test]
    fn non_png_and_empty_frames_are_refused() {
        assert_eq!(
            hash_encoded_frame(&encoded(b"not a png")),
            Err("motion-frame.not-png".to_string())
        );
        assert_eq!(
            hash_encoded_frame(""),
            Err("motion-frame.size-invalid".to_string())
        );
    }

    #[test]
    fn invalid_base64_is_refused() {
        assert_eq!(
            hash_encoded_frame("!!!!not-base64!!!!"),
            Err("motion-frame.decode-failed".to_string())
        );
    }

    #[test]
    fn invalid_clips_do_not_reach_the_transport() {
        let mut called = false;
        let result = frame_hash(
            Clip {
                x: 0,
                y: 0,
                width: 0,
                height: 8,
            },
            |_, _| {
                called = true;
                Ok(Value::Null)
            },
        );
        assert_eq!(result, Err("motion-frame.clip-invalid".to_string()));
        assert!(!called);
    }
}
