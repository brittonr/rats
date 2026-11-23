//! Intrinsic illustration sizes survive reflow; only recent encoded images stay in memory.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::io::Cursor;

use ::image::{ImageDecoder, ImageReader, metadata::Orientation};
use folio_engine::book::Book;
use folio_engine::doc::ImageBlock;
use iced::advanced::text::Wrapping;
use iced::widget::image::Handle;
use iced::widget::{container, image, text};
use iced::{Color, Element, Length, Size};

use crate::Message;

const RECENT_IMAGES: usize = 8;
const RECENT_BYTES: usize = 24 * 1024 * 1024;
pub(super) const ALT_HEIGHT: f32 = 24.0;

#[derive(Default)]
pub(super) struct Illustrations {
    sizes: RefCell<HashMap<String, Option<Size>>>,
    recent: RefCell<Recent>,
}

#[derive(Default)]
struct Recent {
    entries: VecDeque<(String, Handle, usize)>,
    bytes: usize,
}

impl Illustrations {
    pub(super) fn size(&self, book: &Book, path: &str) -> Option<Size> {
        if let Some(size) = self.sizes.borrow().get(path) {
            return *size;
        }
        let size = book.resource(path).ok().and_then(|bytes| {
            let size = intrinsic_size(&bytes)?;
            if bytes.len() <= RECENT_BYTES {
                self.remember(path, bytes);
            }
            Some(size)
        });
        self.sizes.borrow_mut().insert(path.to_owned(), size);
        size
    }

    fn handle(&self, book: &Book, path: &str) -> Option<Handle> {
        {
            let mut recent = self.recent.borrow_mut();
            if let Some(index) = recent.entries.iter().position(|(key, _, _)| key == path) {
                let entry = recent.entries.remove(index).expect("cached image exists");
                let handle = entry.1.clone();
                recent.entries.push_front(entry);
                return Some(handle);
            }
        }
        let bytes = book.resource(path).ok()?;
        Some(self.remember(path, bytes))
    }

    fn remember(&self, path: &str, bytes: Vec<u8>) -> Handle {
        let len = bytes.len();
        let handle = Handle::from_bytes(bytes);
        if len <= RECENT_BYTES {
            let mut recent = self.recent.borrow_mut();
            while recent.entries.len() >= RECENT_IMAGES || recent.bytes + len > RECENT_BYTES {
                if let Some((_, _, evicted)) = recent.entries.pop_back() {
                    recent.bytes -= evicted;
                }
            }
            recent.bytes += len;
            recent.entries.push_front((path.to_owned(), handle.clone(), len));
        }
        handle
    }

    pub(super) fn view<'a>(
        &self,
        book: &Book,
        block: &'a ImageBlock,
        bounds: Option<Size>,
        foreground: Color,
    ) -> Element<'a, Message> {
        if let Some(bounds) = bounds
            && let Some(handle) = self.handle(book, &block.path)
        {
            return container(image(handle)
                .width(bounds.width)
                .height(bounds.height)
                .content_fit(iced::ContentFit::Contain))
                .center_x(Length::Fill).into();
        }
        let label = if block.alt.trim().is_empty() { "Illustration unavailable" } else { &block.alt };
        container(text(label).size(14).color(foreground).wrapping(Wrapping::None))
            .width(Length::Fill).center_y(ALT_HEIGHT).clip(true).into()
    }
}

fn intrinsic_size(bytes: &[u8]) -> Option<Size> {
    let mut decoder = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?.into_decoder().ok()?;
    let (mut width, mut height) = decoder.dimensions();
    // Iced applies EXIF orientation when it decodes an encoded handle.
    if matches!(decoder.orientation().ok(), Some(Orientation::Rotate90 | Orientation::Rotate270
        | Orientation::Rotate90FlipH | Orientation::Rotate270FlipH))
    {
        std::mem::swap(&mut width, &mut height);
    }
    (width > 0 && height > 0).then_some(Size::new(width as f32, height as f32))
}

pub(super) fn fit(size: Size, width: f32, height: f32) -> Size {
    let scale = (width / size.width).min(height / size.height).min(1.0);
    Size::new((size.width * scale).min(width), (size.height * scale).min(height))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::image::{ExtendedColorType, ImageEncoder, codecs::jpeg::JpegEncoder};

    #[test]
    fn rotated_photo_dimensions_match_the_iced_decoder() {
        let mut bytes = Vec::new();
        let mut jpeg = JpegEncoder::new(&mut bytes);
        // Little-endian TIFF header and a single IFD0 orientation field (6).
        jpeg.set_exif_metadata(vec![
            b'I', b'I', 42, 0, 8, 0, 0, 0, 1, 0,
            0x12, 0x01, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0,
        ]).unwrap();
        jpeg.write_image(&[0; 32 * 64 * 3], 32, 64, ExtendedColorType::Rgb8).unwrap();

        let size = intrinsic_size(&bytes).unwrap();
        let drawn = iced::advanced::graphics::image::load(&Handle::from_bytes(bytes)).unwrap();
        assert_eq!(drawn.dimensions(), (64, 32));
        assert_eq!(size, Size::new(64.0, 32.0));
    }
}
