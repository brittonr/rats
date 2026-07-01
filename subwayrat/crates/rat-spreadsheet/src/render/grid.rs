//! Cell painting helpers.

impl<'a> super::widget::Spreadsheet<'a> {
    pub(super) fn render_cells(
        &self,
        area: ratatui::layout::Rect,
        buf: &mut ratatui::buffer::Buffer,
        state: &super::model::SpreadsheetState,
    ) {
        let max_x = area.x.saturating_add(area.width);
        let max_y = area.y.saturating_add(area.height);
        let first_row = super::core::usize_from_public_count(state.scroll.offset_row);
        let first_col = super::core::usize_from_public_count(state.scroll.offset_col);

        for row in first_row..state.grid.row_count() {
            let y = area
                .y
                .saturating_add(super::core::u16_from_usize(row.saturating_sub(first_row)));
            if y >= max_y {
                break;
            }
            let row_ctx = RowCells {
                origin_x: area.x,
                max_x,
                y,
                offset_col: first_col,
                row,
            };
            self.render_row_cells(row_ctx, buf, state);
        }
    }

    fn render_row_cells(
        &self,
        row_ctx: RowCells,
        buf: &mut ratatui::buffer::Buffer,
        state: &super::model::SpreadsheetState,
    ) {
        let mut x = row_ctx.origin_x;
        for col in row_ctx.offset_col..state.grid.col_count() {
            let col_width = state.col_width_at(col);
            if x >= row_ctx.max_x {
                break;
            }
            let available_width = row_ctx.max_x.saturating_sub(x).min(col_width);
            if available_width > 0 {
                let cell_addr = crate::cell::CellAddr {
                    col,
                    row: row_ctx.row,
                };
                self.render_cell(
                    buf,
                    super::core::CellPaintParams {
                        x_cells: x,
                        y_cells: row_ctx.y,
                        width_cells: available_width,
                    },
                    cell_addr,
                    state.grid.get(cell_addr),
                    state,
                );
            }
            x = x.saturating_add(col_width);
        }

        while x < row_ctx.max_x {
            buf[(x, row_ctx.y)]
                .set_char(super::core::SPACE)
                .set_style(self.style.cell_style);
            x = x.saturating_add(super::core::HEADER_HEIGHT);
        }
    }

    fn render_cell(
        &self,
        buf: &mut ratatui::buffer::Buffer,
        params: super::core::CellPaintParams,
        addr: crate::cell::CellAddr,
        value: &crate::cell::CellValue,
        state: &super::model::SpreadsheetState,
    ) {
        let (content, right_align) = cell_content(addr, state.grid.get(addr), state);
        let style = self.cell_style(addr, value, state);
        let truncated = super::core::truncate_text(&content, params.width_cells);
        let content_chars = truncated.chars().collect::<Vec<_>>();
        let content_width = super::core::u16_from_usize(content_chars.len());
        let start_pos = if right_align && content_width < params.width_cells {
            params.width_cells.saturating_sub(content_width)
        } else {
            u16::default()
        };

        for i in u16::default()..params.width_cells {
            let cell_x = params.x_cells.saturating_add(i);
            let ch = if i >= start_pos {
                let relative = usize::from(i.saturating_sub(start_pos));
                content_chars
                    .get(relative)
                    .copied()
                    .unwrap_or(super::core::SPACE)
            } else {
                super::core::SPACE
            };
            buf[(cell_x, params.y_cells)].set_char(ch).set_style(style);
        }
    }

    fn cell_style(
        &self,
        addr: crate::cell::CellAddr,
        value: &crate::cell::CellValue,
        state: &super::model::SpreadsheetState,
    ) -> ratatui::style::Style {
        let mut style = if addr == state.cursor.position {
            if state.edit.editing {
                self.style.edit_style
            } else {
                self.style.cursor_style
            }
        } else {
            self.style.cell_style
        };

        if let crate::nav::Selection::Range(range) = crate::nav::get_selection(&state.cursor)
            && super::core::is_in_range(addr, range)
        {
            style = self.style.selection_style;
        }

        if let Some(ref callback) = state.style_callback
            && let Some(custom_style) = callback(addr, value)
        {
            style = custom_style;
        }
        style
    }
}

fn cell_content(
    addr: crate::cell::CellAddr,
    value: &crate::cell::CellValue,
    state: &super::model::SpreadsheetState,
) -> (String, bool) {
    if state.edit.editing && addr == state.cursor.position {
        let mut display = state.edit.buffer.clone();
        if state.edit.cursor_pos <= display.len() {
            display.insert(state.edit.cursor_pos, super::core::VISUAL_CURSOR);
        }
        (display, false)
    } else {
        super::core::format_cell_value(value)
    }
}

struct RowCells {
    origin_x: u16,
    max_x: u16,
    y: u16,
    offset_col: usize,
    row: usize,
}
