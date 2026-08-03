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
    pub(crate) scroll_col: rat_spreadsheet::ColumnIndex,
    pub(crate) scroll_row: rat_spreadsheet::RowIndex,
    pub(crate) default_col_width: u16,
    pub(crate) col_count: rat_spreadsheet::ColumnCount,
    pub(crate) row_count: rat_spreadsheet::RowCount,
}

pub(crate) fn cell_for_hit(input: HitInput) -> Option<rat_spreadsheet::CellAddr> {
    let grid_origin_x = input.area_x_cells.saturating_add(ROW_HEADER_WIDTH_CELLS);
    let grid_origin_y = input
        .area_y_cells
        .saturating_add(SPREADSHEET_CHROME_HEIGHT_CELLS)
        .saturating_add(COLUMN_HEADER_HEIGHT_CELLS);
    if input.x_cells < grid_origin_x || input.y_cells < grid_origin_y {
        return None;
    }
    let column_stride = usize::from(defaulted_col_width(input.default_col_width))
        .saturating_add(CELL_SEPARATOR_WIDTH_CELLS);
    let col_delta = usize::from(input.x_cells.saturating_sub(grid_origin_x)) / column_stride;
    let row_delta = usize::from(input.y_cells.saturating_sub(grid_origin_y));
    let col_delta = rat_spreadsheet::ColumnCount::try_from(u64::try_from(col_delta).ok()?).ok()?;
    let row_delta = rat_spreadsheet::RowCount::try_from(u64::try_from(row_delta).ok()?).ok()?;
    let col = input.scroll_col.checked_add_count(col_delta)?;
    let row = input.scroll_row.checked_add_count(row_delta)?;
    (col.is_within(input.col_count) && row.is_within(input.row_count))
        .then_some(rat_spreadsheet::CellAddr::new(col, row))
}

fn defaulted_col_width(default_col_width: u16) -> u16 {
    default_col_width.max(CELL_SEPARATOR_WIDTH_CELLS as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA_X: u16 = 10;
    const AREA_Y: u16 = 20;
    const FIRST_GRID_X: u16 = AREA_X + ROW_HEADER_WIDTH_CELLS;
    const FIRST_GRID_Y: u16 = AREA_Y + SPREADSHEET_CHROME_HEIGHT_CELLS + COLUMN_HEADER_HEIGHT_CELLS;
    const DEFAULT_COL_WIDTH: u16 = 6;
    const COL_COUNT: u64 = 4;
    const ROW_COUNT: u64 = 3;
    const SCROLLED_COL: u64 = 2;
    const SCROLLED_ROW: u64 = 1;
    const SECOND_VISIBLE_COLUMN_X: u16 = FIRST_GRID_X + DEFAULT_COL_WIDTH + 1;
    const SECOND_VISIBLE_ROW_Y: u16 = FIRST_GRID_Y + 1;
    const EXPECTED_SCROLLED_COL: u64 = 3;
    const EXPECTED_SCROLLED_ROW: u64 = 2;
    const OUT_OF_BOUNDS_COL_COUNT: u64 = 1;
    const OUT_OF_BOUNDS_ROW_COUNT: u64 = 1;

    #[test]
    fn hit_inside_grid_returns_scrolled_cell_address() {
        let addr = cell_for_hit(HitInput {
            x_cells: SECOND_VISIBLE_COLUMN_X,
            y_cells: SECOND_VISIBLE_ROW_Y,
            area_x_cells: AREA_X,
            area_y_cells: AREA_Y,
            scroll_col: rat_spreadsheet::ColumnIndex::try_from(SCROLLED_COL).expect("test column"),
            scroll_row: rat_spreadsheet::RowIndex::try_from(SCROLLED_ROW).expect("test row"),
            default_col_width: DEFAULT_COL_WIDTH,
            col_count: rat_spreadsheet::ColumnCount::try_from(COL_COUNT).expect("test columns"),
            row_count: rat_spreadsheet::RowCount::try_from(ROW_COUNT).expect("test rows"),
        });

        assert_eq!(
            addr,
            rat_spreadsheet::CellAddr::from_zero_based_u64(
                EXPECTED_SCROLLED_COL,
                EXPECTED_SCROLLED_ROW
            )
            .ok()
        );
    }

    #[test]
    fn header_or_out_of_bounds_hit_returns_none() {
        let header_hit = cell_for_hit(HitInput {
            x_cells: AREA_X,
            y_cells: FIRST_GRID_Y,
            area_x_cells: AREA_X,
            area_y_cells: AREA_Y,
            scroll_col: rat_spreadsheet::ColumnIndex::ZERO,
            scroll_row: rat_spreadsheet::RowIndex::ZERO,
            default_col_width: DEFAULT_COL_WIDTH,
            col_count: rat_spreadsheet::ColumnCount::try_from(COL_COUNT).expect("test columns"),
            row_count: rat_spreadsheet::RowCount::try_from(ROW_COUNT).expect("test rows"),
        });
        let out_of_bounds_hit = cell_for_hit(HitInput {
            x_cells: SECOND_VISIBLE_COLUMN_X,
            y_cells: SECOND_VISIBLE_ROW_Y,
            area_x_cells: AREA_X,
            area_y_cells: AREA_Y,
            scroll_col: rat_spreadsheet::ColumnIndex::try_from(SCROLLED_COL).expect("test column"),
            scroll_row: rat_spreadsheet::RowIndex::try_from(SCROLLED_ROW).expect("test row"),
            default_col_width: DEFAULT_COL_WIDTH,
            col_count: rat_spreadsheet::ColumnCount::try_from(OUT_OF_BOUNDS_COL_COUNT)
                .expect("test columns"),
            row_count: rat_spreadsheet::RowCount::try_from(OUT_OF_BOUNDS_ROW_COUNT)
                .expect("test rows"),
        });

        assert_eq!(header_hit, None);
        assert_eq!(out_of_bounds_hit, None);
    }
}
