//! Grid navigation: cursor movement, scrolling, and selection.
//!
//! Provides functions for moving the cursor within the grid, handling
//! Tab/Shift+Tab wrapping, Home/End/Page navigation, viewport scrolling,
//! and rectangular cell selection.

#[path = "nav/pointer.rs"]
mod pointer;

pub use pointer::{HitTestGeometry, HitTestPoint, cell_at_pixel};

const DEFAULT_VISIBLE_COLS: usize = 10;
const DEFAULT_VISIBLE_ROWS: usize = 20;
const FIRST_INDEX: usize = 0;
const FIRST_INDEX_STEP: usize = 1;
const HIT_TEST_ROW_OFFSET: usize = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CursorState {
    pub position: crate::cell::CellAddr,
    pub anchor: Option<crate::cell::CellAddr>,
}

impl CursorState {
    pub fn new() -> Self {
        Self {
            position: crate::cell::CellAddr::from_host(FIRST_INDEX, FIRST_INDEX),
            anchor: None,
        }
    }
}

impl Default for CursorState {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selection {
    None,
    Range(crate::cell::CellRange),
}

impl Selection {
    pub fn selected_range(cursor: &CursorState) -> Selection {
        if let Some(anchor) = cursor.anchor {
            let start = crate::cell::CellAddr::from_host(
                anchor.column().host().min(cursor.position.column().host()),
                anchor.row().host().min(cursor.position.row().host()),
            );
            let end = crate::cell::CellAddr::from_host(
                anchor.column().host().max(cursor.position.column().host()),
                anchor.row().host().max(cursor.position.row().host()),
            );
            Selection::Range(crate::cell::CellRange::new(start, end))
        } else {
            Selection::None
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScrollState {
    pub offset_col: crate::ColumnIndex,
    pub offset_row: crate::RowIndex,
    pub visible_cols: crate::ColumnCount,
    pub visible_rows: crate::RowCount,
}

impl ScrollState {
    pub fn new() -> Self {
        Self {
            offset_col: crate::ColumnIndex::ZERO,
            offset_row: crate::RowIndex::ZERO,
            visible_cols: crate::ColumnCount::from_host(DEFAULT_VISIBLE_COLS),
            visible_rows: crate::RowCount::from_host(DEFAULT_VISIBLE_ROWS),
        }
    }

    pub fn ensure_visible(&mut self, addr: crate::cell::CellAddr) {
        self.offset_col = crate::ColumnIndex::from_host(ensure_axis_visible(AxisVisibility {
            offset: self.offset_col.host(),
            visible: self.visible_cols.host(),
            target: addr.column().host(),
        }));
        self.offset_row = crate::RowIndex::from_host(ensure_axis_visible(AxisVisibility {
            offset: self.offset_row.host(),
            visible: self.visible_rows.host(),
            target: addr.row().host(),
        }));
    }
}

impl Default for ScrollState {
    fn default() -> Self {
        Self::new()
    }
}

pub fn move_up(cursor: &mut CursorState, _grid: &crate::cell::Grid) {
    let row = cursor
        .position
        .row()
        .host()
        .saturating_sub(FIRST_INDEX_STEP);
    cursor.position = cursor.position.with_row(crate::RowIndex::from_host(row));
}

pub fn move_down(cursor: &mut CursorState, grid: &crate::cell::Grid) {
    let max_row = last_index(grid.row_count().host());
    let row = cursor.position.row().host().saturating_add(1).min(max_row);
    cursor.position = cursor.position.with_row(crate::RowIndex::from_host(row));
}

pub fn move_left(cursor: &mut CursorState, _grid: &crate::cell::Grid) {
    let column = cursor
        .position
        .column()
        .host()
        .saturating_sub(FIRST_INDEX_STEP);
    cursor.position = cursor
        .position
        .with_column(crate::ColumnIndex::from_host(column));
}

pub fn move_right(cursor: &mut CursorState, grid: &crate::cell::Grid) {
    let max_col = last_index(grid.col_count().host());
    let column = cursor
        .position
        .column()
        .host()
        .saturating_add(1)
        .min(max_col);
    cursor.position = cursor
        .position
        .with_column(crate::ColumnIndex::from_host(column));
}

pub fn move_home(cursor: &mut CursorState, _grid: &crate::cell::Grid) {
    cursor.position = cursor.position.with_column(crate::ColumnIndex::ZERO);
}

pub fn move_end(cursor: &mut CursorState, grid: &crate::cell::Grid) {
    cursor.position = cursor
        .position
        .with_column(crate::ColumnIndex::from_host(last_index(
            grid.col_count().host(),
        )));
}

pub fn move_home_all(cursor: &mut CursorState, _grid: &crate::cell::Grid) {
    cursor.position = crate::cell::CellAddr::from_host(FIRST_INDEX, FIRST_INDEX);
}

pub fn move_end_all(cursor: &mut CursorState, grid: &crate::cell::Grid) {
    let mut last_col = FIRST_INDEX;
    let mut last_row = FIRST_INDEX;

    for row in 0..grid.row_count().host() {
        for col in 0..grid.col_count().host() {
            let addr = crate::cell::CellAddr::from_host(col, row);
            if !matches!(grid.get(addr), crate::cell::CellValue::Empty) {
                last_row = last_row.max(row);
                last_col = last_col.max(col);
            }
        }
    }

    cursor.position = crate::cell::CellAddr::from_host(last_col, last_row);
}

pub fn move_page_up(
    cursor: &mut CursorState,
    _grid: &crate::cell::Grid,
    visible_rows: crate::RowCount,
) {
    let row = cursor
        .position
        .row()
        .host()
        .saturating_sub(visible_rows.host());
    cursor.position = cursor.position.with_row(crate::RowIndex::from_host(row));
}

pub fn move_page_down(
    cursor: &mut CursorState,
    grid: &crate::cell::Grid,
    visible_rows: crate::RowCount,
) {
    let max_row = last_index(grid.row_count().host());
    let row = cursor
        .position
        .row()
        .host()
        .saturating_add(visible_rows.host())
        .min(max_row);
    cursor.position = cursor.position.with_row(crate::RowIndex::from_host(row));
}

pub fn move_tab(cursor: &mut CursorState, grid: &crate::cell::Grid) {
    let max_col = last_index(grid.col_count().host());
    let max_row = last_index(grid.row_count().host());

    if cursor.position.column().host() < max_col {
        let column = cursor.position.column().host().saturating_add(1);
        cursor.position = cursor
            .position
            .with_column(crate::ColumnIndex::from_host(column));
    } else if cursor.position.row().host() < max_row {
        let row = cursor.position.row().host().saturating_add(1);
        cursor.position =
            crate::cell::CellAddr::new(crate::ColumnIndex::ZERO, crate::RowIndex::from_host(row));
    }
}

pub fn move_tab_back(cursor: &mut CursorState, grid: &crate::cell::Grid) {
    let max_col = last_index(grid.col_count().host());

    if cursor.position.column().host() > FIRST_INDEX {
        let column = cursor.position.column().host().saturating_sub(1);
        cursor.position = cursor
            .position
            .with_column(crate::ColumnIndex::from_host(column));
    } else if cursor.position.row().host() > FIRST_INDEX {
        let row = cursor.position.row().host().saturating_sub(1);
        cursor.position = crate::cell::CellAddr::new(
            crate::ColumnIndex::from_host(max_col),
            crate::RowIndex::from_host(row),
        );
    }
}

pub fn start_selection(cursor: &mut CursorState) {
    if cursor.anchor.is_none() {
        cursor.anchor = Some(cursor.position);
    }
}

pub fn clear_selection(cursor: &mut CursorState) {
    cursor.anchor = None;
}

pub fn get_selection(cursor: &CursorState) -> Selection {
    Selection::selected_range(cursor)
}

#[derive(Debug, Clone, Copy)]
struct AxisVisibility {
    offset: usize,
    visible: usize,
    target: usize,
}

fn ensure_axis_visible(axis: AxisVisibility) -> usize {
    if axis.target < axis.offset {
        axis.target
    } else if axis.target >= axis.offset.saturating_add(axis.visible) {
        axis.target
            .saturating_sub(axis.visible.saturating_sub(HIT_TEST_ROW_OFFSET))
    } else {
        axis.offset
    }
}

fn last_index(count: usize) -> usize {
    count.saturating_sub(FIRST_INDEX_STEP)
}

#[cfg(test)]
#[path = "nav/tests/movement.rs"]
mod movement_tests;
#[cfg(test)]
#[path = "nav/tests/pointer.rs"]
mod pointer_cases;
