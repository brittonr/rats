//! The paper, ink and chrome roles from GPUI Folio. They style the shelf and
//! panels as well as the page, independently of the body text contrast setting.

use std::borrow::Cow;

use folio_engine::library::Theme;
use iced::alignment::Vertical;
use iced::font::{Font, Weight};
use iced::widget::{button, container, progress_bar, row, rule, scrollable, space, text};
use iced::{Border, Color, Element, Length, Shadow, Vector};

use crate::Message;

pub(super) const SANS: Font = Font::with_name("Fira Sans");
pub(super) const SERIF: Font = Font { weight: Weight::Bold, ..Font::with_name("Literata") };
pub(super) const TOUCH: f32 = 48.0;

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub page: Color,
    pub ink: Color,
    pub chrome: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub line: Color,
    pub selected: Color,
}

impl Palette {
    pub fn for_theme(theme: Theme) -> Self {
        let [page, ink, chrome, text, muted, accent, line, selected] = match theme {
            Theme::Paper => [0xfbfaf7, 0x1f1f1f, 0xffffff, 0x1f1f1f, 0x656463, 0x2f5f9e, 0xe2e0da, 0xe3ebf6],
            Theme::Sepia => [0xf4ecd8, 0x3b2f24, 0xfaf3e3, 0x3b2f24, 0x6c5a47, 0x8a4b2a, 0xdccfb2, 0xeadcbc],
            Theme::Night => [0x1c1d20, 0xd4d4d0, 0x26272b, 0xe2e2de, 0xb3b3af, 0x8fb4e8, 0x3a3b40, 0x34445c],
            Theme::Black => [0x000000, 0xbdbdbd, 0x121212, 0xd0d0d0, 0x9d9d9d, 0x8fb4e8, 0x2a2a2a, 0x1f2d40],
        }.map(rgb);
        Self { page, ink, chrome, text, muted, accent, line, selected }
    }

    pub fn background(self) -> container::Style {
        container::Style::default().background(self.page).color(self.text)
    }

    pub fn surface(self) -> container::Style {
        container::Style::default().background(self.chrome).color(self.text)
    }

    pub fn card(self, radius: f32) -> container::Style {
        self.surface().border(border(self.line, radius, 1.0))
    }

    pub fn sheet(self) -> container::Style {
        self.card(18.0).shadow(Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.16),
            offset: Vector::new(0.0, 4.0),
            blur_radius: 18.0,
        })
    }

    pub fn cover(self) -> container::Style {
        container::Style::default().background(self.selected).border(border(self.line, 6.0, 1.0))
    }

    pub fn button(self, kind: Control, status: button::Status) -> button::Style {
        use button::Status;
        let engaged = matches!(status, Status::Hovered | Status::Pressed);
        let (background, text_color, stroke) = match (kind, status) {
            (_, Status::Disabled) => (Some(self.page), self.muted, Color::TRANSPARENT),
            (Control::Primary, _) => {
                let fill = if engaged { mix(self.accent, self.text, 0.14) } else { self.accent };
                (Some(fill), self.page, Color::TRANSPARENT)
            }
            (Control::Selected, _) => (Some(self.selected), self.text, self.accent),
            (Control::Outline, _) => (Some(if engaged { self.selected } else { self.chrome }), self.text, self.line),
            (Control::Quiet, _) => (engaged.then_some(self.selected), self.text, Color::TRANSPARENT),
        };
        button::Style {
            background: background.map(Into::into),
            text_color,
            border: border(stroke, 10.0, f32::from(stroke != Color::TRANSPARENT)),
            ..button::Style::default()
        }
    }

    pub fn divider(self) -> rule::Style {
        rule::Style { color: self.line, radius: 0.0.into(), fill_mode: rule::FillMode::Full, snap: true }
    }
}

fn rgb(value: u32) -> Color {
    Color::from_rgb8((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

fn mix(from: Color, to: Color, amount: f32) -> Color {
    let lerp = |a, b| a + (b - a) * amount;
    Color::from_rgb(lerp(from.r, to.r), lerp(from.g, to.g), lerp(from.b, to.b))
}

fn border(color: Color, radius: f32, width: f32) -> Border {
    Border { color, radius: radius.into(), width }
}

#[derive(Clone, Copy)]
pub(super) enum Control {
    Quiet,
    Outline,
    Selected,
    Primary,
}

pub(super) fn control<'a>(colors: Palette, kind: Control, name: impl Into<Cow<'a, str>>) -> button::Button<'a, Message> {
    button(container(text(name.into()).font(SANS).size(14)).center_y(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center))
        .height(TOUCH)
        .padding([0, 12])
        .style(move |_, state| colors.button(kind, state))
}

pub(super) fn chip<'a>(colors: Palette, name: impl Into<Cow<'a, str>>, selected: bool, message: Message)
    -> button::Button<'a, Message> {
    let kind = if selected { Control::Selected } else { Control::Outline };
    control(colors, kind, name).on_press(message)
}

pub(super) fn caption<'a>(value: impl Into<Cow<'a, str>>, colors: Palette) -> text::Text<'a> {
    text(value.into()).font(SANS).size(13).color(colors.muted)
}

pub(super) fn heading<'a>(value: impl Into<Cow<'a, str>>, size: f32, colors: Palette) -> text::Text<'a> {
    text(value.into()).font(SERIF).size(size).color(colors.text)
}

pub(super) fn panel_header<'a>(title: &'static str, close: &'static str, message: Message, colors: Palette)
    -> Element<'a, Message> {
    row![heading(title, 23.0, colors), space().width(Length::Fill),
        control(colors, Control::Quiet, close).on_press(message)]
        .align_y(Vertical::Center)
        .height(60)
        .padding([0, 16])
        .into()
}

pub(super) fn progress<'a>(fraction: f32, colors: Palette) -> Element<'a, Message> {
    progress_bar(0.0..=1.0, fraction.clamp(0.0, 1.0))
        .girth(4)
        .style(move |_| progress_bar::Style {
            background: colors.line.into(),
            bar: colors.accent.into(),
            border: border(Color::TRANSPARENT, 2.0, 0.0),
        })
        .into()
}

pub(super) fn scroll<'a>(content: impl Into<Element<'a, Message>>, colors: Palette) -> scrollable::Scrollable<'a, Message> {
    scrollable(content)
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(scrollable::Scrollbar::new().width(4).scroller_width(4)))
        .style(move |theme, state| {
            let mut style = scrollable::default(theme, state);
            style.vertical_rail.background = None;
            let amount = match state {
                scrollable::Status::Dragged { .. } => 0.72,
                scrollable::Status::Hovered { is_vertical_scrollbar_hovered: true, .. } => 0.50,
                _ => 0.12,
            };
            style.vertical_rail.scroller.background = mix(colors.line, colors.muted, amount).into();
            style.vertical_rail.scroller.border = border(Color::TRANSPARENT, 2.0, 0.0);
            style
        })
}

#[cfg(not(target_os = "android"))]
pub(super) fn input_style(colors: Palette, status: iced::widget::text_input::Status) -> iced::widget::text_input::Style {
    use iced::widget::text_input::{Status, Style};
    let stroke = match status { Status::Focused { .. } => colors.accent, _ => colors.line };
    Style {
        background: colors.chrome.into(),
        border: border(stroke, 10.0, 1.0),
        icon: colors.muted,
        placeholder: colors.muted,
        value: colors.text,
        selection: colors.selected,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ratio(a: Color, b: Color) -> f32 {
        let luminance = |color: Color| {
            let lin = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
            0.2126 * lin(color.r) + 0.7152 * lin(color.g) + 0.0722 * lin(color.b)
        };
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn shelf_and_chrome_text_meet_normal_text_contrast_in_every_theme() {
        for theme in Theme::ALL {
            let colors = Palette::for_theme(theme);
            for surface in [colors.page, colors.chrome, colors.selected] {
                for text in [colors.text, colors.muted] {
                    assert!(ratio(text, surface) >= 4.5, "{theme:?}: {text:?} on {surface:?}");
                }
            }
            assert!(ratio(colors.page, colors.accent) >= 4.5, "{theme:?} primary button");
        }
    }
}
