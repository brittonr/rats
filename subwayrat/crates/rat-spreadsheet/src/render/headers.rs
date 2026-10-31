//! Header and row-number painting helpers.

impl<'a> super::widget::Spreadsheet<'a> {
    pub(super) fn render_column_headers(
        &self,
        area: ratatui::layout::Rect,
        buf: &mut ratatui::buffer::Buffer,
        state: &super::model::SpreadsheetState,
        row_number_width: u16,
    ) {
        let header_y = area.y;
        let mut x = area.x.saturating_add(row_number_width);
        let max_x = area.x.saturating_add(area.width);
        let first_col = state.scroll.offset_col.host();

        for col in first_col..state.grid.col_count().host() {
            let col_width = state.col_width_at(crate::ColumnIndex::from_host(col));
            if x >= max_x {
                break;
            }
            let available_width = max_x.saturating_sub(x).min(col_width);
            if available_width > 0 {
                let text = HeaderText {
                    x,
                    y: header_y,
                    max_x,
                    width: available_width,
                    col,
                };
                self.paint_header_text(buf, text);
            }
            x = x.saturating_add(col_width);
        }

        while x < max_x {
            buf[(x, header_y)]
                .set_char(super::core::SPACE)
                .set_style(self.style.header_style);
            x = x.saturating_add(super::core::HEADER_HEIGHT);
        }
    }

    fn paint_header_text(&self, buf: &mut ratatui::buffer::Buffer, text: HeaderText) {
        let header_text = super::core::col_name(text.col);
        let truncated = super::core::truncate_text(&header_text, text.width);
        let truncated_width = super::core::text_width(&truncated);

        for (i, ch) in truncated.chars().enumerate() {
            let cell_x = text.x.saturating_add(super::core::u16_from_usize(i));
            if cell_x < text.max_x {
                buf[(cell_x, text.y)]
                    .set_char(ch)
                    .set_style(self.style.header_style);
            }
        }

        for i in truncated_width..text.width {
            let cell_x = text.x.saturating_add(i);
            if cell_x < text.max_x {
                buf[(cell_x, text.y)]
                    .set_char(super::core::SPACE)
                    .set_style(self.style.header_style);
            }
        }
    }

    pub(super) fn render_row_numbers(
        &self,
        area: ratatui::layout::Rect,
        buf: &mut ratatui::buffer::Buffer,
        state: &super::model::SpreadsheetState,
        header_height: u16,
    ) {
        let max_y = area.y.saturating_add(area.height);
        // The gutter never paints past the area, however narrow it is.
        let row_number_width =
            super::core::calculate_row_number_width(state.grid.row_count().host()).min(area.width);
        let first_row = state.scroll.offset_row.host();

        for row in first_row..state.grid.row_count().host() {
            let y = area
                .y
                .saturating_add(header_height)
                .saturating_add(super::core::u16_from_usize(row.saturating_sub(first_row)));
            if y >= max_y {
                break;
            }
            self.paint_row_number(buf, area.x, y, row_number_width, row);
        }

        for x in area.x..area.x.saturating_add(row_number_width) {
            buf[(x, area.y)]
                .set_char(super::core::SPACE)
                .set_style(self.style.header_style);
        }
    }

    fn paint_row_number(
        &self,
        buf: &mut ratatui::buffer::Buffer,
        origin_x: u16,
        y: u16,
        row_number_width: u16,
        row: usize,
    ) {
        let row_text = row
            .saturating_add(super::core::ROW_NUMBER_DISPLAY_OFFSET)
            .to_string();
        let truncated = super::core::truncate_text(&row_text, row_number_width);
        let start_x = super::core::right_aligned_start(super::core::HorizontalSpan {
            origin_x_cells: origin_x,
            cell_width: row_number_width,
            content_width: super::core::text_width(&truncated),
        });

        for (i, ch) in truncated.chars().enumerate() {
            let x = start_x.saturating_add(super::core::u16_from_usize(i));
            if x < origin_x.saturating_add(row_number_width) {
                buf[(x, y)].set_char(ch).set_style(self.style.header_style);
            }
        }

        for x in origin_x..start_x {
            buf[(x, y)]
                .set_char(super::core::SPACE)
                .set_style(self.style.header_style);
        }
    }
}

struct HeaderText {
    x: u16,
    y: u16,
    max_x: u16,
    width: u16,
    col: usize,
}
