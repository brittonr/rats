//! Iced adapter for [`ratcore::popover::PopoverState`].
//!
//! Renders a crisp floating inspection card ("glass portal") with a title bar,
//! caller-provided badge row, dismiss control, primary body, and an optional
//! expandable secondary comparison slot (such as a revision diff).

use iced::alignment::Vertical;
use iced::widget::{Column, button, column, container, row, space, text};
use iced::{Background, Border, Color, Element, Length, Padding, Shadow, Theme, Vector};
use ratcore::popover::PopoverState;

/// Events emitted by [`glass_card`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcedPopoverEvent {
    /// The dismiss (`x`) button was pressed.
    Close,
    /// The secondary comparison toggle button was pressed.
    ToggleSecondary,
}

/// Styling tokens for [`glass_card`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PopoverStyle {
    /// Card surface background color.
    pub surface: Color,
    /// Secondary comparison panel fill.
    pub secondary_surface: Color,
    /// Card border color.
    pub border: Color,
    /// Header title text color.
    pub title_text: Color,
    /// Subtitle and muted control color.
    pub muted_text: Color,
    /// Accent color for toggle button text.
    pub accent: Color,
}

impl PopoverStyle {
    /// Derives a theme-adaptive [`PopoverStyle`] from an Iced [`Theme`].
    #[must_use]
    pub fn from_theme(theme: &Theme) -> Self {
        let ext = theme.extended_palette();
        let text_base = ext.background.base.text;
        Self {
            surface: ext.background.base.color,
            secondary_surface: ext.background.weak.color,
            border: Color {
                a: if ext.is_dark { 0.24 } else { 0.16 },
                ..text_base
            },
            title_text: text_base,
            muted_text: Color {
                a: 0.65,
                ..text_base
            },
            accent: ext.primary.base.color,
        }
    }
}

/// Renders a floating inspection card when `state.is_open()` is `true` using
/// explicit colors.
///
/// `state` and `secondary_toggle_label` are borrowed only for the duration of
/// this call, so callers may construct temporary [`PopoverState`] values in
/// `view()`. When `state.is_open()` is `false`, returns an empty zero-height
/// element.
#[allow(clippy::too_many_arguments)]
pub fn glass_card<'a, Message: Clone + 'a>(
    state: &PopoverState,
    badges: Vec<Element<'a, Message>>,
    primary_body: Element<'a, Message>,
    secondary_toggle_label: Option<&str>,
    secondary_body: Option<Element<'a, Message>>,
    style: PopoverStyle,
    on_event: impl Fn(IcedPopoverEvent) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    build_glass_card(
        state,
        badges,
        primary_body,
        secondary_toggle_label,
        secondary_body,
        Some(style),
        on_event,
    )
}

/// Renders a floating inspection card whose colors adapt automatically to the
/// active Iced [`Theme`] (dark or light).
#[allow(clippy::too_many_arguments)]
pub fn glass_card_themed<'a, Message: Clone + 'a>(
    state: &PopoverState,
    badges: Vec<Element<'a, Message>>,
    primary_body: Element<'a, Message>,
    secondary_toggle_label: Option<&str>,
    secondary_body: Option<Element<'a, Message>>,
    on_event: impl Fn(IcedPopoverEvent) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    build_glass_card(
        state,
        badges,
        primary_body,
        secondary_toggle_label,
        secondary_body,
        None,
        on_event,
    )
}

#[allow(clippy::too_many_arguments)]
fn build_glass_card<'a, Message: Clone + 'a>(
    state: &PopoverState,
    badges: Vec<Element<'a, Message>>,
    primary_body: Element<'a, Message>,
    secondary_toggle_label: Option<&str>,
    secondary_body: Option<Element<'a, Message>>,
    explicit: Option<PopoverStyle>,
    on_event: impl Fn(IcedPopoverEvent) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    if !state.is_open() {
        return space::vertical().height(0).into();
    }

    let mut header = row![
        text(state.title().to_owned())
            .size(14)
            .style(move |theme: &Theme| {
                let s = explicit.unwrap_or_else(|| PopoverStyle::from_theme(theme));
                text::Style {
                    color: Some(s.title_text),
                }
            }),
        space::horizontal(),
    ]
    .align_y(Vertical::Center)
    .spacing(8);

    if let Some(toggle_label) = secondary_toggle_label {
        let btn = button(
            text(toggle_label.to_owned())
                .size(11)
                .style(move |theme: &Theme| {
                    let s = explicit.unwrap_or_else(|| PopoverStyle::from_theme(theme));
                    text::Style {
                        color: Some(s.accent),
                    }
                }),
        )
        .padding(Padding {
            top: 3.0,
            right: 7.0,
            bottom: 3.0,
            left: 7.0,
        })
        .style(move |theme: &Theme, _status| {
            let s = explicit.unwrap_or_else(|| PopoverStyle::from_theme(theme));
            button::Style {
                background: None,
                text_color: s.accent,
                border: Border {
                    color: s.border,
                    width: 1.0,
                    radius: 5.0.into(),
                },
                ..button::Style::default()
            }
        })
        .on_press(on_event(IcedPopoverEvent::ToggleSecondary));
        header = header.push(btn);
    }

    let close_btn = button(text("x").size(12).style(move |theme: &Theme| {
        let s = explicit.unwrap_or_else(|| PopoverStyle::from_theme(theme));
        text::Style {
            color: Some(s.muted_text),
        }
    }))
    .padding(Padding {
        top: 2.0,
        right: 7.0,
        bottom: 2.0,
        left: 7.0,
    })
    .style(move |theme: &Theme, _status| {
        let s = explicit.unwrap_or_else(|| PopoverStyle::from_theme(theme));
        button::Style {
            background: None,
            text_color: s.muted_text,
            border: Border::default(),
            ..button::Style::default()
        }
    })
    .on_press(on_event(IcedPopoverEvent::Close));
    header = header.push(close_btn);

    let mut body = Column::new().spacing(8).push(header);
    if let Some(sub) = state.subtitle() {
        body = body.push(text(sub.to_owned()).size(11).style(move |theme: &Theme| {
            let s = explicit.unwrap_or_else(|| PopoverStyle::from_theme(theme));
            text::Style {
                color: Some(s.muted_text),
            }
        }));
    }
    if !badges.is_empty() {
        let mut badge_row = iced::widget::Row::new()
            .spacing(6)
            .align_y(Vertical::Center);
        for badge in badges {
            badge_row = badge_row.push(badge);
        }
        body = body.push(badge_row);
    }
    body = body.push(primary_body);

    if state.shows_secondary()
        && let Some(secondary) = secondary_body
    {
        body = body.push(
            container(column![secondary].spacing(4))
                .width(Length::Fill)
                .padding(8)
                .style(move |theme: &Theme| {
                    let s = explicit.unwrap_or_else(|| PopoverStyle::from_theme(theme));
                    container::Style {
                        background: Some(Background::Color(s.secondary_surface)),
                        border: Border {
                            color: s.border,
                            width: 1.0,
                            radius: 6.0.into(),
                        },
                        ..container::Style::default()
                    }
                }),
        );
    }

    container(body)
        .width(Length::Fill)
        .padding(12)
        .style(move |theme: &Theme| {
            let s = explicit.unwrap_or_else(|| PopoverStyle::from_theme(theme));
            container::Style {
                background: Some(Background::Color(s.surface)),
                border: Border {
                    color: s.border,
                    width: 1.0,
                    radius: 10.0.into(),
                },
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.16),
                    offset: Vector::new(0.0, 4.0),
                    blur_radius: 14.0,
                },
                ..container::Style::default()
            }
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::badge::{BadgePalette, BadgeTone, pill};
    use crate::headless::HeadlessSurface;

    #[test]
    fn glass_card_renders_open_with_badges_and_secondary_diff() {
        let mut pop = PopoverState::open_with(
            "Cited Passage · 64-w7-rev6.adoc",
            Some("pinned rev 86351902".to_owned()),
        );
        pop.toggle_secondary();
        let palette = BadgePalette {
            neutral_bg: Color::from_rgb(0.92, 0.92, 0.94),
            neutral_fg: Color::from_rgb(0.2, 0.2, 0.24),
            accent_bg: Color::from_rgb(0.86, 0.92, 0.99),
            accent_fg: Color::from_rgb(0.1, 0.35, 0.72),
            positive_bg: Color::from_rgb(0.86, 0.96, 0.90),
            positive_fg: Color::from_rgb(0.08, 0.48, 0.24),
            warning_bg: Color::from_rgb(0.99, 0.93, 0.80),
            warning_fg: Color::from_rgb(0.58, 0.34, 0.04),
            danger_bg: Color::from_rgb(0.99, 0.86, 0.86),
            danger_fg: Color::from_rgb(0.66, 0.12, 0.12),
            border: Color::from_rgba(0.0, 0.0, 0.0, 0.1),
        };
        let style = PopoverStyle {
            surface: Color::WHITE,
            secondary_surface: Color::from_rgb(0.96, 0.96, 0.98),
            border: Color::from_rgba(0.0, 0.0, 0.0, 0.14),
            title_text: Color::from_rgb(0.12, 0.12, 0.14),
            muted_text: Color::from_rgb(0.42, 0.42, 0.48),
            accent: Color::from_rgb(0.14, 0.36, 0.72),
        };
        let mut surface = HeadlessSurface::new(540, 220, Color::from_rgb(0.94, 0.94, 0.95))
            .expect("headless surface");
        let card = glass_card(
            &pop,
            vec![pill("source drifted +2 revs", BadgeTone::Warning, palette)],
            text("Original pinned quote text.").size(12).into(),
            Some("Hide diff"),
            Some(text("- old line\n+ new line").size(11).into()),
            style,
            |ev| ev,
        );
        let capture = surface.render(card, &iced::Theme::Light);
        assert_eq!(capture.width(), 540);
        assert_eq!(capture.height(), 220);
        assert!(
            capture
                .rgba()
                .chunks_exact(4)
                .any(|px| px != [240, 240, 242, 255])
        );

        let dark = surface.render(
            glass_card_themed(
                &pop,
                vec![crate::badge::pill_themed(
                    "source drifted +2 revs",
                    BadgeTone::Warning,
                )],
                text("Original pinned quote text.").size(12).into(),
                Some("Hide diff"),
                Some(text("- old line\n+ new line").size(11).into()),
                |ev| ev,
            ),
            &iced::Theme::Dark,
        );
        assert_ne!(dark.rgba(), capture.rgba());
    }
}
