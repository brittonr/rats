//! Iced adapter for [`ratcore::timeline_strip::TimelineStrip`].
//!
//! Draws a high-density multi-series event strip (sparkline / belief weather
//! markers) where each discrete slot displays stacked colored bars proportional
//! to its event counts per [`MarkerTone`], highlights the selected slot cursor,
//! and emits [`IcedTimelineEvent::Select`] on pointer press.

use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer, Shell, Widget, layout, renderer};
use iced::{Border, Color, Element, Event, Length, Rectangle, Size, Theme, mouse};
use ratcore::timeline_strip::{MarkerTone, TimelineSlot, TimelineStrip};

/// Default height of the annotated event strip.
pub const TIMELINE_STRIP_HEIGHT: f32 = 44.0;

/// Events emitted by [`strip`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcedTimelineEvent {
    /// The user clicked the slot at this index.
    Select(usize),
}

/// Colors used to draw [`strip`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimelineStripStyle {
    /// Background fill behind the timeline slots.
    pub background: Color,
    /// Baseline rail color.
    pub rail: Color,
    /// Highlight band behind the selected slot.
    pub selected_bg: Color,
    /// Cursor vertical hairline color.
    pub cursor: Color,
    /// Color for [`MarkerTone::Neutral`].
    pub neutral: Color,
    /// Color for [`MarkerTone::Accent`].
    pub accent: Color,
    /// Color for [`MarkerTone::Positive`].
    pub positive: Color,
    /// Color for [`MarkerTone::Warning`].
    pub warning: Color,
    /// Color for [`MarkerTone::Danger`].
    pub danger: Color,
}

impl TimelineStripStyle {
    /// Derives a theme-adaptive [`TimelineStripStyle`] from an Iced [`Theme`].
    #[must_use]
    pub fn from_theme(theme: &Theme) -> Self {
        let ext = theme.extended_palette();
        let text_base = ext.background.base.text;
        let accent = ext.primary.base.color;
        Self {
            background: ext.background.weak.color,
            rail: Color {
                a: if ext.is_dark { 0.24 } else { 0.18 },
                ..text_base
            },
            selected_bg: Color { a: 0.18, ..accent },
            cursor: accent,
            neutral: Color {
                a: 0.55,
                ..text_base
            },
            accent,
            positive: ext.success.base.color,
            warning: ext.warning.base.color,
            danger: ext.danger.base.color,
        }
    }

    /// Resolves the color for a [`MarkerTone`].
    #[must_use]
    pub const fn tone_color(self, tone: MarkerTone) -> Color {
        match tone {
            MarkerTone::Neutral => self.neutral,
            MarkerTone::Accent => self.accent,
            MarkerTone::Positive => self.positive,
            MarkerTone::Warning => self.warning,
            MarkerTone::Danger => self.danger,
        }
    }
}

/// Renders an interactive annotated timeline strip for `model` using explicit
/// colors.
///
/// `model` is borrowed only for the duration of this call, so callers may
/// construct temporary [`TimelineStrip`] values inside `view()`.
pub fn strip<'a, Message: Clone + 'a>(
    model: &TimelineStrip,
    style: TimelineStripStyle,
    on_event: impl Fn(IcedTimelineEvent) -> Message + 'a,
) -> Element<'a, Message> {
    Element::new(StripWidget {
        slots: model.slots().to_vec(),
        selected: model.selected_index(),
        max_events: model.max_slot_events(),
        style: Some(style),
        on_event: Box::new(on_event),
    })
}

/// Renders an interactive annotated timeline strip whose colors adapt
/// automatically to the active Iced [`Theme`] (dark or light).
pub fn strip_themed<'a, Message: Clone + 'a>(
    model: &TimelineStrip,
    on_event: impl Fn(IcedTimelineEvent) -> Message + 'a,
) -> Element<'a, Message> {
    Element::new(StripWidget {
        slots: model.slots().to_vec(),
        selected: model.selected_index(),
        max_events: model.max_slot_events(),
        style: None,
        on_event: Box::new(on_event),
    })
}

struct StripWidget<'a, Message> {
    slots: Vec<TimelineSlot>,
    selected: Option<usize>,
    max_events: u32,
    style: Option<TimelineStripStyle>,
    on_event: Box<dyn Fn(IcedTimelineEvent) -> Message + 'a>,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for StripWidget<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::stateless()
    }

    fn state(&self) -> tree::State {
        tree::State::None
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(TIMELINE_STRIP_HEIGHT))
    }

    fn layout(
        &mut self,
        _: &mut Tree,
        _: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(self.size().width, self.size().height, Size::ZERO))
    }

    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    fn update(
        &mut self,
        _: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &iced::Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) {
        if self.slots.is_empty() {
            return;
        }
        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event {
            let bounds = layout.bounds();
            if let Some(pos) = cursor.position_in(bounds) {
                let fraction = (pos.x / bounds.width.max(1.0)).clamp(0.0, 0.999_999);
                let idx = ((fraction * (self.slots.len() as f32)).floor() as usize)
                    .min(self.slots.len().saturating_sub(1));
                shell.publish((self.on_event)(IcedTimelineEvent::Select(idx)));
                shell.capture_event();
            }
        }
    }

    fn mouse_interaction(
        &self,
        _: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &iced::Renderer,
    ) -> mouse::Interaction {
        if !self.slots.is_empty() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    #[allow(clippy::cast_precision_loss)]
    fn draw(
        &self,
        _: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let style = self
            .style
            .unwrap_or_else(|| TimelineStripStyle::from_theme(theme));
        let bounds = layout.bounds();
        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border {
                    color: style.rail,
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..renderer::Quad::default()
            },
            style.background,
        );

        let rail_y = bounds.y + bounds.height - 6.0;
        renderer.fill_quad(
            renderer::Quad {
                bounds: Rectangle {
                    x: bounds.x + 6.0,
                    y: rail_y,
                    width: (bounds.width - 12.0).max(1.0),
                    height: 1.5,
                },
                ..renderer::Quad::default()
            },
            style.rail,
        );

        if self.slots.is_empty() {
            return;
        }

        let inner_x = bounds.x + 6.0;
        let inner_w = (bounds.width - 12.0).max(1.0);
        let slot_w = inner_w / (self.slots.len() as f32);
        let bar_w = (slot_w * 0.65).clamp(2.0, 14.0);
        let usable_h = (bounds.height - 14.0).max(4.0);
        let denom = self.max_events.max(1) as f32;

        for (idx, slot) in self.slots.iter().enumerate() {
            let slot_x = inner_x + (idx as f32) * slot_w;
            if self.selected == Some(idx) {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: slot_x,
                            y: bounds.y + 2.0,
                            width: slot_w.max(2.0),
                            height: (bounds.height - 4.0).max(2.0),
                        },
                        border: Border {
                            radius: 3.0.into(),
                            ..Border::default()
                        },
                        ..renderer::Quad::default()
                    },
                    style.selected_bg,
                );
                let cx = slot_x + slot_w * 0.5 - 0.75;
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: cx,
                            y: bounds.y + 2.0,
                            width: 1.5,
                            height: (bounds.height - 4.0).max(2.0),
                        },
                        ..renderer::Quad::default()
                    },
                    style.cursor,
                );
            }

            let mut stack_bottom = rail_y - 2.0;
            let bx = slot_x + (slot_w - bar_w) * 0.5;
            for marker in &slot.markers {
                if marker.count == 0 {
                    continue;
                }
                let seg_h = ((marker.count as f32) / denom * usable_h).max(3.0);
                let top = (stack_bottom - seg_h).max(bounds.y + 4.0);
                let actual_h = (stack_bottom - top).max(2.0);
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle {
                            x: bx,
                            y: top,
                            width: bar_w,
                            height: actual_h,
                        },
                        border: Border {
                            radius: 2.0.into(),
                            ..Border::default()
                        },
                        ..renderer::Quad::default()
                    },
                    style.tone_color(marker.tone),
                );
                stack_bottom = top - 1.0;
                if stack_bottom <= bounds.y + 4.0 {
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::headless::HeadlessSurface;
    use ratcore::timeline_strip::TimelineMarker;

    #[test]
    fn strip_renders_stacked_event_bars_and_selected_cursor() {
        let model = TimelineStrip::new(vec![
            TimelineSlot::new(
                "r1",
                "seq 1",
                vec![TimelineMarker::new(MarkerTone::Accent, 2)],
            ),
            TimelineSlot::new(
                "r2",
                "seq 2",
                vec![
                    TimelineMarker::new(MarkerTone::Positive, 3),
                    TimelineMarker::new(MarkerTone::Warning, 1),
                ],
            ),
            TimelineSlot::new(
                "r3",
                "seq 3",
                vec![TimelineMarker::new(MarkerTone::Danger, 1)],
            ),
        ]);
        let style = TimelineStripStyle {
            background: Color::from_rgb(0.96, 0.96, 0.98),
            rail: Color::from_rgba(0.0, 0.0, 0.0, 0.16),
            selected_bg: Color::from_rgba(0.14, 0.36, 0.72, 0.14),
            cursor: Color::from_rgb(0.14, 0.36, 0.72),
            neutral: Color::from_rgb(0.55, 0.55, 0.60),
            accent: Color::from_rgb(0.18, 0.46, 0.86),
            positive: Color::from_rgb(0.14, 0.60, 0.36),
            warning: Color::from_rgb(0.84, 0.54, 0.08),
            danger: Color::from_rgb(0.78, 0.18, 0.20),
        };
        let mut surface = HeadlessSurface::new(480, 48, Color::WHITE).expect("headless surface");
        let capture = surface.render(strip(&model, style, |ev| ev), &iced::Theme::Light);
        assert_eq!(capture.width(), 480);
        assert_eq!(capture.height(), 48);
        assert!(
            capture
                .rgba()
                .chunks_exact(4)
                .any(|px| px != [255, 255, 255, 255])
        );

        let dark = surface.render(strip_themed(&model, |ev| ev), &iced::Theme::Dark);
        assert_eq!(dark.width(), 480);
        assert_ne!(dark.rgba(), capture.rgba());
    }
}
