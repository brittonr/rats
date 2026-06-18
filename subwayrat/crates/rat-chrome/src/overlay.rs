use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Widget;

mod paint;
mod style;
#[cfg(test)]
mod tests;

/// Anchoring positions for overlay placement within a viewport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlayAnchor {
    /// Center both horizontally and vertically.
    Center,
    /// Anchor to the top edge and center horizontally.
    Top,
    /// Anchor to the top-right corner.
    TopRight,
    /// Anchor to the right edge and center vertically.
    Right,
    /// Anchor to the bottom-right corner.
    BottomRight,
    /// Anchor to the bottom edge and center horizontally.
    Bottom,
    /// Anchor to the bottom-left corner.
    BottomLeft,
    /// Anchor to the left edge and center vertically.
    Left,
    /// Anchor to the top-left corner.
    TopLeft,
}

/// Width or height sizing relative to a viewport.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlaySize {
    /// Fixed cell count.
    Fixed(u16),
    /// Percentage of the viewport, clamped to `0..=100`.
    Percent(u16),
}

impl OverlaySize {
    fn resolve(self, available: u16) -> u16 {
        match self {
            Self::Fixed(size) => size.min(available),
            Self::Percent(percent) => {
                let percent = percent.min(100) as u32;
                ((available as u32 * percent) / 100) as u16
            }
        }
    }
}

/// Structural configuration for an overlay frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayModel {
    /// Overlay anchor within the viewport.
    pub anchor: OverlayAnchor,
    /// Requested overlay width.
    pub width: OverlaySize,
    /// Requested overlay height.
    pub height: OverlaySize,
    /// Horizontal offset applied after anchor positioning.
    pub offset_x: i16,
    /// Vertical offset applied after anchor positioning.
    pub offset_y: i16,
    /// Clear the overlay region before applying fill and chrome.
    pub clear: bool,
    /// Style the viewport outside the overlay rect with the backdrop style.
    pub dim_backdrop: bool,
    /// Draw border/title chrome.
    pub border: bool,
    /// Optional title rendered with border chrome.
    pub title: Option<String>,
}

impl Default for OverlayModel {
    fn default() -> Self {
        Self {
            anchor: OverlayAnchor::Center,
            width: OverlaySize::Percent(50),
            height: OverlaySize::Percent(50),
            offset_x: 0,
            offset_y: 0,
            clear: false,
            dim_backdrop: false,
            border: true,
            title: None,
        }
    }
}

impl OverlayModel {
    /// Set the overlay anchor.
    pub fn with_anchor(mut self, anchor: OverlayAnchor) -> Self {
        self.anchor = anchor;
        self
    }

    /// Set the overlay width.
    pub fn with_width(mut self, width: OverlaySize) -> Self {
        self.width = width;
        self
    }

    /// Set the overlay height.
    pub fn with_height(mut self, height: OverlaySize) -> Self {
        self.height = height;
        self
    }

    /// Set both x/y offsets.
    pub fn with_offsets(mut self, x: i16, y: i16) -> Self {
        self.offset_x = x;
        self.offset_y = y;
        self
    }

    /// Set the horizontal offset.
    pub fn with_offset_x(mut self, x: i16) -> Self {
        self.offset_x = x;
        self
    }

    /// Set the vertical offset.
    pub fn with_offset_y(mut self, y: i16) -> Self {
        self.offset_y = y;
        self
    }

    /// Enable or disable clearing the overlay region before drawing.
    pub fn with_clear(mut self, clear: bool) -> Self {
        self.clear = clear;
        self
    }

    /// Enable or disable backdrop styling outside the overlay rect.
    pub fn with_backdrop(mut self, dim_backdrop: bool) -> Self {
        self.dim_backdrop = dim_backdrop;
        self
    }

    /// Enable or disable border chrome.
    pub fn with_border(mut self, border: bool) -> Self {
        self.border = border;
        self
    }

    /// Set the overlay title.
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

/// Visual styling for an overlay frame.
#[derive(Debug, Clone)]
pub struct OverlayStyle {
    /// Style applied to the border chrome.
    pub border: Style,
    /// Style applied to the title text.
    pub title: Style,
    /// Style applied to viewport cells outside the overlay rect when enabled.
    pub backdrop: Style,
    /// Style applied to the returned inner content rect.
    pub fill: Style,
}

/// Computed layout returned by the overlay primitive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OverlayLayout {
    /// Full overlay rect including border/title chrome.
    pub outer: Rect,
    /// Child content rect after chrome is applied.
    pub inner: Rect,
}

/// Compute the overlay layout for a viewport without rendering it.
pub fn layout(viewport: Rect, model: &OverlayModel) -> OverlayLayout {
    let outer = compute_outer_rect(viewport, model);
    let inner = if model.border {
        ratatui::widgets::Block::new()
            .borders(ratatui::widgets::Borders::ALL)
            .inner(outer)
    } else {
        outer
    };

    OverlayLayout { outer, inner }
}

/// Render an overlay frame and return its computed layout.
pub fn frame(
    frame: &mut Frame,
    viewport: Rect,
    model: &OverlayModel,
    style: &OverlayStyle,
) -> OverlayLayout {
    render_frame(frame.buffer_mut(), viewport, model, style)
}

/// Render an overlay frame into a raw buffer and return its computed layout.
pub fn render_frame(
    buf: &mut Buffer,
    viewport: Rect,
    model: &OverlayModel,
    style: &OverlayStyle,
) -> OverlayLayout {
    let layout = layout(viewport, model);
    debug_assert!(layout.outer.width <= viewport.width);
    debug_assert!(layout.outer.height <= viewport.height);

    if viewport.width == 0 || viewport.height == 0 {
        return layout;
    }

    if model.dim_backdrop {
        paint::backdrop(buf, viewport, layout.outer, style.backdrop);
    }

    if model.clear && layout.outer.width > 0 && layout.outer.height > 0 {
        ratatui::widgets::Clear.render(layout.outer, buf);
    }

    if layout.inner.width > 0 && layout.inner.height > 0 {
        paint::rect(buf, layout.inner, style.fill);
    }

    if model.border {
        let mut block = ratatui::widgets::Block::new()
            .borders(ratatui::widgets::Borders::ALL)
            .border_style(style.border);

        if let Some(title) = &model.title {
            block = block.title(Line::from(Span::styled(title.clone(), style.title)));
        }

        block.render(layout.outer, buf);
    }

    layout
}

fn compute_outer_rect(viewport: Rect, model: &OverlayModel) -> Rect {
    if viewport.width == 0 || viewport.height == 0 {
        return Rect::new(viewport.x, viewport.y, 0, 0);
    }

    let width = model.width.resolve(viewport.width);
    let height = model.height.resolve(viewport.height);

    let base_x = match model.anchor {
        OverlayAnchor::Center | OverlayAnchor::Top | OverlayAnchor::Bottom => {
            viewport.x as i32 + ((viewport.width.saturating_sub(width)) / 2) as i32
        }
        OverlayAnchor::TopRight | OverlayAnchor::Right | OverlayAnchor::BottomRight => {
            rect_right(viewport) as i32 - width as i32
        }
        OverlayAnchor::BottomLeft | OverlayAnchor::Left | OverlayAnchor::TopLeft => {
            viewport.x as i32
        }
    };

    let base_y = match model.anchor {
        OverlayAnchor::Center | OverlayAnchor::Left | OverlayAnchor::Right => {
            viewport.y as i32 + ((viewport.height.saturating_sub(height)) / 2) as i32
        }
        OverlayAnchor::Bottom | OverlayAnchor::BottomLeft | OverlayAnchor::BottomRight => {
            rect_bottom(viewport) as i32 - height as i32
        }
        OverlayAnchor::Top | OverlayAnchor::TopLeft | OverlayAnchor::TopRight => viewport.y as i32,
    };

    let min_x = viewport.x as i32;
    let max_x = rect_right(viewport) as i32 - width as i32;
    let min_y = viewport.y as i32;
    let max_y = rect_bottom(viewport) as i32 - height as i32;

    let x = (base_x + model.offset_x as i32).clamp(min_x, max_x.max(min_x));
    let y = (base_y + model.offset_y as i32).clamp(min_y, max_y.max(min_y));

    Rect::new(x as u16, y as u16, width, height)
}

fn rect_right(rect: Rect) -> u16 {
    rect.x.saturating_add(rect.width)
}

fn rect_bottom(rect: Rect) -> u16 {
    rect.y.saturating_add(rect.height)
}
