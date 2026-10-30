//! Deterministic snapshot bytes for offscreen Iced captures.
//!
//! A [`Capture`] is raw RGBA. This module turns it into PNG bytes that depend
//! only on the pixels and the pinned `png` release, reads a PNG's size without
//! decoding it, and names the embedded font by the bytes Iced's font system
//! actually holds. Binding those facts to a checked artifact is the caller's
//! job; nothing here touches a file, a window, or the host's fonts.

use std::fmt;

use iced::advanced::graphics::text::cosmic_text::{Font, fontdb};
use iced::advanced::graphics::text::font_system;

use crate::headless::{Capture, EMBEDDED_FONT_FAMILY};

/// Bytes in the PNG file signature.
const SIGNATURE_LEN: usize = 8;
/// Signature, then the 4-byte length, 4-byte type, and 13 data bytes of `IHDR`.
const HEADER_LEN: usize = 8 + 4 + 4 + 13;
const PNG_SIGNATURE: [u8; SIGNATURE_LEN] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
const HEADER_DATA_LEN: u32 = 13;
const HEADER_TYPE: &[u8; 4] = b"IHDR";

/// The PNG encoder rejected a capture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PngEncodeError(String);

impl fmt::Display for PngEncodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "PNG encoding failed: {}", self.0)
    }
}

impl std::error::Error for PngEncodeError {}

/// Encodes a capture as an 8-bit RGBA PNG.
///
/// The encoder uses one compression level and writes only the critical chunks:
/// no timestamp, text, gamma, color-profile, or physical-size chunk. The same
/// pixels therefore always encode to the same bytes for one `png` release, and
/// a release bump that changes the bytes is visible as a changed digest rather
/// than silently absorbed.
///
/// # Errors
///
/// Returns [`PngEncodeError`] when the encoder rejects the dimensions or buffer.
pub fn encode_png(capture: &Capture) -> Result<Vec<u8>, PngEncodeError> {
    let fail = |error: png::EncodingError| PngEncodeError(error.to_string());
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, capture.width(), capture.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().map_err(fail)?;
    writer.write_image_data(capture.rgba()).map_err(fail)?;
    writer.finish().map_err(fail)?;
    Ok(bytes)
}

/// Reads the pixel size from a PNG's header chunk without decoding image data.
///
/// Returns `None` unless the bytes begin with the PNG signature followed by a
/// well-formed 13-byte `IHDR` chunk with nonzero dimensions.
#[must_use]
pub fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let header = bytes.get(..HEADER_LEN)?;
    let (signature, rest) = header.split_at(SIGNATURE_LEN);
    let (length, rest) = rest.split_at(4);
    let (kind, data) = rest.split_at(4);
    if signature != PNG_SIGNATURE || length != HEADER_DATA_LEN.to_be_bytes() || kind != HEADER_TYPE
    {
        return None;
    }
    let width = u32::from_be_bytes(data.get(..4)?.try_into().ok()?);
    let height = u32::from_be_bytes(data.get(4..8)?.try_into().ok()?);
    (width != 0 && height != 0).then_some((width, height))
}

/// Identity of the embedded font faces a capture is rendered with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontIdentity {
    /// Family name every counted face reports.
    pub family: String,
    /// BLAKE3 over the post-script name and file bytes of every registered face.
    pub blake3: String,
}

/// Returns the identity of the registered embedded font, or `None` when none is registered.
///
/// The digest covers the font bytes Iced's font system actually holds, so a
/// different font file, a different release of the same font, or a missing face
/// changes it. A family name alone cannot satisfy it.
#[must_use]
pub fn embedded_font_identity() -> Option<FontIdentity> {
    let mut fonts = font_system().write().ok()?;
    let database = fonts.raw().db();
    let mut faces = database
        .faces()
        .filter(|face| {
            face.families
                .iter()
                .any(|(family, _)| family == EMBEDDED_FONT_FAMILY)
        })
        .map(|face| (face.post_script_name.clone(), face.id))
        .collect::<Vec<_>>();
    if faces.is_empty() {
        return None;
    }
    faces.sort();
    let mut listing = String::new();
    for (name, id) in faces {
        let digest =
            database.with_face_data(id, |data, _| ratcore::interaction_replay::blake3_hex(data))?;
        listing.push_str(&name);
        listing.push(':');
        listing.push_str(&digest);
        listing.push('\n');
    }
    Some(FontIdentity {
        family: EMBEDDED_FONT_FAMILY.to_string(),
        blake3: ratcore::interaction_replay::blake3_hex(listing.as_bytes()),
    })
}

/// Returns the distinct characters of `text` that no registered embedded face has a glyph for.
///
/// A character the embedded font lacks would be drawn with whatever system font the host
/// provides, so checked bytes could differ between hosts of one target. Capture fixtures keep
/// this list empty. When the embedded font is not registered, every drawn character is
/// reported. Control characters such as line breaks are never drawn and are never reported.
#[must_use]
pub fn embedded_font_lacks(text: &str) -> Vec<char> {
    let mut wanted = text
        .chars()
        .filter(|character| !character.is_control())
        .collect::<Vec<_>>();
    wanted.sort_unstable();
    wanted.dedup();
    let Ok(mut fonts) = font_system().write() else {
        return wanted;
    };
    let database = fonts.raw().db();
    let faces = database
        .faces()
        .filter(|face| {
            face.families
                .iter()
                .any(|(family, _)| family == EMBEDDED_FONT_FAMILY)
        })
        .filter_map(|face| Font::new(database, face.id, fontdb::Weight::NORMAL))
        .collect::<Vec<_>>();
    wanted.retain(|character| {
        !faces
            .iter()
            .any(|font| font.as_swash().charmap().map(*character) != 0)
    });
    wanted
}

#[cfg(test)]
mod tests {
    use iced::widget::{column, container, text};
    use iced::{Color, Length, Theme, border};

    use super::*;
    use crate::headless::{HeadlessSurface, embedded_font_registered};

    const WIDTH: u32 = 64;
    const HEIGHT: u32 = 32;

    fn capture(label: &str) -> Capture {
        let mut surface = HeadlessSurface::new(WIDTH, HEIGHT, Color::WHITE).expect("surface");
        surface.render::<()>(
            container(column![text(label.to_string())])
                .padding(4)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(|_| container::Style {
                    border: border::rounded(0),
                    ..container::Style::default()
                }),
            &Theme::Light,
        )
    }

    fn chunk_types(png: &[u8]) -> Vec<String> {
        let mut types = Vec::new();
        let mut offset = SIGNATURE_LEN;
        while offset + 8 <= png.len() {
            let length = u32::from_be_bytes(png[offset..offset + 4].try_into().expect("length"));
            types.push(String::from_utf8_lossy(&png[offset + 4..offset + 8]).into_owned());
            offset += 12 + length as usize;
        }
        types
    }

    #[test]
    fn png_bytes_are_deterministic_and_decode_to_the_exact_pixels() {
        let original = capture("Rats 0123");
        let first = encode_png(&original).expect("encodes");
        let second = encode_png(&original).expect("encodes again");
        assert_eq!(
            first, second,
            "the same pixels always encode to the same bytes"
        );

        let mut decoder = png::Decoder::new(std::io::Cursor::new(&first))
            .read_info()
            .expect("valid PNG");
        let mut pixels = vec![0; decoder.output_buffer_size().expect("bounded size")];
        let info = decoder.next_frame(&mut pixels).expect("one frame");
        assert_eq!((info.width, info.height), (WIDTH, HEIGHT));
        assert_eq!(info.color_type, png::ColorType::Rgba);
        assert_eq!(info.bit_depth, png::BitDepth::Eight);
        assert_eq!(&pixels[..info.buffer_size()], original.rgba(), "lossless");
    }

    #[test]
    fn png_carries_only_critical_chunks() {
        let png = encode_png(&capture("Rats")).expect("encodes");
        let types = chunk_types(&png);
        assert_eq!(types.first().map(String::as_str), Some("IHDR"));
        assert_eq!(types.last().map(String::as_str), Some("IEND"));
        for kind in &types {
            assert!(
                matches!(kind.as_str(), "IHDR" | "IDAT" | "IEND"),
                "no timestamp, text, gamma, profile, or physical-size chunk: {kind}"
            );
        }
    }

    #[test]
    fn different_pixels_encode_to_different_bytes_of_the_same_size() {
        let left = encode_png(&capture("Rats A")).expect("encodes");
        let right = encode_png(&capture("Rats B")).expect("encodes");
        assert_ne!(left, right);
        assert_eq!(png_dimensions(&left), png_dimensions(&right));
        assert_eq!(png_dimensions(&left), Some((WIDTH, HEIGHT)));
    }

    #[test]
    fn dimensions_come_only_from_a_well_formed_header() {
        let valid = encode_png(&capture("Rats")).expect("encodes");
        assert_eq!(png_dimensions(&valid), Some((WIDTH, HEIGHT)));

        let mutate = |offset: usize, value: u8| {
            let mut bytes = valid.clone();
            bytes[offset] = value;
            bytes
        };
        let zero_width = {
            let mut bytes = valid.clone();
            bytes[16..20].copy_from_slice(&0u32.to_be_bytes());
            bytes
        };
        let zero_height = {
            let mut bytes = valid.clone();
            bytes[20..24].copy_from_slice(&0u32.to_be_bytes());
            bytes
        };
        let cases: [(&str, Vec<u8>); 9] = [
            ("empty", Vec::new()),
            ("shorter than the header", valid[..HEADER_LEN - 1].to_vec()),
            ("signature byte wrong", mutate(1, b'X')),
            ("header length wrong", mutate(11, 12)),
            ("header type wrong", mutate(12, b'X')),
            ("zero width", zero_width),
            ("zero height", zero_height),
            ("plain text", b"not a png at all, just text".to_vec()),
            ("signature only", PNG_SIGNATURE.to_vec()),
        ];
        for (label, bytes) in cases {
            assert_eq!(png_dimensions(&bytes), None, "{label}");
        }
    }

    #[test]
    fn glyph_coverage_reports_exactly_the_characters_the_embedded_font_lacks() {
        let _surface = HeadlessSurface::new(WIDTH, HEIGHT, Color::WHITE).expect("surface");
        let ascii = (0x20u8..0x7f).map(char::from).collect::<String>();
        assert_eq!(
            embedded_font_lacks(&ascii),
            Vec::<char>::new(),
            "printable ASCII"
        );
        assert_eq!(
            embedded_font_lacks("Open Command… · é"),
            Vec::<char>::new(),
            "the ellipsis and Latin-1 letters the fixtures use"
        );
        assert_eq!(embedded_font_lacks("ab漢b漢"), vec!['漢'], "reported once");
        assert_eq!(embedded_font_lacks(""), Vec::<char>::new());
        assert_eq!(
            embedded_font_lacks("line one\nline\ttwo\r\n"),
            Vec::<char>::new(),
            "line breaks and tabs are not drawn glyphs"
        );
    }

    #[test]
    fn the_font_identity_names_the_registered_family_and_is_stable() {
        let _surface = HeadlessSurface::new(WIDTH, HEIGHT, Color::WHITE).expect("surface");
        assert!(embedded_font_registered());
        let identity = embedded_font_identity().expect("the embedded font is registered");
        assert_eq!(identity.family, EMBEDDED_FONT_FAMILY);
        assert_eq!(identity.blake3.len(), 64);
        assert!(identity.blake3.bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert_eq!(Some(identity.clone()), embedded_font_identity());
        assert_ne!(
            identity.blake3,
            ratcore::interaction_replay::blake3_hex(b""),
            "the digest covers real font bytes"
        );
    }
}
