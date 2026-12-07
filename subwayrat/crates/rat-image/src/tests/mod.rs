const TEST_WIDTH: crate::TerminalCellWidth = crate::TerminalCellWidth::new(4);
const TEST_HEIGHT: crate::TerminalCellHeight = crate::TerminalCellHeight::new(2);
const RED: u8 = 255;
const OPAQUE: u8 = 255;

mod admission;
mod effects;
mod kitty_lifecycle;

fn prepare(
    data: &[u8],
    protocol: crate::ImageProtocol,
    bounds: crate::TerminalImageBounds,
    profile: &crate::TerminalImageLimits,
) -> Result<crate::PreparedTerminalImage, crate::TerminalImageError> {
    crate::prepare_terminal_image(
        crate::CheckedTerminalImageRequest {
            data,
            protocol,
            bounds,
        },
        profile,
    )
}
fn bounds() -> crate::TerminalImageBounds {
    crate::TerminalImageBounds::new(TEST_WIDTH, TEST_HEIGHT)
}
fn compact_values() -> crate::TerminalImageLimitInput {
    crate::TerminalImageLimitInput {
        max_encoded_bytes: 1_048_576,
        max_terminal_width: 16,
        max_terminal_height: 16,
        max_terminal_cells: 256,
        max_source_width: 128,
        max_source_height: 128,
        max_source_pixels: 16_384,
        max_decoded_bytes: 262_144,
        max_prepared_bytes: 1_048_576,
        max_chunks: 512,
        max_palette_colors: 64,
        max_work_units: 50_000_000,
    }
}
fn checked_limits(
    values: crate::TerminalImageLimitInput,
    protocols: &[crate::ImageProtocol],
    formats: &[crate::TerminalImageFormat],
) -> crate::TerminalImageLimits {
    crate::TerminalImageLimits::try_new(values, protocols, formats).expect("test profile valid")
}
fn all_protocols() -> &'static [crate::ImageProtocol] {
    &[
        crate::ImageProtocol::Kitty,
        crate::ImageProtocol::Iterm2,
        crate::ImageProtocol::Sixel,
        crate::ImageProtocol::None,
    ]
}
fn all_formats() -> &'static [crate::TerminalImageFormat] {
    &[
        crate::TerminalImageFormat::Png,
        crate::TerminalImageFormat::Jpeg,
        crate::TerminalImageFormat::Gif,
        crate::TerminalImageFormat::WebP,
    ]
}
fn red_png(dimensions: (u32, u32)) -> Vec<u8> {
    encoded_image(dimensions, image::ImageFormat::Png)
}
fn noisy_png(dimensions: (u32, u32)) -> Vec<u8> {
    debug_assert!(dimensions.0 > 0);
    debug_assert!(dimensions.1 > 0);
    let mut image = image::RgbaImage::new(dimensions.0, dimensions.1);
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        let first = x
            .wrapping_mul(31)
            .wrapping_add(y.wrapping_mul(17))
            .to_le_bytes()[0];
        let second = x
            .wrapping_mul(13)
            .wrapping_add(y.wrapping_mul(47))
            .to_le_bytes()[0];
        let third = x
            .wrapping_mul(73)
            .wrapping_add(y.wrapping_mul(7))
            .to_le_bytes()[0];
        *pixel = image::Rgba([first, second, third, OPAQUE]);
    }
    let mut bytes = Vec::new();
    image
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .expect("encode noisy fixture");
    bytes
}
fn encoded_image(dimensions: (u32, u32), format: image::ImageFormat) -> Vec<u8> {
    let mut rgba = image::RgbaImage::new(dimensions.0, dimensions.1);
    for pixel in rgba.pixels_mut() {
        *pixel = image::Rgba([RED, 0, 0, OPAQUE]);
    }
    let dynamic = if format == image::ImageFormat::Jpeg {
        image::DynamicImage::ImageRgb8(image::DynamicImage::ImageRgba8(rgba).to_rgb8())
    } else {
        image::DynamicImage::ImageRgba8(rgba)
    };
    let mut bytes = Vec::new();
    dynamic
        .write_to(&mut std::io::Cursor::new(&mut bytes), format)
        .expect("encode fixture");
    bytes
}

fn animated_gif() -> Vec<u8> {
    let frame_image = image::RgbaImage::from_pixel(2, 2, image::Rgba([RED, 0, 0, OPAQUE]));
    let frames = [
        image::Frame::from_parts(
            frame_image.clone(),
            0,
            0,
            image::Delay::from_numer_denom_ms(10, 1),
        ),
        image::Frame::from_parts(frame_image, 0, 0, image::Delay::from_numer_denom_ms(10, 1)),
    ];
    let mut bytes = Vec::new();
    image::codecs::gif::GifEncoder::new(&mut bytes)
        .encode_frames(frames)
        .expect("encode animated fixture");
    bytes
}

#[derive(Default)]
struct RecordingWriter {
    bytes: Vec<u8>,
    flushes: usize,
}
impl std::io::Write for RecordingWriter {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        self.bytes.extend_from_slice(buffer);
        Ok(buffer.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.flushes += 1;
        Ok(())
    }
}
struct ShortWriter {
    max: usize,
    interrupt_once: bool,
    bytes: Vec<u8>,
}
impl std::io::Write for ShortWriter {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        if self.interrupt_once {
            self.interrupt_once = false;
            return Err(std::io::Error::from(std::io::ErrorKind::Interrupted));
        }
        let count = buffer.len().min(self.max);
        self.bytes.extend_from_slice(&buffer[..count]);
        Ok(count)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
struct FlushFailWriter {
    bytes: Vec<u8>,
}
impl std::io::Write for FlushFailWriter {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        self.bytes.extend_from_slice(buffer);
        Ok(buffer.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe))
    }
}

struct FailingWriter {
    remaining: usize,
    bytes: Vec<u8>,
}
impl std::io::Write for FailingWriter {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        if self.remaining == 0 {
            return Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe));
        }
        let count = buffer.len().min(self.remaining);
        self.bytes.extend_from_slice(&buffer[..count]);
        self.remaining -= count;
        Ok(count)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
