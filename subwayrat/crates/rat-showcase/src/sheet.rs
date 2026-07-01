//! Pure spreadsheet hit helpers for the showcase shell.

const ROW_HEADER_WIDTH_CELLS: u16 = 4;
const SPREADSHEET_CHROME_HEIGHT_CELLS: u16 = 2;
const COLUMN_HEADER_HEIGHT_CELLS: u16 = 1;
const CELL_SEPARATOR_WIDTH_CELLS: usize = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct HitInput {
    pub(crate) x_cells: u16,
    pub(crate) y_cells: u16,
    pub(crate) area_x_cells: u16,
    pub(crate) area_y_cells: u16,
    pub(crate) scroll_col: u64,
    pub(crate) scroll_row: u64,
    pub(crate) default_col_width: u16,
    pub(crate) col_count: usize,
    pub(crate) row_count: usize,
}

pub(crate) fn cell_for_hit(input: HitInput) -> Option<rat_spreadsheet::CellAddr> {
    let grid_origin_x = input.area_x_cells.saturating_add(ROW_HEADER_WIDTH_CELLS);
    let grid_origin_y = input
        .area_y_cells
        .saturating_add(SPREADSHEET_CHROME_HEIGHT_CELLS)
        .saturating_add(COLUMN_HEADER_HEIGHT_CELLS);
    debug_assert!(input.col_count <= max_public_index());
    debug_assert!(input.row_count <= max_public_index());
    if input.x_cells < grid_origin_x || input.y_cells < grid_origin_y {
        return None;
    }
    let column_stride = usize::from(defaulted_col_width(input.default_col_width))
        .saturating_add(CELL_SEPARATOR_WIDTH_CELLS);
    let col_delta = usize::from(input.x_cells.saturating_sub(grid_origin_x)) / column_stride;
    let row_delta = usize::from(input.y_cells.saturating_sub(grid_origin_y));
    let col = public_index_to_usize(input.scroll_col).saturating_add(col_delta);
    let row = public_index_to_usize(input.scroll_row).saturating_add(row_delta);
    if col < input.col_count && row < input.row_count {
        Some(rat_spreadsheet::CellAddr { col, row })
    } else {
        None
    }
}

fn defaulted_col_width(default_col_width: u16) -> u16 {
    default_col_width.max(CELL_SEPARATOR_WIDTH_CELLS as u16)
}

fn public_index_to_usize(value: u64) -> usize {
    match usize::try_from(value) {
        Ok(converted) => converted,
        Err(_) => max_public_index(),
    }
}

fn max_public_index() -> usize {
    usize::from(u16::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA_X: u16 = 10;
    const AREA_Y: u16 = 20;
    const FIRST_GRID_X: u16 = AREA_X + ROW_HEADER_WIDTH_CELLS;
    const FIRST_GRID_Y: u16 = AREA_Y + SPREADSHEET_CHROME_HEIGHT_CELLS + COLUMN_HEADER_HEIGHT_CELLS;
    const DEFAULT_COL_WIDTH: u16 = 6;
    const COL_COUNT: usize = 4;
    const ROW_COUNT: usize = 3;
    const SCROLLED_COL: u64 = 2;
    const SCROLLED_ROW: u64 = 1;
    const SECOND_VISIBLE_COLUMN_X: u16 = FIRST_GRID_X + DEFAULT_COL_WIDTH + 1;
    const SECOND_VISIBLE_ROW_Y: u16 = FIRST_GRID_Y + 1;
    const EXPECTED_SCROLLED_COL: usize = 3;
    const EXPECTED_SCROLLED_ROW: usize = 2;
    const OUT_OF_BOUNDS_COL_COUNT: usize = 1;
    const OUT_OF_BOUNDS_ROW_COUNT: usize = 1;

    #[test]
    fn hit_inside_grid_returns_scrolled_cell_address() {
        let addr = cell_for_hit(HitInput {
            x_cells: SECOND_VISIBLE_COLUMN_X,
            y_cells: SECOND_VISIBLE_ROW_Y,
            area_x_cells: AREA_X,
            area_y_cells: AREA_Y,
            scroll_col: SCROLLED_COL,
            scroll_row: SCROLLED_ROW,
            default_col_width: DEFAULT_COL_WIDTH,
            col_count: COL_COUNT,
            row_count: ROW_COUNT,
        });

        assert_eq!(
            addr,
            Some(rat_spreadsheet::CellAddr {
                col: EXPECTED_SCROLLED_COL,
                row: EXPECTED_SCROLLED_ROW,
            })
        );
    }

    #[test]
    fn header_or_out_of_bounds_hit_returns_none() {
        let header_hit = cell_for_hit(HitInput {
            x_cells: AREA_X,
            y_cells: FIRST_GRID_Y,
            area_x_cells: AREA_X,
            area_y_cells: AREA_Y,
            scroll_col: u64::default(),
            scroll_row: u64::default(),
            default_col_width: DEFAULT_COL_WIDTH,
            col_count: COL_COUNT,
            row_count: ROW_COUNT,
        });
        let out_of_bounds_hit = cell_for_hit(HitInput {
            x_cells: SECOND_VISIBLE_COLUMN_X,
            y_cells: SECOND_VISIBLE_ROW_Y,
            area_x_cells: AREA_X,
            area_y_cells: AREA_Y,
            scroll_col: SCROLLED_COL,
            scroll_row: SCROLLED_ROW,
            default_col_width: DEFAULT_COL_WIDTH,
            col_count: OUT_OF_BOUNDS_COL_COUNT,
            row_count: OUT_OF_BOUNDS_ROW_COUNT,
        });

        assert_eq!(header_hit, None);
        assert_eq!(out_of_bounds_hit, None);
    }
}
