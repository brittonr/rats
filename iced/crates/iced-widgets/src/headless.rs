//! Offscreen software rendering of Iced elements without a window or compositor.
//!
//! [`HeadlessSurface`] drives the same `UserInterface` build, update, and draw
//! loop that the native shell uses, then reads the software renderer's pixels
//! back as RGBA bytes. It needs no display server, graphics adapter, or
//! clipboard, so adapters can be tested and captured as ordinary Rust code.
//!
//! Text is rendered with the Fira Sans font that Iced embeds behind its
//! `fira-sans` feature, selected by name. A surface refuses to construct when
//! that font is not registered, instead of silently falling back to whatever
//! system font the host provides. Glyphs the embedded font lacks would still
//! fall back to system fonts, so capture fixtures use ASCII and Latin-1 text.

use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread;

use iced::advanced::clipboard;
use iced::advanced::graphics::text::font_system;
use iced::advanced::renderer::{Headless, Style};
use iced::{Color, Element, Event, Font, Pixels, Size, Theme, mouse};
use iced_runtime::user_interface::{Cache, UserInterface};

/// Family name of the font that Iced embeds behind its `fira-sans` feature.
pub const EMBEDDED_FONT_FAMILY: &str = "Fira Sans";
/// Name of the software renderer the surface requests.
pub const RENDERER_NAME: &str = "tiny-skia";
/// Default text size in logical pixels.
pub const DEFAULT_TEXT_SIZE: f32 = 16.0;
/// Largest accepted surface edge in pixels.
pub const MAX_SURFACE_EDGE: u32 = 4_096;
/// Bytes per pixel in a captured buffer.
pub const RGBA_BYTES_PER_PIXEL: usize = 4;

/// Reasons a headless surface cannot be built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadlessError {
    /// A surface edge is zero or exceeds [`MAX_SURFACE_EDGE`].
    InvalidSize,
    /// The software renderer could not be created.
    RendererUnavailable,
    /// The embedded font is not registered with the font system.
    EmbeddedFontMissing,
}

/// The font every headless text widget uses by default.
#[must_use]
pub fn embedded_font() -> Font {
    Font::with_name(EMBEDDED_FONT_FAMILY)
}

/// Returns whether the embedded font is registered with Iced's font system.
#[must_use]
pub fn embedded_font_registered() -> bool {
    let Ok(mut fonts) = font_system().write() else {
        return false;
    };
    fonts.raw().db().faces().any(|face| {
        face.families
            .iter()
            .any(|(family, _)| family == EMBEDDED_FONT_FAMILY)
    })
}

/// Pixels read back from an offscreen render, in straight RGBA order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Capture {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Capture {
    /// Width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Row-major RGBA bytes, four per pixel.
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// Returns the pixel at `(x, y)` or `None` outside the capture.
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; RGBA_BYTES_PER_PIXEL]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let offset = (usize::try_from(y).ok()? * usize::try_from(self.width).ok()?
            + usize::try_from(x).ok()?)
            * RGBA_BYTES_PER_PIXEL;
        let bytes = self.rgba.get(offset..offset + RGBA_BYTES_PER_PIXEL)?;
        Some([bytes[0], bytes[1], bytes[2], bytes[3]])
    }

    /// Returns the BLAKE3 digest of the pixel bytes as lowercase hexadecimal.
    #[must_use]
    pub fn blake3(&self) -> String {
        ratcore::interaction_replay::blake3_hex(&self.rgba)
    }
}

/// An offscreen software-rendered Iced surface of fixed size.
pub struct HeadlessSurface {
    renderer: iced::Renderer,
    size: Size<u32>,
    background: Color,
}

impl HeadlessSurface {
    /// Creates a surface of `width` by `height` pixels cleared to `background`.
    ///
    /// # Errors
    ///
    /// Returns [`HeadlessError::InvalidSize`] for a zero or oversized edge,
    /// [`HeadlessError::EmbeddedFontMissing`] when the embedded font is not
    /// registered, and [`HeadlessError::RendererUnavailable`] when the software
    /// renderer cannot be created.
    pub fn new(width: u32, height: u32, background: Color) -> Result<Self, HeadlessError> {
        if width == 0 || height == 0 || width > MAX_SURFACE_EDGE || height > MAX_SURFACE_EDGE {
            return Err(HeadlessError::InvalidSize);
        }
        if !embedded_font_registered() {
            return Err(HeadlessError::EmbeddedFontMissing);
        }
        let renderer = block_on(<iced::Renderer as Headless>::new(
            embedded_font(),
            Pixels(DEFAULT_TEXT_SIZE),
            Some(RENDERER_NAME),
        ))
        .ok_or(HeadlessError::RendererUnavailable)?;
        Ok(Self {
            renderer,
            size: Size::new(width, height),
            background,
        })
    }

    /// Surface size in pixels.
    #[must_use]
    pub const fn size(&self) -> Size<u32> {
        self.size
    }

    /// Lays out and draws `view` at the surface size, then reads the pixels back.
    ///
    /// The software renderer keeps only weak references to text paragraphs; the
    /// strong ones live in the interface's widget tree. The interface therefore
    /// stays alive until after the pixels are read, exactly as the native shell
    /// keeps it alive until presentation. Reading back first and dropping after
    /// is what makes text visible.
    pub fn render<'a, Message>(
        &mut self,
        view: impl Into<Element<'a, Message>>,
        theme: &Theme,
    ) -> Capture {
        let mut interface = self.build(view);
        interface.draw(
            &mut self.renderer,
            theme,
            &Style {
                text_color: theme.palette().text,
            },
            mouse::Cursor::Unavailable,
        );
        let rgba = self.renderer.screenshot(self.size, 1.0, self.background);
        drop(interface);
        Capture {
            width: self.size.width,
            height: self.size.height,
            rgba,
        }
    }

    /// Delivers `events` to `view` at `cursor` and returns the messages it publishes.
    pub fn dispatch<'a, Message>(
        &mut self,
        view: impl Into<Element<'a, Message>>,
        events: &[Event],
        cursor: mouse::Cursor,
    ) -> Vec<Message> {
        let mut interface = self.build(view);
        let mut messages = Vec::new();
        let _ = interface.update(
            events,
            cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        messages
    }

    fn build<'a, Message>(
        &mut self,
        view: impl Into<Element<'a, Message>>,
    ) -> UserInterface<'a, Message, Theme, iced::Renderer> {
        let bounds = Size::new(self.size.width as f32, self.size.height as f32);
        UserInterface::build(view, bounds, Cache::new(), &mut self.renderer)
    }
}

struct ThreadWaker(thread::Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// Polls `future` to completion on the current thread.
fn block_on<T>(future: impl Future<Output = T>) -> T {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut context = Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => thread::park(),
        }
    }
}

#[cfg(test)]
mod tests {
    use iced::widget::{button, column, container, text};
    use iced::{Length, Point, Theme, border};

    use super::*;

    const RED: Color = Color::from_rgb(1.0, 0.0, 0.0);
    const WHITE: Color = Color::WHITE;
    const WIDTH: u32 = 160;
    const HEIGHT: u32 = 96;

    fn surface() -> HeadlessSurface {
        HeadlessSurface::new(WIDTH, HEIGHT, WHITE).expect("headless surface")
    }

    fn red_fill() -> Element<'static, ()> {
        container(text(""))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(RED.into()),
                border: border::rounded(0),
                ..container::Style::default()
            })
            .into()
    }

    fn labelled() -> Element<'static, ()> {
        column![text("Rats Iced 0123"), text("tabs: History Search")]
            .padding(8)
            .into()
    }

    #[test]
    fn a_filled_container_reads_back_as_exact_opaque_rgba() {
        let capture = surface().render(red_fill(), &Theme::Light);

        assert_eq!((capture.width(), capture.height()), (WIDTH, HEIGHT));
        assert_eq!(
            capture.rgba().len(),
            (WIDTH * HEIGHT) as usize * RGBA_BYTES_PER_PIXEL
        );
        assert_eq!(capture.pixel(WIDTH / 2, HEIGHT / 2), Some([255, 0, 0, 255]));
        assert_eq!(capture.pixel(0, 0), Some([255, 0, 0, 255]));
        assert_eq!(capture.pixel(WIDTH, 0), None);
        assert!(
            capture
                .rgba()
                .chunks_exact(RGBA_BYTES_PER_PIXEL)
                .all(|pixel| pixel[3] == 255)
        );
    }

    #[test]
    fn repeated_renders_of_the_same_element_are_byte_identical() {
        let first = surface().render(labelled(), &Theme::Light);
        let second = surface().render(labelled(), &Theme::Light);

        assert_eq!(first, second);
        assert_eq!(first.blake3(), second.blake3());
        let background = [255, 255, 255, 255];
        let ink = first
            .rgba()
            .chunks_exact(RGBA_BYTES_PER_PIXEL)
            .filter(|pixel| **pixel != background)
            .count();
        assert!(ink > 100, "text must draw glyph pixels, found {ink}");
    }

    #[test]
    fn different_content_produces_different_bytes() {
        let first = surface().render(labelled(), &Theme::Light);
        let other: Element<'static, ()> = column![text("Another label")].padding(8).into();
        let other = surface().render(other, &Theme::Light);

        assert_ne!(first.blake3(), other.blake3());
    }

    #[test]
    fn the_embedded_font_is_registered_and_required() {
        assert!(embedded_font_registered());
        assert_eq!(embedded_font(), Font::with_name(EMBEDDED_FONT_FAMILY));
    }

    #[test]
    fn invalid_surface_sizes_are_rejected() {
        for (width, height) in [
            (0, HEIGHT),
            (WIDTH, 0),
            (MAX_SURFACE_EDGE + 1, HEIGHT),
            (WIDTH, MAX_SURFACE_EDGE + 1),
        ] {
            assert_eq!(
                HeadlessSurface::new(width, height, WHITE).err(),
                Some(HeadlessError::InvalidSize)
            );
        }
        assert!(HeadlessSurface::new(MAX_SURFACE_EDGE, 1, WHITE).is_ok());
    }

    #[test]
    fn a_pointer_press_and_release_publishes_the_button_message() {
        #[derive(Debug, Clone, PartialEq, Eq)]
        enum Message {
            Pressed,
        }
        let view = || -> Element<'static, Message> {
            button(text("Go"))
                .width(Length::Fill)
                .height(Length::Fill)
                .on_press(Message::Pressed)
                .into()
        };
        let inside = mouse::Cursor::Available(Point::new(10.0, 10.0));
        let press_release = [
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
        ];

        let published = surface().dispatch(view(), &press_release, inside);
        assert_eq!(published, vec![Message::Pressed]);

        let outside = mouse::Cursor::Available(Point::new(WIDTH as f32 + 50.0, 10.0));
        assert!(
            surface()
                .dispatch(view(), &press_release, outside)
                .is_empty()
        );
        assert!(surface().dispatch(view(), &[], inside).is_empty());
    }
}
