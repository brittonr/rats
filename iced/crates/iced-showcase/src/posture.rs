//! Second in-repository consumer of the shared posture layout.
//!
//! The fixture projects deterministic window, fold, and posture facts through
//! `iced-widgets` and draws the resulting page, hinge, and controls rectangles
//! without Folio types or Folio state. A scaled schematic keeps the whole
//! tabletop visible in the adapter gallery.

use iced::widget::{Column, Row, container, space, text};
use iced::{Background, Color, Element, Length, Theme};
use iced_widgets::posture::{IcedPostureLayout, project_iced_posture};
use iced_widgets::theme::IcedThemeProjection;
use ratcore::posture_layout::{
    FoldFacts, Posture, PostureFacts, PosturePolicy, WindowSize,
};

/// Title of the posture fixture.
pub const POSTURE_FIXTURE_TITLE: &str = "posture.tabletop";
/// Scale applied to the logical 882x850 fixture for the gallery preview.
const PREVIEW_SCALE: f32 = 0.28;

/// Builds the tabletop fixture used by the showcase and its tests.
///
/// # Panics
///
/// Panics only when the checked-in fixture facts become invalid.
#[must_use]
pub fn tabletop_fixture() -> IcedPostureLayout {
    let facts = PostureFacts::new(
        WindowSize::new(882.0, 850.0).expect("checked posture window"),
        Some(FoldFacts::tabletop(421.0, 429.0).expect("checked posture fold")),
        Posture::HalfOpened,
        true,
    );
    project_iced_posture(facts, PosturePolicy::default()).expect("checked posture fixture")
}

/// Draws a posture projection as a scaled schematic.
///
/// The drawn widths, heights, gutter, and controls region come from the shared
/// projection; only the preview scale is local to the showcase.
pub fn posture_fixture_view<'a, Message: 'a>(
    layout: &IcedPostureLayout,
    theme: &IcedThemeProjection,
) -> Element<'a, Message> {
    let page_color = theme.color("background").unwrap_or(Color::WHITE);
    let surface_color = theme.color("surface").unwrap_or(Color::BLACK);
    let accent_color = theme.color("primary").unwrap_or(Color::WHITE);
    let scaled = |value: f32| (value * PREVIEW_SCALE).max(1.0);
    let pages: Vec<Element<'a, Message>> = layout
        .pages()
        .map(|page| {
            container(space())
                .width(scaled(page.width))
                .height(scaled(page.height))
                .style(move |_: &Theme| container::Style {
                    background: Some(Background::Color(page_color)),
                    ..container::Style::default()
                })
                .into()
        })
        .collect();
    let gutter = layout.hinge.map_or(0.0, |hinge| scaled(hinge.width));
    let content = container(Row::with_children(pages).spacing(gutter))
        .center_x(Length::Fill)
        .height(scaled(layout.content.height));
    let mut column = Column::new()
        .spacing(2)
        .push(text(POSTURE_FIXTURE_TITLE).size(14))
        .push(content);
    if let Some(hinge) = layout.hinge {
        column = column.push(
            container(space())
                .width(Length::Fill)
                .height(scaled(hinge.height).max(2.0))
                .style(move |_: &Theme| container::Style {
                    background: Some(Background::Color(accent_color)),
                    ..container::Style::default()
                }),
        );
    }
    if let Some(controls) = layout.controls {
        column = column.push(
            container(space())
                .width(Length::Fill)
                .height(scaled(controls.height))
                .style(move |_: &Theme| container::Style {
                    background: Some(Background::Color(surface_color)),
                    ..container::Style::default()
                }),
        );
    }
    column.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::Rectangle;
    use ratcore::posture_layout::LayoutMode;

    #[test]
    fn the_showcase_fixture_matches_the_shared_tabletop_projection() {
        let layout = tabletop_fixture();
        assert_eq!(layout.mode, LayoutMode::Tabletop);
        let pages: Vec<_> = layout.pages().collect();
        assert_eq!(pages.len(), 2);
        assert_eq!(
            pages[0],
            Rectangle::new(iced::Point::new(0.0, 0.0), iced::Size::new(433.0, 421.0))
        );
        assert_eq!(pages[1].x, 449.0);
        assert_eq!(layout.content.height, 421.0);
        assert_eq!(layout.controls.expect("controls").y, 429.0);
        assert_eq!(layout.hinge.expect("hinge").height, 8.0);
        for page in layout.pages() {
            assert!(page.y + page.height <= layout.hinge.expect("hinge").y);
        }
    }

    #[test]
    fn the_fixture_view_builds_from_the_shared_projection() {
        let themes = iced_widgets::theme::built_in_iced_themes().expect("built-in themes");
        let theme = themes.first().expect("at least one projected theme");
        let layout = tabletop_fixture();
        let _view: Element<'_, ()> = posture_fixture_view(&layout, theme);
    }

    #[test]
    fn the_projection_is_deterministic() {
        assert_eq!(tabletop_fixture(), tabletop_fixture());
    }
}
