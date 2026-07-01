//! Grid navigation: cursor movement, scrolling, and selection.
//!
//! Provides functions for moving the cursor within the grid, handling
//! Tab/Shift+Tab wrapping, Home/End/Page navigation, viewport scrolling,
//! and rectangular cell selection.

#[path = "nav/pointer.rs"]
mod pointer;

pub use pointer::{HitTestGeometry, HitTestPoint, cell_at_pixel};

const DEFAULT_VISIBLE_COLS: u64 = 10;
const DEFAULT_VISIBLE_ROWS: u64 = 20;
const FIRST_INDEX: usize = 0;
const FIRST_INDEX_U64: u64 = 0;
const FIRST_INDEX_STEP: usize = 1;
const HIT_TEST_ROW_OFFSET: u64 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CursorState {
    pub position: crate::cell::CellAddr,
    pub anchor: Option<crate::cell::CellAddr>,
}

impl CursorState {
    pub fn new() -> Self {
        Self {
            position: crate::cell::CellAddr {
                col: FIRST_INDEX,
                row: FIRST_INDEX,
            },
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
            let start = crate::cell::CellAddr {
                col: anchor.col.min(cursor.position.col),
                row: anchor.row.min(cursor.position.row),
            };
            let end = crate::cell::CellAddr {
                col: anchor.col.max(cursor.position.col),
                row: anchor.row.max(cursor.position.row),
            };
            Selection::Range(crate::cell::CellRange { start, end })
        } else {
            Selection::None
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScrollState {
    pub offset_col: u64,
    pub offset_row: u64,
    pub visible_cols: u64,
    pub visible_rows: u64,
}

impl ScrollState {
    pub fn new() -> Self {
        Self {
            offset_col: FIRST_INDEX_U64,
            offset_row: FIRST_INDEX_U64,
            visible_cols: DEFAULT_VISIBLE_COLS,
            visible_rows: DEFAULT_VISIBLE_ROWS,
        }
    }

    pub fn ensure_visible(&mut self, addr: crate::cell::CellAddr) {
        let addr_col = public_index_from_usize(addr.col);
        let addr_row = public_index_from_usize(addr.row);
        self.offset_col = ensure_axis_visible(AxisVisibility {
            offset: self.offset_col,
            visible: self.visible_cols,
            target: addr_col,
        });
        self.offset_row = ensure_axis_visible(AxisVisibility {
            offset: self.offset_row,
            visible: self.visible_rows,
            target: addr_row,
        });
    }
}

impl Default for ScrollState {
    fn default() -> Self {
        Self::new()
    }
}

pub fn move_up(cursor: &mut CursorState, _grid: &crate::cell::Grid) {
    cursor.position.row = cursor.position.row.saturating_sub(FIRST_INDEX_STEP);
}

pub fn move_down(cursor: &mut CursorState, grid: &crate::cell::Grid) {
    let max_row = last_index(grid.row_count());
    cursor.position.row = cursor.position.row.saturating_add(1).min(max_row);
}

pub fn move_left(cursor: &mut CursorState, _grid: &crate::cell::Grid) {
    cursor.position.col = cursor.position.col.saturating_sub(FIRST_INDEX_STEP);
}

pub fn move_right(cursor: &mut CursorState, grid: &crate::cell::Grid) {
    let max_col = last_index(grid.col_count());
    cursor.position.col = cursor.position.col.saturating_add(1).min(max_col);
}

pub fn move_home(cursor: &mut CursorState, _grid: &crate::cell::Grid) {
    cursor.position.col = FIRST_INDEX;
}

pub fn move_end(cursor: &mut CursorState, grid: &crate::cell::Grid) {
    cursor.position.col = last_index(grid.col_count());
}

pub fn move_home_all(cursor: &mut CursorState, _grid: &crate::cell::Grid) {
    cursor.position = crate::cell::CellAddr {
        col: FIRST_INDEX,
        row: FIRST_INDEX,
    };
}

pub fn move_end_all(cursor: &mut CursorState, grid: &crate::cell::Grid) {
    let mut last_col = FIRST_INDEX;
    let mut last_row = FIRST_INDEX;

    for row in 0..grid.row_count() {
        for col in 0..grid.col_count() {
            let addr = crate::cell::CellAddr { col, row };
            if !matches!(grid.get(addr), crate::cell::CellValue::Empty) {
                last_row = last_row.max(row);
                last_col = last_col.max(col);
            }
        }
    }

    cursor.position = crate::cell::CellAddr {
        col: last_col,
        row: last_row,
    };
}

pub fn move_page_up(cursor: &mut CursorState, _grid: &crate::cell::Grid, visible_rows: u64) {
    cursor.position.row = cursor
        .position
        .row
        .saturating_sub(usize_from_public_index(visible_rows));
}

pub fn move_page_down(cursor: &mut CursorState, grid: &crate::cell::Grid, visible_rows: u64) {
    let max_row = last_index(grid.row_count());
    cursor.position.row = cursor
        .position
        .row
        .saturating_add(usize_from_public_index(visible_rows))
        .min(max_row);
}

pub fn move_tab(cursor: &mut CursorState, grid: &crate::cell::Grid) {
    let max_col = last_index(grid.col_count());
    let max_row = last_index(grid.row_count());

    if cursor.position.col < max_col {
        cursor.position.col = cursor.position.col.saturating_add(1);
    } else if cursor.position.row < max_row {
        cursor.position.col = FIRST_INDEX;
        cursor.position.row = cursor.position.row.saturating_add(1);
    }
}

pub fn move_tab_back(cursor: &mut CursorState, grid: &crate::cell::Grid) {
    let max_col = last_index(grid.col_count());

    if cursor.position.col > FIRST_INDEX {
        cursor.position.col = cursor.position.col.saturating_sub(1);
    } else if cursor.position.row > FIRST_INDEX {
        cursor.position.col = max_col;
        cursor.position.row = cursor.position.row.saturating_sub(1);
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
    offset: u64,
    visible: u64,
    target: u64,
}

fn ensure_axis_visible(axis: AxisVisibility) -> u64 {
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

fn public_index_from_usize(value: usize) -> u64 {
    match u64::try_from(value) {
        Ok(converted) => converted,
        Err(_) => u64::MAX,
    }
}

fn usize_from_public_index(value: u64) -> usize {
    let clamped = value.min(u64::from(u16::MAX));
    match u16::try_from(clamped) {
        Ok(converted) => usize::from(converted),
        Err(_) => usize::from(u16::MAX),
    }
}

#[cfg(test)]
#[path = "nav/tests/movement.rs"]
mod movement_tests;
#[cfg(test)]
#[path = "nav/tests/pointer.rs"]
mod pointer_cases;
