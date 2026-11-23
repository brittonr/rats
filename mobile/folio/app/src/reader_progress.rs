//! Reading and listening tracks preview a fraction; only release seeks.

use folio_engine::book::Book;
use folio_engine::doc::Locator;
use iced::advanced::{Layout, Renderer as _, Widget, layout, renderer, widget::Tree};
use iced::{Element, Length, Rectangle, Size, Theme, mouse};

use crate::appearance::{Palette, TOUCH};
use crate::{Message, OpenBook, Spread};

const THUMB_INSET: f32 = 8.0;

/// Cumulative reading weights, independent of pagination and publisher styling.
pub(super) struct BookProgress(Vec<usize>);

impl BookProgress {
    fn new(book: &Book, spread: &Spread) -> Self {
        let mut total = 0;
        Self((0..book.spine.len()).map(|spine| {
            total += if let Some(layout) = spread.layout(spine) {
                layout.document.weight()
            } else {
                book.chapter(spine, true).map_or(0, |chapter| chapter.weight())
            };
            total
        }).collect())
    }

    fn before(&self, spine: usize) -> usize {
        if spine == 0 { 0 } else { self.0[spine - 1] }
    }

    pub(super) fn fraction(&self, spine: usize, within: usize) -> f32 {
        let total = self.0.last().copied().unwrap_or(0);
        ((self.before(spine) + within) as f32 / total.max(1) as f32).clamp(0.0, 1.0)
    }

    pub(super) fn target(&self, fraction: f32) -> Option<(usize, usize)> {
        let total = *self.0.last()?;
        if total == 0 {
            return None;
        }
        // At 100%, pick the last visible byte/block, not the start of a trailing empty chapter.
        let weight = ((f64::from(fraction) * total as f64) as usize).min(total - 1);
        let spine = self.0.partition_point(|end| *end <= weight);
        Some((spine, weight - self.before(spine)))
    }
}

impl OpenBook {
    pub(super) fn progress_index(&self) -> &BookProgress {
        self.progress.get_or_init(|| BookProgress::new(&self.book, &self.spread))
    }

    pub(super) fn progress_at(&self, anchor: Locator) -> f32 {
        let layout = self.spread.layout(anchor.spine).expect("locator is on the spread");
        self.progress_index().fraction(anchor.spine, layout.document.weight_before(anchor.position))
    }
}

#[derive(Clone, Copy)]
pub(super) enum TrackKind {
    Book,
    Chapter,
}

impl TrackKind {
    #[cfg(target_os = "android")]
    pub(super) fn id(self) -> &'static str {
        match self {
            Self::Book => "folio-book-progress",
            Self::Chapter => "folio-chapter-time",
        }
    }

    pub(super) fn preview(self, fraction: f32) -> Message {
        match self {
            Self::Book => Message::PreviewProgress(fraction),
            Self::Chapter => Message::PreviewAudioTime(fraction),
        }
    }

    pub(super) fn finish(self, fraction: f32) -> Message {
        match self {
            Self::Book => Message::FinishProgress(fraction),
            Self::Chapter => Message::FinishAudioTime(fraction),
        }
    }
}

pub(super) fn track(kind: TrackKind, value: f32, preview: Option<f32>, colors: Palette) -> Element<'static, Message> {
    let element = Element::new(Track {
        value, preview, colors,
        #[cfg(not(target_os = "android"))]
        kind,
    });
    #[cfg(target_os = "android")]
    let element = iced::widget::container(element).id(kind.id()).into();
    element
}

fn span(bounds: Rectangle) -> (f32, f32) {
    let inset = THUMB_INSET.min(bounds.width / 2.0);
    (bounds.x + inset, bounds.width - 2.0 * inset)
}

pub(super) fn track_fraction(bounds: Rectangle, x: f32) -> f32 {
    let (left, width) = span(bounds);
    ((x - left) / width.max(1.0)).clamp(0.0, 1.0)
}

struct Track {
    value: f32,
    preview: Option<f32>,
    colors: Palette,
    #[cfg(not(target_os = "android"))]
    kind: TrackKind,
}

impl Widget<Message, Theme, iced::Renderer> for Track {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(TOUCH))
    }

    fn layout(&mut self, _: &mut Tree, _: &iced::Renderer, limits: &layout::Limits) -> layout::Node {
        let size = self.size();
        layout::Node::new(limits.resolve(size.width, size.height, Size::ZERO))
    }

    #[cfg(not(target_os = "android"))]
    fn update(
        &mut self, _: &mut Tree, event: &iced::Event, layout: Layout<'_>, cursor: mouse::Cursor,
        _: &iced::Renderer, _: &mut dyn iced::advanced::Clipboard, shell: &mut iced::advanced::Shell<'_, Message>,
        _: &Rectangle,
    ) {
        use iced::{Event, window};
        let bounds = layout.bounds();
        let fraction = |x| track_fraction(bounds, x);
        let (message, preview) = match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let Some(point) = cursor.position_over(bounds) else { return };
                let value = fraction(point.x);
                (self.kind.preview(value), Some(value))
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) if self.preview.is_some() => {
                let value = fraction(position.x);
                (self.kind.preview(value), Some(value))
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if self.preview.is_some() => {
                let message = cursor.position().map_or(Message::CancelProgress, |point| {
                    self.kind.finish(fraction(point.x))
                });
                (message, None)
            }
            Event::Window(window::Event::Unfocused) | Event::Mouse(mouse::Event::CursorLeft)
                if self.preview.is_some() => (Message::CancelProgress, None),
            _ => return,
        };
        self.preview = preview;
        shell.publish(message);
        shell.capture_event();
    }

    fn draw(
        &self, _: &Tree, renderer: &mut iced::Renderer, _: &Theme, _: &renderer::Style,
        layout: Layout<'_>, _: mouse::Cursor, _: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let (left, width) = span(bounds);
        let center = bounds.y + bounds.height / 2.0;
        let filled = width * self.preview.unwrap_or(self.value);
        let radius = if self.preview.is_some() { 8.0 } else { 6.0 };
        let mut paint = |x, y, width, height, radius: f32, color| renderer.fill_quad(renderer::Quad {
            bounds: Rectangle { x, y, width, height },
            border: iced::Border { radius: radius.into(), ..iced::Border::default() },
            ..renderer::Quad::default()
        }, color);
        paint(left, center - 2.0, width, 4.0, 2.0, self.colors.line);
        paint(left, center - 2.0, filled, 4.0, 2.0, self.colors.accent);
        paint(left + filled - radius, center - radius, 2.0 * radius, 2.0 * radius, radius, self.colors.accent);
    }

    fn mouse_interaction(
        &self, _: &Tree, layout: Layout<'_>, cursor: mouse::Cursor, _: &Rectangle, _: &iced::Renderer,
    ) -> mouse::Interaction {
        if self.preview.is_some() || cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::BookProgress;

    #[test]
    fn progress_uses_reading_weight_and_skips_empty_spines() {
        let index = BookProgress(vec![0, 40, 40, 240, 240]);
        assert_eq!(index.target(0.0), Some((1, 0)));
        assert_eq!(index.target(0.125), Some((1, 30)));
        assert_eq!(index.target(0.5), Some((3, 80)));
        assert_eq!(index.target(1.0), Some((3, 199)));
        assert_eq!(index.fraction(3, 80), 0.5);
        assert_eq!(BookProgress(vec![0]).target(1.0), None);
    }
}
