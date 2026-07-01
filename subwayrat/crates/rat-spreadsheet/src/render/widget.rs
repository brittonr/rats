//! Ratatui widget shell for spreadsheet rendering.

/// The main spreadsheet widget
pub struct Spreadsheet<'a> {
    block: Option<ratatui::widgets::Block<'a>>,
    pub(super) style: super::theme::SpreadsheetStyle,
}

impl<'a> Spreadsheet<'a> {
    /// Create a new spreadsheet widget
    pub fn new() -> Self {
        Self {
            block: None,
            style: super::theme::SpreadsheetStyle::default(),
        }
    }

    /// Set the border block
    pub fn block(mut self, block: ratatui::widgets::Block<'a>) -> Self {
        self.block = Some(block);
        self
    }

    /// Set the style
    pub fn style(mut self, style: super::theme::SpreadsheetStyle) -> Self {
        self.style = style;
        self
    }
}

impl<'a> Default for Spreadsheet<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> ratatui::widgets::StatefulWidget for Spreadsheet<'a> {
    type State = super::model::SpreadsheetState;

    fn render(
        self,
        area: ratatui::layout::Rect,
        buf: &mut ratatui::buffer::Buffer,
        state: &mut Self::State,
    ) {
        let area = if let Some(ref block) = self.block {
            let inner = block.inner(area);
            ratatui::widgets::Widget::render(block, area, buf);
            inner
        } else {
            area
        };

        if area.width == 0 || area.height == 0 {
            return;
        }

        let row_number_width = super::core::calculate_row_number_width(state.grid.row_count());
        let cells_area = ratatui::layout::Rect {
            x: area.x.saturating_add(row_number_width),
            y: area.y.saturating_add(super::core::HEADER_HEIGHT),
            width: area.width.saturating_sub(row_number_width),
            height: area.height.saturating_sub(super::core::HEADER_HEIGHT),
        };

        state.scroll.visible_cols = u64::from(cells_area.width);
        state.scroll.visible_rows = u64::from(cells_area.height);

        self.render_column_headers(area, buf, state, row_number_width);
        self.render_row_numbers(area, buf, state, super::core::HEADER_HEIGHT);
        self.render_cells(cells_area, buf, state);
    }
}
