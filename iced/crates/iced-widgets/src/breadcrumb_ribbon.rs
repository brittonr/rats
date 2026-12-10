//! Iced adapter for [`ratcore::breadcrumb::BreadcrumbTrail`].
//!
//! Renders a compact horizontal trail ribbon with overflow count, clickable hop
//! chips separated by chevrons, active-hop highlighting, and an optional
//! trailing action button (for example `Crystallize Trail`).

use iced::alignment::Vertical;
use iced::widget::{Row, button, container, row, space, text};
use iced::{Background, Border, Color, Element, Length, Padding, Theme};
use ratcore::breadcrumb::BreadcrumbTrail;

/// Events emitted by [`ribbon`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcedBreadcrumbEvent {
    /// The user clicked the hop at this absolute trail index.
    Select(usize),
    /// The user clicked the optional trailing primary action button.
    Action,
}

/// Visual styling for [`ribbon`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BreadcrumbRibbonStyle {
    /// Ribbon background fill.
    pub surface: Color,
    /// Ribbon hairline border.
    pub border: Color,
    /// Inactive hop fill.
    pub item_bg: Color,
    /// Active hop fill.
    pub active_bg: Color,
    /// Inactive hop text color.
    pub text: Color,
    /// Active hop text color.
    pub active_text: Color,
    /// Muted chevron and overflow indicator color.
    pub muted: Color,
    /// Optional trailing action button fill.
    pub action_bg: Color,
    /// Optional trailing action button text color.
    pub action_text: Color,
}

impl BreadcrumbRibbonStyle {
    /// Derives a theme-adaptive [`BreadcrumbRibbonStyle`] from an Iced [`Theme`].
    #[must_use]
    pub fn from_theme(theme: &Theme) -> Self {
        let ext = theme.extended_palette();
        let text_base = ext.background.base.text;
        Self {
            surface: ext.background.weak.color,
            border: Color {
                a: if ext.is_dark { 0.22 } else { 0.14 },
                ..text_base
            },
            item_bg: ext.background.base.color,
            active_bg: ext.primary.base.color,
            text: text_base,
            active_text: ext.primary.base.text,
            muted: Color {
                a: 0.62,
                ..text_base
            },
            action_bg: ext.success.base.color,
            action_text: ext.success.base.text,
        }
    }
}

/// Renders a horizontal clickable breadcrumb ribbon for `trail` using explicit colors.
///
/// `trail` and `action_label` are borrowed only for the duration of this call,
/// so callers may build temporary trails inside `view()`.
pub fn ribbon<'a, Message: Clone + 'a>(
    trail: &BreadcrumbTrail,
    max_visible: usize,
    action_label: Option<&str>,
    style: BreadcrumbRibbonStyle,
    on_event: impl Fn(IcedBreadcrumbEvent) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    build_ribbon(trail, max_visible, action_label, Some(style), on_event)
}

/// Renders a horizontal clickable breadcrumb ribbon whose colors adapt
/// automatically to the active Iced [`Theme`] (dark or light).
pub fn ribbon_themed<'a, Message: Clone + 'a>(
    trail: &BreadcrumbTrail,
    max_visible: usize,
    action_label: Option<&str>,
    on_event: impl Fn(IcedBreadcrumbEvent) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    build_ribbon(trail, max_visible, action_label, None, on_event)
}

fn build_ribbon<'a, Message: Clone + 'a>(
    trail: &BreadcrumbTrail,
    max_visible: usize,
    action_label: Option<&str>,
    explicit: Option<BreadcrumbRibbonStyle>,
    on_event: impl Fn(IcedBreadcrumbEvent) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let window = trail.window(max_visible);
    let mut items = Row::new().spacing(4).align_y(Vertical::Center);

    if window.hidden_prefix > 0 {
        items = items.push(
            text(format!("+{} earlier ›", window.hidden_prefix))
                .size(11)
                .style(move |theme: &Theme| {
                    let s = explicit.unwrap_or_else(|| BreadcrumbRibbonStyle::from_theme(theme));
                    text::Style {
                        color: Some(s.muted),
                    }
                }),
        );
    }

    for (pos, (abs_idx, item)) in window.visible.into_iter().enumerate() {
        if pos > 0 {
            items = items.push(text("›").size(12).style(move |theme: &Theme| {
                let s = explicit.unwrap_or_else(|| BreadcrumbRibbonStyle::from_theme(theme));
                text::Style {
                    color: Some(s.muted),
                }
            }));
        }
        let is_active = window.active == Some(abs_idx);
        let label = match &item.badge {
            Some(badge) => format!("[{badge}] {}", item.label),
            None => item.label.clone(),
        };
        let hop_btn = button(text(label).size(11).style(move |theme: &Theme| {
            let s = explicit.unwrap_or_else(|| BreadcrumbRibbonStyle::from_theme(theme));
            text::Style {
                color: Some(if is_active { s.active_text } else { s.text }),
            }
        }))
        .padding(Padding {
            top: 3.0,
            right: 7.0,
            bottom: 3.0,
            left: 7.0,
        })
        .style(move |theme: &Theme, _status| {
            let s = explicit.unwrap_or_else(|| BreadcrumbRibbonStyle::from_theme(theme));
            let (bg, fg) = if is_active {
                (s.active_bg, s.active_text)
            } else {
                (s.item_bg, s.text)
            };
            button::Style {
                background: Some(Background::Color(bg)),
                text_color: fg,
                border: Border {
                    color: s.border,
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..button::Style::default()
            }
        })
        .on_press(on_event(IcedBreadcrumbEvent::Select(abs_idx)));
        items = items.push(hop_btn);
    }

    if let Some(action) = action_label {
        items = items.push(space::horizontal());
        let action_btn = button(
            text(action.to_owned())
                .size(11)
                .style(move |theme: &Theme| {
                    let s = explicit.unwrap_or_else(|| BreadcrumbRibbonStyle::from_theme(theme));
                    text::Style {
                        color: Some(s.action_text),
                    }
                }),
        )
        .padding(Padding {
            top: 4.0,
            right: 9.0,
            bottom: 4.0,
            left: 9.0,
        })
        .style(move |theme: &Theme, _status| {
            let s = explicit.unwrap_or_else(|| BreadcrumbRibbonStyle::from_theme(theme));
            button::Style {
                background: Some(Background::Color(s.action_bg)),
                text_color: s.action_text,
                border: Border {
                    color: s.border,
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..button::Style::default()
            }
        })
        .on_press(on_event(IcedBreadcrumbEvent::Action));
        items = items.push(action_btn);
    }

    container(row![items].width(Length::Fill))
        .width(Length::Fill)
        .padding(Padding {
            top: 5.0,
            right: 8.0,
            bottom: 5.0,
            left: 8.0,
        })
        .style(move |theme: &Theme| {
            let s = explicit.unwrap_or_else(|| BreadcrumbRibbonStyle::from_theme(theme));
            container::Style {
                background: Some(Background::Color(s.surface)),
                border: Border {
                    color: s.border,
                    width: 1.0,
                    radius: 8.0.into(),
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
    use ratcore::breadcrumb::BreadcrumbItem;

    #[test]
    fn ribbon_renders_visible_hops_and_action_button() {
        let mut trail = BreadcrumbTrail::new();
        trail.push(BreadcrumbItem::new("b1", "arXiv:2611").with_badge("x-bm"));
        trail.push(BreadcrumbItem::new("n1", "Vault Note 112").with_badge("rsi"));
        let style = BreadcrumbRibbonStyle {
            surface: Color::from_rgb(0.96, 0.96, 0.97),
            border: Color::from_rgba(0.0, 0.0, 0.0, 0.12),
            item_bg: Color::WHITE,
            active_bg: Color::from_rgb(0.14, 0.36, 0.72),
            text: Color::from_rgb(0.15, 0.15, 0.18),
            active_text: Color::WHITE,
            muted: Color::from_rgb(0.45, 0.45, 0.50),
            action_bg: Color::from_rgb(0.10, 0.50, 0.34),
            action_text: Color::WHITE,
        };
        let mut surface = HeadlessSurface::new(640, 48, Color::WHITE).expect("headless surface");
        let capture = surface.render(
            ribbon(&trail, 5, Some("Crystallize Trail"), style, |ev| ev),
            &iced::Theme::Light,
        );
        assert_eq!(capture.width(), 640);
        assert_eq!(capture.height(), 48);
        assert!(
            capture
                .rgba()
                .chunks_exact(4)
                .any(|px| px != [255, 255, 255, 255])
        );
    }
}
