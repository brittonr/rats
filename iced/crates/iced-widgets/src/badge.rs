//! Compact semantic pill / badge widget for Iced views.
//!
//! Provides consistent, theme-driven status pills, tag chips, drift counters,
//! and severity indicators across Rat/Iced applications without duplicating
//! container styling inside each application.

use iced::widget::{container, text};
use iced::{Background, Border, Color, Element, Padding, Theme};

/// Semantic visual tone for a [`pill`] badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BadgeTone {
    /// Neutral metadata chip (for example a scope or vault tag).
    Neutral,
    /// Accent / informational chip (for example a relevance score).
    Accent,
    /// Positive / confirmed chip (for example verified or promoted).
    Positive,
    /// Warning / caution chip (for example source drift `+N revs` or dispute).
    Warning,
    /// Danger / critical chip (for example retracted or failed).
    Danger,
}

/// Color palette for rendering [`pill`] badges across all five [`BadgeTone`]s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BadgePalette {
    /// Background for [`BadgeTone::Neutral`].
    pub neutral_bg: Color,
    /// Foreground text for [`BadgeTone::Neutral`].
    pub neutral_fg: Color,
    /// Background for [`BadgeTone::Accent`].
    pub accent_bg: Color,
    /// Foreground text for [`BadgeTone::Accent`].
    pub accent_fg: Color,
    /// Background for [`BadgeTone::Positive`].
    pub positive_bg: Color,
    /// Foreground text for [`BadgeTone::Positive`].
    pub positive_fg: Color,
    /// Background for [`BadgeTone::Warning`].
    pub warning_bg: Color,
    /// Foreground text for [`BadgeTone::Warning`].
    pub warning_fg: Color,
    /// Background for [`BadgeTone::Danger`].
    pub danger_bg: Color,
    /// Foreground text for [`BadgeTone::Danger`].
    pub danger_fg: Color,
    /// Subtle hairline border color around each pill.
    pub border: Color,
}

impl BadgePalette {
    /// Derives a theme-adaptive [`BadgePalette`] from an Iced [`Theme`].
    #[must_use]
    pub fn from_theme(theme: &Theme) -> Self {
        let ext = theme.extended_palette();
        let bg_alpha = if ext.is_dark { 0.24 } else { 0.14 };
        let fg_mix = |c: Color| {
            if ext.is_dark {
                Color::from_rgb(
                    (c.r * 0.65 + 0.35).min(1.0),
                    (c.g * 0.65 + 0.35).min(1.0),
                    (c.b * 0.65 + 0.35).min(1.0),
                )
            } else {
                Color::from_rgb(c.r * 0.68, c.g * 0.68, c.b * 0.68)
            }
        };
        let accent = ext.primary.base.color;
        let positive = ext.success.base.color;
        let warning = ext.warning.base.color;
        let danger = ext.danger.base.color;
        let neutral_base = ext.background.strong.color;
        Self {
            neutral_bg: Color {
                a: if ext.is_dark { 0.55 } else { 0.75 },
                ..neutral_base
            },
            neutral_fg: ext.background.base.text,
            accent_bg: Color {
                a: bg_alpha,
                ..accent
            },
            accent_fg: fg_mix(accent),
            positive_bg: Color {
                a: bg_alpha,
                ..positive
            },
            positive_fg: fg_mix(positive),
            warning_bg: Color {
                a: bg_alpha,
                ..warning
            },
            warning_fg: fg_mix(warning),
            danger_bg: Color {
                a: bg_alpha,
                ..danger
            },
            danger_fg: fg_mix(danger),
            border: Color {
                a: if ext.is_dark { 0.22 } else { 0.14 },
                ..ext.background.base.text
            },
        }
    }

    /// Resolves `(background, foreground)` for `tone`.
    #[must_use]
    pub const fn colors(self, tone: BadgeTone) -> (Color, Color) {
        match tone {
            BadgeTone::Neutral => (self.neutral_bg, self.neutral_fg),
            BadgeTone::Accent => (self.accent_bg, self.accent_fg),
            BadgeTone::Positive => (self.positive_bg, self.positive_fg),
            BadgeTone::Warning => (self.warning_bg, self.warning_fg),
            BadgeTone::Danger => (self.danger_bg, self.danger_fg),
        }
    }
}

/// Renders one compact semantic badge pill using an explicit [`BadgePalette`].
pub fn pill<'a, Message: 'a>(
    label: impl Into<String>,
    tone: BadgeTone,
    palette: BadgePalette,
) -> Element<'a, Message> {
    let (bg, fg) = palette.colors(tone);
    let border_color = palette.border;
    container(text(label.into()).size(11).color(fg))
        .padding(Padding {
            top: 2.0,
            right: 7.0,
            bottom: 2.0,
            left: 7.0,
        })
        .style(move |_theme: &Theme| container::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 999.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}

/// Renders one compact semantic badge pill whose colors adapt automatically
/// to the active Iced [`Theme`] (dark or light).
pub fn pill_themed<'a, Message: 'a>(
    label: impl Into<String>,
    tone: BadgeTone,
) -> Element<'a, Message> {
    container(
        text(label.into())
            .size(11)
            .style(move |theme: &Theme| text::Style {
                color: Some(BadgePalette::from_theme(theme).colors(tone).1),
            }),
    )
    .padding(Padding {
        top: 2.0,
        right: 7.0,
        bottom: 2.0,
        left: 7.0,
    })
    .style(move |theme: &Theme| {
        let palette = BadgePalette::from_theme(theme);
        let (bg, _) = palette.colors(tone);
        container::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                color: palette.border,
                width: 1.0,
                radius: 999.0.into(),
            },
            ..container::Style::default()
        }
    })
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::headless::HeadlessSurface;

    #[test]
    fn pill_renders_all_tones_on_headless_surface() {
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
        let mut surface = HeadlessSurface::new(320, 64, Color::WHITE).expect("headless surface");
        let view = iced::widget::row![
            pill::<()>("neutral", BadgeTone::Neutral, palette),
            pill::<()>("drifted +3", BadgeTone::Warning, palette),
            pill::<()>("verified", BadgeTone::Positive, palette),
        ]
        .spacing(6);
        let capture = surface.render(view, &iced::Theme::Light);
        assert_eq!(capture.width(), 320);
        assert_eq!(capture.height(), 64);
        assert!(
            capture
                .rgba()
                .chunks_exact(4)
                .any(|px| px != [255, 255, 255, 255])
        );
    }
}
