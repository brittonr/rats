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

/// Renders a horizontal clickable breadcrumb ribbon for `trail`.
pub fn ribbon<'a, Message: Clone + 'a>(
    trail: &'a BreadcrumbTrail,
    max_visible: usize,
    action_label: Option<&'a str>,
    style: BreadcrumbRibbonStyle,
    on_event: impl Fn(IcedBreadcrumbEvent) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    let window = trail.window(max_visible);
    let mut items = Row::new().spacing(4).align_y(Vertical::Center);

    if window.hidden_prefix > 0 {
        items = items.push(
            text(format!("+{} earlier ›", window.hidden_prefix))
                .size(11)
                .color(style.muted),
        );
    }

    for (pos, (abs_idx, item)) in window.visible.into_iter().enumerate() {
        if pos > 0 {
            items = items.push(text("›").size(12).color(style.muted));
        }
        let is_active = window.active == Some(abs_idx);
        let bg = if is_active {
            style.active_bg
        } else {
            style.item_bg
        };
        let fg = if is_active {
            style.active_text
        } else {
            style.text
        };
        let label = match &item.badge {
            Some(badge) => format!("[{badge}] {}", item.label),
            None => item.label.clone(),
        };
        let border_color = style.border;
        let hop_btn = button(text(label).size(11).color(fg))
            .padding(Padding {
                top: 3.0,
                right: 7.0,
                bottom: 3.0,
                left: 7.0,
            })
            .style(move |_theme: &Theme, _status| button::Style {
                background: Some(Background::Color(bg)),
                text_color: fg,
                border: Border {
                    color: border_color,
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..button::Style::default()
            })
            .on_press(on_event(IcedBreadcrumbEvent::Select(abs_idx)));
        items = items.push(hop_btn);
    }

    if let Some(action) = action_label {
        items = items.push(space::horizontal());
        let action_bg = style.action_bg;
        let action_fg = style.action_text;
        let action_border = style.border;
        let action_btn = button(text(action).size(11).color(action_fg))
            .padding(Padding {
                top: 4.0,
                right: 9.0,
                bottom: 4.0,
                left: 9.0,
            })
            .style(move |_theme: &Theme, _status| button::Style {
                background: Some(Background::Color(action_bg)),
                text_color: action_fg,
                border: Border {
                    color: action_border,
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..button::Style::default()
            })
            .on_press(on_event(IcedBreadcrumbEvent::Action));
        items = items.push(action_btn);
    }

    let surface = style.surface;
    let border_color = style.border;
    container(row![items].width(Length::Fill))
        .width(Length::Fill)
        .padding(Padding {
            top: 5.0,
            right: 8.0,
            bottom: 5.0,
            left: 8.0,
        })
        .style(move |_theme: &Theme| container::Style {
            background: Some(Background::Color(surface)),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..container::Style::default()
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
