//! Reading and listening tracks preview a fraction; only release seeks.
//!
//! The drag state machine is `ratcore::scrubber::Scrubber`; the track itself
//! is `iced_widgets::scrubber`. Folio maps the adapter's typed events to its
//! own preview, finish, and cancel messages and routes a commit to the page
//! and, when linked, the narration position.

use folio_engine::book::Book;
use folio_engine::doc::Locator;
use iced::Element;
use iced_widgets::scrubber::{IcedScrubberEvent, IcedScrubberStyle};
use ratcore::scrubber::Scrubber;

use crate::appearance::Palette;
use crate::{Message, OpenBook, Spread};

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

    fn message(self, event: IcedScrubberEvent) -> Message {
        match event {
            IcedScrubberEvent::Preview(fraction) => self.preview(fraction),
            IcedScrubberEvent::Release(fraction) => self.finish(fraction),
            IcedScrubberEvent::Cancel => Message::CancelProgress,
        }
    }
}

pub(super) fn track(kind: TrackKind, value: f32, scrubber: &Scrubber, colors: Palette)
    -> Element<'static, Message> {
    let element = iced_widgets::scrubber::track(
        scrubber,
        value,
        IcedScrubberStyle::new(colors.line, colors.accent),
        move |event| kind.message(event),
    );
    #[cfg(target_os = "android")]
    let element = iced::widget::container(element).id(kind.id()).into();
    element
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
