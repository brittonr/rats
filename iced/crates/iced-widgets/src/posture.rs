//! Iced projection of the shared fold and posture layout.
//!
//! The adapter converts validated Ratcore rectangles into `iced::Rectangle`
//! values. It computes no page, hinge, or tabletop geometry of its own; the
//! facts and the policy are the only inputs, and the projection is pure.

use iced::{Point, Rectangle, Size};
use ratcore::posture_layout::{
    LayoutMode, PaneRect, PaneRole, PostureError, PostureFacts, PosturePolicy, project,
};

/// One projected pane with an Iced rectangle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IcedPosturePane {
    /// Shared pane role.
    pub role: PaneRole,
    /// Iced logical bounds.
    pub bounds: Rectangle,
}

/// Iced-owned projection of one shared posture layout.
#[derive(Debug, Clone, PartialEq)]
pub struct IcedPostureLayout {
    /// Shared layout mode.
    pub mode: LayoutMode,
    /// Page and control panes in stable order.
    pub panes: Vec<IcedPosturePane>,
    /// Hinge band, when a fold was applied.
    pub hinge: Option<Rectangle>,
    /// Region available to page content.
    pub content: Rectangle,
    /// Tabletop controls region below the hinge.
    pub controls: Option<Rectangle>,
}

impl IcedPostureLayout {
    /// Returns every page pane in reading order.
    pub fn pages(&self) -> impl Iterator<Item = Rectangle> + '_ {
        self.panes
            .iter()
            .filter(|pane| matches!(pane.role, PaneRole::Page | PaneRole::FacingPage))
            .map(|pane| pane.bounds)
    }

    /// Returns the first page pane.
    #[must_use]
    pub fn primary(&self) -> Option<Rectangle> {
        self.pane(PaneRole::Page)
    }

    /// Returns the facing page pane.
    #[must_use]
    pub fn facing(&self) -> Option<Rectangle> {
        self.pane(PaneRole::FacingPage)
    }

    /// Returns the pane with `role`, if it was projected.
    #[must_use]
    pub fn pane(&self, role: PaneRole) -> Option<Rectangle> {
        self.panes
            .iter()
            .find(|pane| pane.role == role)
            .map(|pane| pane.bounds)
    }
}

/// Projects shared posture facts into Iced rectangles.
///
/// # Errors
///
/// Returns the shared diagnostic for an invalid window, fold, or policy.
pub fn project_iced_posture(
    facts: PostureFacts,
    policy: PosturePolicy,
) -> Result<IcedPostureLayout, PostureError> {
    let layout = project(facts, policy)?;
    Ok(IcedPostureLayout {
        mode: layout.mode,
        panes: layout
            .panes
            .into_iter()
            .map(|pane| IcedPosturePane {
                role: pane.role,
                bounds: iced_rect(pane.rect),
            })
            .collect(),
        hinge: layout.hinge.map(iced_rect),
        content: iced_rect(layout.content),
        controls: layout.controls.map(iced_rect),
    })
}

fn iced_rect(rect: PaneRect) -> Rectangle {
    Rectangle::new(
        Point::new(rect.left, rect.top),
        Size::new(rect.width, rect.height),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratcore::posture_layout::{FoldFacts, Posture, WindowSize};

    #[test]
    fn tabletop_projection_preserves_the_shared_geometry() {
        let facts = PostureFacts::new(
            WindowSize::new(882.0, 850.0).expect("window"),
            Some(FoldFacts::tabletop(421.0, 429.0).expect("fold")),
            Posture::HalfOpened,
            true,
        );
        let layout =
            project_iced_posture(facts, PosturePolicy::default()).expect("iced projection");
        assert_eq!(layout.mode, LayoutMode::Tabletop);
        let pages: Vec<_> = layout.pages().collect();
        assert_eq!(
            pages[0],
            Rectangle::new(Point::new(0.0, 0.0), Size::new(433.0, 421.0))
        );
        assert_eq!(
            pages[1],
            Rectangle::new(Point::new(449.0, 0.0), Size::new(433.0, 421.0))
        );
        assert_eq!(
            layout.hinge,
            Some(Rectangle::new(
                Point::new(0.0, 421.0),
                Size::new(882.0, 8.0)
            ))
        );
        assert_eq!(
            layout.controls,
            Some(Rectangle::new(
                Point::new(0.0, 429.0),
                Size::new(882.0, 421.0)
            ))
        );
        assert!(layout.primary().is_some());
        assert!(layout.facing().is_some());
    }

    #[test]
    fn invalid_facts_return_the_shared_diagnostic() {
        let facts = PostureFacts::new(
            WindowSize::new(300.0, 800.0).expect("window"),
            Some(FoldFacts::vertical(250.0, 400.0).expect("fold")),
            Posture::HalfOpened,
            true,
        );
        let error = project_iced_posture(facts, PosturePolicy::default()).expect_err("outside");
        assert_eq!(error.code().as_str(), "fold-outside-window");
    }
}
