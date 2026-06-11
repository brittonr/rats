//! Split pane model, region computation, and divider renderer.
//!
//! Split panes divide a parent `Rect` into two child regions separated by a
//! one-cell divider. The computation is pure and clamps divider offsets through
//! minimum pane sizes.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};

const DEFAULT_SPLIT_RATIO: f64 = 0.5;
const DIVIDER_THICKNESS: u16 = 1;
const DEFAULT_MIN_PANE_SIZE: u16 = 0;
const DEFAULT_DIVIDER_CHAR: char = '│';
const HORIZONTAL_DIVIDER_CHAR: char = '│';
const VERTICAL_DIVIDER_CHAR: char = '─';

/// Split orientation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SplitOrientation {
    /// Split left/right with a vertical divider.
    #[default]
    Horizontal,
    /// Split top/bottom with a horizontal divider.
    Vertical,
}

/// Divider position before min-size clamping.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DividerPos {
    /// Fraction of available pane space, clamped to `0.0..=1.0`.
    Ratio(f64),
    /// Fixed cells from the left/top edge.
    FromStart(u16),
    /// Fixed cells from the right/bottom edge.
    FromEnd(u16),
}

impl Default for DividerPos {
    fn default() -> Self {
        Self::Ratio(DEFAULT_SPLIT_RATIO)
    }
}

/// Pure split pane state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplitPaneModel {
    /// Divider position.
    pub divider: DividerPos,
    /// Split orientation.
    pub orientation: SplitOrientation,
    /// Minimum first pane size.
    pub min_first: u16,
    /// Minimum second pane size.
    pub min_second: u16,
}

impl Default for SplitPaneModel {
    fn default() -> Self {
        Self {
            divider: DividerPos::default(),
            orientation: SplitOrientation::Horizontal,
            min_first: DEFAULT_MIN_PANE_SIZE,
            min_second: DEFAULT_MIN_PANE_SIZE,
        }
    }
}

impl SplitPaneModel {
    /// Create a split pane with a divider position.
    pub fn new(divider: DividerPos) -> Self {
        Self {
            divider,
            ..Self::default()
        }
    }

    /// Set divider position.
    pub fn with_divider(mut self, divider: DividerPos) -> Self {
        self.divider = divider;
        self
    }

    /// Set orientation.
    pub fn with_orientation(mut self, orientation: SplitOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Set minimum pane sizes.
    pub fn with_min_sizes(mut self, min_first: u16, min_second: u16) -> Self {
        self.min_first = min_first;
        self.min_second = min_second;
        self
    }

    /// Move the divider by `delta` cells within `total_len`, returning the new offset.
    pub fn move_divider(&mut self, delta: i16, total_len: u16) -> u16 {
        let current = resolve_divider_offset(total_len, self);
        let moved = if delta.is_negative() {
            current.saturating_sub(delta.unsigned_abs())
        } else {
            current.saturating_add(delta as u16)
        };
        let clamped = clamp_divider_offset(
            moved,
            pane_space(total_len),
            self.min_first,
            self.min_second,
        );
        self.divider = DividerPos::FromStart(clamped);
        clamped
    }
}

/// Visual style for split pane dividers.
#[derive(Debug, Clone, Copy)]
pub struct SplitPaneStyle {
    /// Divider character. Use `default_for_orientation` for orientation-specific glyphs.
    pub divider_char: char,
    /// Divider style.
    pub divider: Style,
}

impl Default for SplitPaneStyle {
    fn default() -> Self {
        Self {
            divider_char: DEFAULT_DIVIDER_CHAR,
            divider: Style::default().fg(Color::Gray),
        }
    }
}

impl SplitPaneStyle {
    /// Create a style with the conventional divider character for an orientation.
    pub fn default_for_orientation(orientation: SplitOrientation) -> Self {
        Self {
            divider_char: match orientation {
                SplitOrientation::Horizontal => HORIZONTAL_DIVIDER_CHAR,
                SplitOrientation::Vertical => VERTICAL_DIVIDER_CHAR,
            },
            ..Self::default()
        }
    }

    /// Set divider character.
    pub fn with_divider_char(mut self, divider_char: char) -> Self {
        self.divider_char = divider_char;
        self
    }

    /// Set divider style.
    pub fn with_divider(mut self, divider: Style) -> Self {
        self.divider = divider;
        self
    }
}

/// Computed split pane regions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SplitRegions {
    /// First child region (left/top).
    pub first: Rect,
    /// Divider region.
    pub divider: Rect,
    /// Second child region (right/bottom).
    pub second: Rect,
}

/// Compute split pane regions without rendering.
pub fn compute_split_regions(area: Rect, model: &SplitPaneModel) -> SplitRegions {
    let total_len = primary_len(area, model.orientation);
    if total_len == 0 || area.width == 0 || area.height == 0 {
        return SplitRegions::default();
    }

    let content_len = pane_space(total_len);
    let first_len = resolve_divider_offset(total_len, model);
    let second_len = content_len.saturating_sub(first_len);

    match model.orientation {
        SplitOrientation::Horizontal => {
            let divider_x = area.x.saturating_add(first_len);
            SplitRegions {
                first: Rect::new(area.x, area.y, first_len, area.height),
                divider: Rect::new(
                    divider_x,
                    area.y,
                    DIVIDER_THICKNESS.min(area.width),
                    area.height,
                ),
                second: Rect::new(
                    divider_x.saturating_add(DIVIDER_THICKNESS),
                    area.y,
                    second_len,
                    area.height,
                ),
            }
        }
        SplitOrientation::Vertical => {
            let divider_y = area.y.saturating_add(first_len);
            SplitRegions {
                first: Rect::new(area.x, area.y, area.width, first_len),
                divider: Rect::new(
                    area.x,
                    divider_y,
                    area.width,
                    DIVIDER_THICKNESS.min(area.height),
                ),
                second: Rect::new(
                    area.x,
                    divider_y.saturating_add(DIVIDER_THICKNESS),
                    area.width,
                    second_len,
                ),
            }
        }
    }
}

/// Render a split pane divider and return child regions.
pub fn render_split_pane(
    frame: &mut Frame,
    area: Rect,
    model: &SplitPaneModel,
    style: &SplitPaneStyle,
) -> SplitRegions {
    let regions = compute_split_regions(area, model);

    if regions.divider.width == 0 || regions.divider.height == 0 {
        return regions;
    }

    let buffer = frame.buffer_mut();
    for y in regions.divider.y..rect_bottom(regions.divider) {
        for x in regions.divider.x..rect_right(regions.divider) {
            buffer[(x, y)]
                .set_char(style.divider_char)
                .set_style(style.divider);
        }
    }

    regions
}

fn resolve_divider_offset(total_len: u16, model: &SplitPaneModel) -> u16 {
    let content_len = pane_space(total_len);
    let raw = match model.divider {
        DividerPos::Ratio(ratio) => {
            let ratio = ratio.clamp(0.0, 1.0);
            (f64::from(content_len) * ratio).round() as u16
        }
        DividerPos::FromStart(offset) => offset.min(content_len),
        DividerPos::FromEnd(offset) => content_len.saturating_sub(offset.min(content_len)),
    };
    clamp_divider_offset(raw, content_len, model.min_first, model.min_second)
}

fn clamp_divider_offset(raw: u16, content_len: u16, min_first: u16, min_second: u16) -> u16 {
    if min_first.saturating_add(min_second) > content_len {
        return min_first.min(content_len);
    }

    raw.clamp(min_first, content_len.saturating_sub(min_second))
}

fn pane_space(total_len: u16) -> u16 {
    total_len.saturating_sub(DIVIDER_THICKNESS)
}

fn primary_len(area: Rect, orientation: SplitOrientation) -> u16 {
    match orientation {
        SplitOrientation::Horizontal => area.width,
        SplitOrientation::Vertical => area.height,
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

    const AREA_X: u16 = 0;
    const AREA_Y: u16 = 0;
    const HORIZONTAL_WIDTH: u16 = 101;
    const HORIZONTAL_HEIGHT: u16 = 10;
    const VERTICAL_WIDTH: u16 = 10;
    const VERTICAL_HEIGHT: u16 = 101;
    const HALF_PANE_SIZE: u16 = 50;
    const FROM_START_SIZE: u16 = 30;
    const FROM_END_SIZE: u16 = 20;
    const FROM_END_FIRST_SIZE: u16 = 80;
    const MIN_FIRST: u16 = 10;
    const MIN_SECOND: u16 = 10;
    const TOO_SMALL_FIRST: u16 = 1;
    const TOO_LARGE_FIRST: u16 = 95;
    const CONFLICT_WIDTH: u16 = 11;
    const CONFLICT_MIN: u16 = 8;
    const CONFLICT_SECOND_SIZE: u16 = 2;
    const MOVE_TOTAL_LEN: u16 = 11;
    const MOVE_START: u16 = 5;
    const MOVE_DELTA_LARGE: i16 = 99;
    const MOVE_DELTA_NEGATIVE_LARGE: i16 = -99;
    const MOVE_MIN: u16 = 2;
    const MOVE_MAX: u16 = 8;
    const DIVIDER_X: u16 = HALF_PANE_SIZE;
    const DIVIDER_Y: u16 = HALF_PANE_SIZE;

    #[test]
    fn ratio_computation_splits_available_pane_space() {
        let model = SplitPaneModel::new(DividerPos::Ratio(DEFAULT_SPLIT_RATIO));
        let regions = compute_split_regions(horizontal_area(), &model);

        assert_eq!(regions.first.width, HALF_PANE_SIZE);
        assert_eq!(regions.divider.x, DIVIDER_X);
        assert_eq!(regions.second.width, HALF_PANE_SIZE);
    }

    #[test]
    fn fixed_from_start_and_from_end_positions_are_supported() {
        let from_start = SplitPaneModel::new(DividerPos::FromStart(FROM_START_SIZE));
        let from_end = SplitPaneModel::new(DividerPos::FromEnd(FROM_END_SIZE));

        assert_eq!(
            compute_split_regions(horizontal_area(), &from_start)
                .first
                .width,
            FROM_START_SIZE
        );
        assert_eq!(
            compute_split_regions(horizontal_area(), &from_end)
                .first
                .width,
            FROM_END_FIRST_SIZE
        );
    }

    #[test]
    fn min_sizes_clamp_divider_position() {
        let too_small = SplitPaneModel::new(DividerPos::FromStart(TOO_SMALL_FIRST))
            .with_min_sizes(MIN_FIRST, MIN_SECOND);
        let too_large = SplitPaneModel::new(DividerPos::FromStart(TOO_LARGE_FIRST))
            .with_min_sizes(MIN_FIRST, MIN_SECOND);

        assert_eq!(
            compute_split_regions(horizontal_area(), &too_small)
                .first
                .width,
            MIN_FIRST
        );
        assert_eq!(
            compute_split_regions(horizontal_area(), &too_large)
                .first
                .width,
            FROM_END_FIRST_SIZE + MIN_SECOND
        );
    }

    #[test]
    fn conflicting_minimums_prioritize_first_minimum_when_possible() {
        let area = Rect::new(AREA_X, AREA_Y, CONFLICT_WIDTH, HORIZONTAL_HEIGHT);
        let model = SplitPaneModel::new(DividerPos::FromStart(TOO_SMALL_FIRST))
            .with_min_sizes(CONFLICT_MIN, CONFLICT_MIN);

        let regions = compute_split_regions(area, &model);

        assert_eq!(regions.first.width, CONFLICT_MIN);
        assert_eq!(regions.second.width, CONFLICT_SECOND_SIZE);
    }

    #[test]
    fn move_divider_clamps_to_min_sizes() {
        let mut model = SplitPaneModel::new(DividerPos::FromStart(MOVE_START))
            .with_min_sizes(MOVE_MIN, MOVE_MIN);

        assert_eq!(
            model.move_divider(MOVE_DELTA_LARGE, MOVE_TOTAL_LEN),
            MOVE_MAX
        );
        assert_eq!(
            model.move_divider(MOVE_DELTA_NEGATIVE_LARGE, MOVE_TOTAL_LEN),
            MOVE_MIN
        );
    }

    #[test]
    fn vertical_split_computes_top_and_bottom_regions() {
        let model = SplitPaneModel::new(DividerPos::Ratio(DEFAULT_SPLIT_RATIO))
            .with_orientation(SplitOrientation::Vertical);

        let regions = compute_split_regions(vertical_area(), &model);

        assert_eq!(regions.first.height, HALF_PANE_SIZE);
        assert_eq!(regions.divider.y, DIVIDER_Y);
        assert_eq!(regions.second.height, HALF_PANE_SIZE);
    }

    #[test]
    fn render_draws_divider_character() {
        let model = SplitPaneModel::new(DividerPos::Ratio(DEFAULT_SPLIT_RATIO));
        let style = SplitPaneStyle::default_for_orientation(SplitOrientation::Horizontal);

        let buffer = render_to_buffer(horizontal_area(), &model, &style);

        assert_eq!(
            buffer[(DIVIDER_X, AREA_Y)].symbol(),
            HORIZONTAL_DIVIDER_CHAR.to_string()
        );
    }

    #[test]
    fn zero_sized_area_returns_empty_regions() {
        let area = Rect::new(AREA_X, AREA_Y, 0, HORIZONTAL_HEIGHT);
        let model = SplitPaneModel::default();

        assert_eq!(compute_split_regions(area, &model), SplitRegions::default());
    }

    fn horizontal_area() -> Rect {
        Rect::new(AREA_X, AREA_Y, HORIZONTAL_WIDTH, HORIZONTAL_HEIGHT)
    }

    fn vertical_area() -> Rect {
        Rect::new(AREA_X, AREA_Y, VERTICAL_WIDTH, VERTICAL_HEIGHT)
    }

    fn render_to_buffer(
        area: Rect,
        model: &SplitPaneModel,
        style: &SplitPaneStyle,
    ) -> ratatui::buffer::Buffer {
        let backend = TestBackend::new(area.width, area.height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                render_split_pane(frame, area, model, style);
            })
            .unwrap();
        terminal.backend().buffer().clone()
    }
}
