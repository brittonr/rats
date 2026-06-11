//! Title bar model, layout, and renderer.
//!
//! The model is pure state: label text, alignment, indicator labels, and the
//! currently focused indicator. Rendering is a thin shell around the pure
//! layout/truncation helpers in this module.

use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

const TITLE_BAR_ROW_HEIGHT: u16 = 1;
const INDICATOR_GAP: u16 = 1;
const ELLIPSIS: &str = "…";
const ELLIPSIS_WIDTH: usize = 1;

/// Horizontal title alignment inside the label region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TitleAlignment {
    /// Align the label to the left edge.
    #[default]
    Left,
    /// Center the label in the space left after right-aligned indicators.
    Center,
    /// Align the label against the indicator gap or right edge.
    Right,
}

/// Pure data model for a title bar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TitleBarModel {
    /// Main title text.
    pub label: String,
    /// Label alignment in the available label region.
    pub alignment: TitleAlignment,
    /// Right-aligned indicator labels such as minimize/maximize/close glyphs.
    pub indicators: Vec<String>,
    /// Focused indicator index, when indicator keyboard focus is active.
    pub focused_indicator: Option<usize>,
}

impl TitleBarModel {
    /// Create a title bar model with a label and no indicators.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            alignment: TitleAlignment::Left,
            indicators: Vec::new(),
            focused_indicator: None,
        }
    }

    /// Set the title label.
    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Set the label alignment.
    pub fn with_alignment(mut self, alignment: TitleAlignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// Set the right-aligned indicators.
    pub fn with_indicators<I, S>(mut self, indicators: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.indicators = indicators.into_iter().map(Into::into).collect();
        self.clamp_focus();
        self
    }

    /// Focus an indicator, clamping to the nearest valid index.
    pub fn with_focused_indicator(mut self, index: usize) -> Self {
        self.focus_indicator(index);
        self
    }

    /// Focus an indicator, clamping to the nearest valid index.
    pub fn focus_indicator(&mut self, index: usize) -> Option<usize> {
        let last_index = self.last_indicator_index()?;
        self.focused_indicator = Some(index.min(last_index));
        self.focused_indicator
    }

    /// Move indicator focus one step left, clamping at the first indicator.
    pub fn move_left(&mut self) -> Option<usize> {
        let last_index = self.last_indicator_index()?;
        self.focused_indicator = Some(match self.focused_indicator {
            Some(index) => index.saturating_sub(1),
            None => last_index,
        });
        self.focused_indicator
    }

    /// Move indicator focus one step right, clamping at the last indicator.
    pub fn move_right(&mut self) -> Option<usize> {
        let last_index = self.last_indicator_index()?;
        self.focused_indicator = Some(match self.focused_indicator {
            Some(index) => (index + 1).min(last_index),
            None => 0,
        });
        self.focused_indicator
    }

    /// Clear indicator focus.
    pub fn clear_focus(&mut self) {
        self.focused_indicator = None;
    }

    fn clamp_focus(&mut self) {
        let Some(index) = self.focused_indicator else {
            return;
        };
        self.focused_indicator = self.last_indicator_index().map(|last| index.min(last));
    }

    fn last_indicator_index(&self) -> Option<usize> {
        self.indicators.len().checked_sub(1)
    }
}

/// Visual style for a title bar.
#[derive(Debug, Clone)]
pub struct TitleBarStyle {
    /// Style used to fill the full title bar area.
    pub background: Style,
    /// Style applied to the label.
    pub label: Style,
    /// Style applied to non-focused indicators.
    pub indicator: Style,
    /// Style applied to the focused indicator.
    pub focused_indicator: Style,
}

impl Default for TitleBarStyle {
    fn default() -> Self {
        Self {
            background: Style::default().bg(Color::Blue),
            label: Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
            indicator: Style::default().fg(Color::Gray),
            focused_indicator: Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        }
    }
}

impl TitleBarStyle {
    /// Set the title bar background style.
    pub fn with_background(mut self, background: Style) -> Self {
        self.background = background;
        self
    }

    /// Set the title label style.
    pub fn with_label(mut self, label: Style) -> Self {
        self.label = label;
        self
    }

    /// Set the non-focused indicator style.
    pub fn with_indicator(mut self, indicator: Style) -> Self {
        self.indicator = indicator;
        self
    }

    /// Set the focused indicator style.
    pub fn with_focused_indicator(mut self, focused_indicator: Style) -> Self {
        self.focused_indicator = focused_indicator;
        self
    }
}

/// Layout information for one rendered indicator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TitleBarIndicatorLayout {
    /// Index into `TitleBarModel::indicators`.
    pub index: usize,
    /// Indicator rectangle.
    pub rect: Rect,
}

/// Computed title bar layout.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TitleBarLayout {
    /// Label rectangle after truncation and alignment.
    pub label: Rect,
    /// Label text after truncation.
    pub rendered_label: String,
    /// Right-aligned indicator rectangles.
    pub indicators: Vec<TitleBarIndicatorLayout>,
}

/// Compute title bar label and indicator layout without rendering.
pub fn compute_title_bar_layout(area: Rect, model: &TitleBarModel) -> TitleBarLayout {
    if area.width == 0 || area.height == 0 {
        return TitleBarLayout::default();
    }

    let indicators = compute_indicator_layouts(area, &model.indicators);
    let label_region_right = indicators
        .first()
        .map(|indicator| indicator.rect.x.saturating_sub(INDICATOR_GAP).max(area.x))
        .unwrap_or_else(|| rect_right(area));
    let label_region_width = label_region_right.saturating_sub(area.x);
    let rendered_label = truncate_to_width(&model.label, label_region_width);
    let rendered_label_width = text_width_u16(&rendered_label).min(label_region_width);
    let label_x = align_label_x(
        area.x,
        label_region_width,
        rendered_label_width,
        model.alignment,
    );

    TitleBarLayout {
        label: Rect::new(label_x, area.y, rendered_label_width, TITLE_BAR_ROW_HEIGHT),
        rendered_label,
        indicators,
    }
}

/// Render a title bar and return the computed layout.
pub fn render_title_bar(
    frame: &mut Frame,
    area: Rect,
    model: &TitleBarModel,
    style: &TitleBarStyle,
) -> TitleBarLayout {
    let layout = compute_title_bar_layout(area, model);

    if area.width == 0 || area.height == 0 {
        return layout;
    }

    let buffer = frame.buffer_mut();
    fill_area(buffer, area, style.background);

    if !layout.rendered_label.is_empty() {
        buffer.set_string(
            layout.label.x,
            layout.label.y,
            layout.rendered_label.as_str(),
            style.label.patch(style.background),
        );
    }

    for indicator in &layout.indicators {
        let indicator_style = if model.focused_indicator == Some(indicator.index) {
            style.focused_indicator
        } else {
            style.indicator
        };
        buffer.set_string(
            indicator.rect.x,
            indicator.rect.y,
            model.indicators[indicator.index].as_str(),
            indicator_style.patch(style.background),
        );
    }

    layout
}

fn compute_indicator_layouts(area: Rect, indicators: &[String]) -> Vec<TitleBarIndicatorLayout> {
    if area.width == 0 || area.height == 0 {
        return Vec::new();
    }

    let mut cursor_right = rect_right(area);
    let mut layouts = Vec::with_capacity(indicators.len());

    for (index, label) in indicators.iter().enumerate().rev() {
        let width = text_width_u16(label);
        if width == 0 {
            continue;
        }

        let remaining = cursor_right.saturating_sub(area.x);
        if width > remaining {
            break;
        }

        let x = cursor_right - width;
        layouts.push(TitleBarIndicatorLayout {
            index,
            rect: Rect::new(x, area.y, width, TITLE_BAR_ROW_HEIGHT),
        });
        cursor_right = x.saturating_sub(INDICATOR_GAP).max(area.x);
    }

    layouts.reverse();
    layouts
}

fn align_label_x(
    label_region_x: u16,
    label_region_width: u16,
    label_width: u16,
    alignment: TitleAlignment,
) -> u16 {
    match alignment {
        TitleAlignment::Left => label_region_x,
        TitleAlignment::Center => {
            label_region_x + label_region_width.saturating_sub(label_width) / 2
        }
        TitleAlignment::Right => label_region_x + label_region_width.saturating_sub(label_width),
    }
}

fn truncate_to_width(text: &str, max_width: u16) -> String {
    let max_width = usize::from(max_width);
    if UnicodeWidthStr::width(text) <= max_width {
        return text.to_string();
    }

    if max_width == 0 {
        return String::new();
    }

    if max_width <= ELLIPSIS_WIDTH {
        return ELLIPSIS.to_string();
    }

    let content_width = max_width - ELLIPSIS_WIDTH;
    let mut used_width = 0usize;
    let mut truncated = String::new();

    for character in text.chars() {
        let character_width = UnicodeWidthChar::width(character).unwrap_or(0);
        if used_width + character_width > content_width {
            break;
        }
        used_width += character_width;
        truncated.push(character);
    }

    truncated.push_str(ELLIPSIS);
    truncated
}

fn text_width_u16(text: &str) -> u16 {
    let width = UnicodeWidthStr::width(text);
    width.min(usize::from(u16::MAX)) as u16
}

fn fill_area(buffer: &mut Buffer, area: Rect, style: Style) {
    for y in area.y..rect_bottom(area) {
        for x in area.x..rect_right(area) {
            buffer[(x, y)].set_char(' ').set_style(style);
        }
    }
}

fn rect_right(rect: Rect) -> u16 {
    rect.x.saturating_add(rect.width)
}

fn rect_bottom(rect: Rect) -> u16 {
    rect.y.saturating_add(rect.height)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    const ORIGIN: u16 = 0;
    const ROW: u16 = 0;
    const TITLE_BAR_HEIGHT: u16 = 1;
    const NARROW_WIDTH: u16 = 4;
    const STANDARD_WIDTH: u16 = 20;
    const RENDER_WIDTH: u16 = 12;
    const FIRST_INDICATOR: usize = 0;
    const SECOND_INDICATOR: usize = 1;
    const THIRD_INDICATOR: usize = 2;
    const EXPECTED_CENTERED_LABEL_X: u16 = 6;
    const EXPECTED_FIRST_INDICATOR_X: u16 = 15;
    const LAST_RENDER_COLUMN: u16 = RENDER_WIDTH - 1;

    #[test]
    fn focus_movement_clamps_at_indicator_boundaries() {
        let mut model = TitleBarModel::new("App").with_indicators(["−", "□", "×"]);

        assert_eq!(model.move_right(), Some(FIRST_INDICATOR));
        assert_eq!(model.move_right(), Some(SECOND_INDICATOR));
        assert_eq!(model.move_right(), Some(THIRD_INDICATOR));
        assert_eq!(model.move_right(), Some(THIRD_INDICATOR));
        assert_eq!(model.move_left(), Some(SECOND_INDICATOR));

        model.clear_focus();
        assert_eq!(model.focused_indicator, None);
        assert_eq!(model.move_left(), Some(THIRD_INDICATOR));
    }

    #[test]
    fn focus_on_empty_indicator_list_stays_empty() {
        let mut model = TitleBarModel::new("App");

        assert_eq!(model.move_right(), None);
        assert_eq!(model.move_left(), None);
        assert_eq!(model.focus_indicator(THIRD_INDICATOR), None);
        assert_eq!(model.focused_indicator, None);
    }

    #[test]
    fn label_truncates_to_available_width() {
        let area = Rect::new(ORIGIN, ROW, NARROW_WIDTH, TITLE_BAR_HEIGHT);
        let model = TitleBarModel::new("abcdef");

        let layout = compute_title_bar_layout(area, &model);

        assert_eq!(layout.rendered_label, "abc…");
        assert_eq!(
            layout.label,
            Rect::new(ORIGIN, ROW, NARROW_WIDTH, TITLE_BAR_HEIGHT)
        );
    }

    #[test]
    fn center_alignment_reserves_right_aligned_indicators() {
        let area = Rect::new(ORIGIN, ROW, STANDARD_WIDTH, TITLE_BAR_HEIGHT);
        let model = TitleBarModel::new("Hi")
            .with_alignment(TitleAlignment::Center)
            .with_indicators(["−", "□", "×"]);

        let layout = compute_title_bar_layout(area, &model);

        assert_eq!(layout.rendered_label, "Hi");
        assert_eq!(layout.label.x, EXPECTED_CENTERED_LABEL_X);
        assert_eq!(layout.indicators.len(), 3);
        assert_eq!(
            layout.indicators[FIRST_INDICATOR].rect.x,
            EXPECTED_FIRST_INDICATOR_X
        );
    }

    #[test]
    fn focused_indicator_uses_focused_style_when_rendered() {
        let model = TitleBarModel::new("App")
            .with_indicators(["×"])
            .with_focused_indicator(FIRST_INDICATOR);
        let style =
            TitleBarStyle::default().with_focused_indicator(Style::default().fg(Color::Red));

        let buffer = render_to_buffer(RENDER_WIDTH, &model, &style);

        assert_eq!(buffer[(LAST_RENDER_COLUMN, ROW)].symbol(), "×");
        assert_eq!(buffer[(LAST_RENDER_COLUMN, ROW)].fg, Color::Red);
    }

    #[test]
    fn zero_sized_area_returns_empty_layout() {
        let area = Rect::new(ORIGIN, ROW, ORIGIN, TITLE_BAR_HEIGHT);
        let model = TitleBarModel::new("App").with_indicators(["×"]);

        let layout = compute_title_bar_layout(area, &model);

        assert_eq!(layout.rendered_label, "");
        assert_eq!(layout.label.width, 0);
        assert!(layout.indicators.is_empty());
    }

    fn render_to_buffer(width: u16, model: &TitleBarModel, style: &TitleBarStyle) -> Buffer {
        let backend = TestBackend::new(width, TITLE_BAR_HEIGHT);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                let area = frame.area();
                render_title_bar(frame, area, model, style);
            })
            .unwrap();
        terminal.backend().buffer().clone()
    }
}
