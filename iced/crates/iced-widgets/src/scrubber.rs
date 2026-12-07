//! Iced adapter for the shared scrubber model.
//!
//! The track normalizes pointer input into [`IcedScrubberEvent`] values and
//! draws the preview fraction supplied by [`ratcore::scrubber::Scrubber`]. It
//! stores no committed value and decides no commit: the caller feeds
//! [`IcedScrubberEvent::input`] into the shared model and applies the typed
//! commit intent to every declared target.

use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer, Shell, Widget, layout, renderer};
use iced::{Color, Element, Event, Length, Rectangle, Size, Theme, mouse, window};
use ratcore::scrubber::{Scrubber, ScrubberInput};

/// Height of the scrubber's pointer target.
pub const SCRUBBER_HEIGHT: f32 = 48.0;
/// Distance kept between the track ends and the element's edges.
pub const SCRUBBER_THUMB_INSET: f32 = 8.0;

/// One pointer event produced by a scrubber track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IcedScrubberEvent {
    /// The pointer pressed or moved to this fraction.
    Preview(f32),
    /// The pointer released at this fraction.
    Release(f32),
    /// The gesture was cancelled or lost focus.
    Cancel,
}

impl IcedScrubberEvent {
    /// Converts the Iced event into the shared scrubber input.
    #[must_use]
    pub const fn input(self) -> ScrubberInput {
        match self {
            Self::Preview(fraction) => ScrubberInput::Preview(fraction),
            Self::Release(fraction) => ScrubberInput::Release(fraction),
            Self::Cancel => ScrubberInput::Cancel,
        }
    }
}

/// Colors of one scrubber track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IcedScrubberStyle {
    /// Unfilled rail color.
    pub line: Color,
    /// Filled rail and thumb color.
    pub accent: Color,
}

impl IcedScrubberStyle {
    /// Creates a scrubber style.
    #[must_use]
    pub const fn new(line: Color, accent: Color) -> Self {
        Self { line, accent }
    }
}

/// Returns the fraction at `x` within `bounds`.
///
/// The inset keeps the thumb's center inside the element at both ends.
#[must_use]
pub fn track_fraction(bounds: Rectangle, x: f32) -> f32 {
    let inset = SCRUBBER_THUMB_INSET.min(bounds.width / 2.0);
    let left = bounds.x + inset;
    let width = bounds.width - 2.0 * inset;
    ((x - left) / width.max(1.0)).clamp(0.0, 1.0)
}

/// Builds a scrubber track for the caller-owned committed fraction.
///
/// `on_event` receives every pointer event the track normalizes. The shared
/// [`Scrubber`] supplies the preview state and decides whether a release
/// commits.
pub fn track<'a, Message: Clone + 'a>(
    scrubber: &Scrubber,
    committed: f32,
    style: IcedScrubberStyle,
    on_event: impl Fn(IcedScrubberEvent) -> Message + 'a,
) -> Element<'a, Message> {
    Element::new(Track {
        value: scrubber.display(committed),
        preview: scrubber.preview(),
        style,
        on_event: Box::new(on_event),
    })
}

struct Track<'a, Message> {
    value: f32,
    preview: Option<f32>,
    style: IcedScrubberStyle,
    on_event: Box<dyn Fn(IcedScrubberEvent) -> Message + 'a>,
}

#[derive(Default)]
struct State {
    dragging: bool,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Track<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(SCRUBBER_HEIGHT))
    }

    fn layout(
        &mut self,
        _: &mut Tree,
        _: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(self.size().width, self.size().height, Size::ZERO))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &iced::Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let bounds = layout.bounds();
        let event = match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let Some(point) = cursor.position_over(bounds) else {
                    return;
                };
                state.dragging = true;
                IcedScrubberEvent::Preview(track_fraction(bounds, point.x))
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) if state.dragging => {
                IcedScrubberEvent::Preview(track_fraction(bounds, position.x))
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if state.dragging => {
                state.dragging = false;
                cursor
                    .position()
                    .map_or(IcedScrubberEvent::Cancel, |point| {
                        IcedScrubberEvent::Release(track_fraction(bounds, point.x))
                    })
            }
            Event::Window(window::Event::Unfocused) | Event::Mouse(mouse::Event::CursorLeft)
                if state.dragging =>
            {
                state.dragging = false;
                IcedScrubberEvent::Cancel
            }
            _ => return,
        };
        shell.publish((self.on_event)(event));
        shell.capture_event();
    }

    fn draw(
        &self,
        _: &Tree,
        renderer: &mut iced::Renderer,
        _: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let inset = SCRUBBER_THUMB_INSET.min(bounds.width / 2.0);
        let left = bounds.x + inset;
        let width = bounds.width - 2.0 * inset;
        let center = bounds.y + bounds.height / 2.0;
        let filled = width * self.value.clamp(0.0, 1.0);
        let radius = if self.preview.is_some() { 8.0 } else { 6.0 };
        let mut paint = |x, y, width, height, radius: f32, color| {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle {
                        x,
                        y,
                        width,
                        height,
                    },
                    border: iced::Border {
                        radius: radius.into(),
                        ..iced::Border::default()
                    },
                    ..renderer::Quad::default()
                },
                color,
            );
        };
        paint(left, center - 2.0, width, 4.0, 2.0, self.style.line);
        paint(left, center - 2.0, filled, 4.0, 2.0, self.style.accent);
        paint(
            left + filled - radius,
            center - radius,
            2.0 * radius,
            2.0 * radius,
            radius,
            self.style.accent,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &iced::Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();
        if state.dragging || cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractions_are_measured_inside_the_thumb_inset() {
        let bounds = Rectangle::new(iced::Point::new(10.0, 0.0), Size::new(220.0, 48.0));
        assert_eq!(track_fraction(bounds, 10.0), 0.0);
        assert_eq!(track_fraction(bounds, 120.0), 0.5);
        assert_eq!(track_fraction(bounds, 230.0), 1.0);
        let narrow = Rectangle::new(iced::Point::new(0.0, 0.0), Size::new(6.0, 48.0));
        assert_eq!(track_fraction(narrow, 3.0), 0.0);
    }

    #[test]
    fn events_map_to_the_shared_scrubber_inputs() {
        assert_eq!(
            IcedScrubberEvent::Preview(0.4).input(),
            ScrubberInput::Preview(0.4)
        );
        assert_eq!(
            IcedScrubberEvent::Release(0.6).input(),
            ScrubberInput::Release(0.6)
        );
        assert_eq!(IcedScrubberEvent::Cancel.input(), ScrubberInput::Cancel);
    }

    #[test]
    fn a_track_drag_commits_once_and_a_cancel_commits_nothing() {
        let mut scrubber = Scrubber::new();
        let style = IcedScrubberStyle::new(Color::BLACK, Color::WHITE);
        let _view = track(&scrubber, 0.3, style, |_| ());
        for event in [
            IcedScrubberEvent::Preview(0.3),
            IcedScrubberEvent::Preview(0.7),
            IcedScrubberEvent::Preview(0.5),
        ] {
            assert!(matches!(
                scrubber.input(event.input()),
                Some(ratcore::scrubber::ScrubberIntent::Preview { .. })
            ));
        }
        assert!(matches!(
            scrubber.input(IcedScrubberEvent::Release(0.5).input()),
            Some(ratcore::scrubber::ScrubberIntent::Commit { .. })
        ));
        assert_eq!(
            scrubber.input(IcedScrubberEvent::Release(0.5).input()),
            None
        );
        let _ = scrubber.input(IcedScrubberEvent::Preview(0.9).input());
        assert_eq!(scrubber.input(IcedScrubberEvent::Cancel.input()), None);
        assert_eq!(
            scrubber.input(IcedScrubberEvent::Release(0.9).input()),
            None
        );
    }
}
