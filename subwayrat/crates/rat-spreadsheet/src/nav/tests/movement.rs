use super::*;

const GRID_FIVE: usize = 5;
const GRID_THREE: usize = 3;
const GRID_TWENTY_FIVE: usize = 25;
const COL_TWO: usize = 2;
const COL_THREE: usize = 3;
const ROW_TWO: usize = 2;
const ROW_FOUR: usize = 4;
const PAGE_FIVE: u64 = 5;
const PAGE_TEN: u64 = 10;
const VISIBLE_COLS_FIVE: u64 = 5;
const VISIBLE_ROWS_TEN: u64 = 10;
const CLICK_COL_FIFTEEN: usize = 15;
const CLICK_ROW_TWENTY_FIVE: usize = 25;
const OFFSET_COL_ELEVEN: u64 = 11;
const OFFSET_ROW_SIXTEEN: u64 = 16;

#[test]
fn test_cursor_state_new() {
    let cursor = CursorState::new();
    assert_eq!(cursor.position, crate::cell::CellAddr { col: 0, row: 0 });
    assert_eq!(cursor.anchor, None);
}

#[test]
fn test_move_clamping() {
    let mut cursor = CursorState::new();
    let grid = crate::cell::Grid::new(GRID_THREE, GRID_THREE);

    move_up(&mut cursor, &grid);
    move_left(&mut cursor, &grid);
    assert_eq!(cursor.position, crate::cell::CellAddr { col: 0, row: 0 });

    cursor.position = crate::cell::CellAddr {
        col: COL_TWO,
        row: ROW_TWO,
    };
    move_down(&mut cursor, &grid);
    move_right(&mut cursor, &grid);
    assert_eq!(
        cursor.position,
        crate::cell::CellAddr {
            col: COL_TWO,
            row: ROW_TWO
        }
    );
}

#[test]
fn test_tab_wrapping() {
    let mut cursor = CursorState::new();
    let grid = crate::cell::Grid::new(GRID_THREE, GRID_THREE);
    cursor.position = crate::cell::CellAddr {
        col: COL_TWO,
        row: 0,
    };

    move_tab(&mut cursor, &grid);
    assert_eq!(cursor.position, crate::cell::CellAddr { col: 0, row: 1 });

    move_tab_back(&mut cursor, &grid);
    assert_eq!(
        cursor.position,
        crate::cell::CellAddr {
            col: COL_TWO,
            row: 0
        }
    );
}

#[test]
fn test_home_end_navigation() {
    let mut cursor = CursorState::new();
    let grid = crate::cell::Grid::new(GRID_FIVE, GRID_FIVE);
    cursor.position = crate::cell::CellAddr {
        col: COL_THREE,
        row: ROW_TWO,
    };

    move_home(&mut cursor, &grid);
    assert_eq!(
        cursor.position,
        crate::cell::CellAddr {
            col: 0,
            row: ROW_TWO
        }
    );

    move_end(&mut cursor, &grid);
    assert_eq!(
        cursor.position,
        crate::cell::CellAddr {
            col: ROW_FOUR,
            row: ROW_TWO
        }
    );
}

#[test]
fn test_page_up_down() {
    let mut cursor = CursorState::new();
    let grid = crate::cell::Grid::new(GRID_FIVE, GRID_TWENTY_FIVE);
    cursor.position = crate::cell::CellAddr {
        col: COL_TWO,
        row: usize::try_from(PAGE_TEN).unwrap(),
    };

    move_page_up(&mut cursor, &grid, PAGE_FIVE);
    assert_eq!(
        cursor.position,
        crate::cell::CellAddr {
            col: COL_TWO,
            row: 5
        }
    );

    move_page_down(&mut cursor, &grid, PAGE_TEN);
    assert_eq!(
        cursor.position,
        crate::cell::CellAddr {
            col: COL_TWO,
            row: 15
        }
    );

    cursor.position = crate::cell::CellAddr {
        col: COL_TWO,
        row: ROW_TWO,
    };
    move_page_up(&mut cursor, &grid, PAGE_FIVE);
    assert_eq!(
        cursor.position,
        crate::cell::CellAddr {
            col: COL_TWO,
            row: 0
        }
    );
}

#[test]
fn test_scroll_state_ensure_visible() {
    let mut scroll = ScrollState::new();
    scroll.visible_cols = VISIBLE_COLS_FIVE;
    scroll.visible_rows = VISIBLE_ROWS_TEN;

    scroll.ensure_visible(crate::cell::CellAddr {
        col: CLICK_COL_FIFTEEN,
        row: GRID_FIVE,
    });
    assert_eq!(scroll.offset_col, OFFSET_COL_ELEVEN);

    scroll.ensure_visible(crate::cell::CellAddr {
        col: GRID_FIVE,
        row: GRID_FIVE,
    });
    assert_eq!(scroll.offset_col, VISIBLE_COLS_FIVE);

    scroll.ensure_visible(crate::cell::CellAddr {
        col: GRID_FIVE,
        row: CLICK_ROW_TWENTY_FIVE,
    });
    assert_eq!(scroll.offset_row, OFFSET_ROW_SIXTEEN);

    scroll.ensure_visible(crate::cell::CellAddr {
        col: GRID_FIVE,
        row: GRID_FIVE,
    });
    assert_eq!(scroll.offset_row, VISIBLE_COLS_FIVE);
}

#[test]
fn test_selection_start_clear_and_range() {
    let mut cursor = CursorState::new();
    cursor.position = crate::cell::CellAddr {
        col: COL_TWO,
        row: COL_THREE,
    };

    start_selection(&mut cursor);
    assert_eq!(
        cursor.anchor,
        Some(crate::cell::CellAddr {
            col: COL_TWO,
            row: COL_THREE,
        })
    );

    cursor.anchor = Some(crate::cell::CellAddr { col: 0, row: 1 });
    match get_selection(&cursor) {
        Selection::Range(range) => {
            assert_eq!(range.start, crate::cell::CellAddr { col: 0, row: 1 });
            assert_eq!(
                range.end,
                crate::cell::CellAddr {
                    col: COL_TWO,
                    row: COL_THREE,
                }
            );
        }
        _ => panic!("Expected range selection"),
    }

    clear_selection(&mut cursor);
    assert_eq!(cursor.anchor, None);
}

#[test]
fn test_selection_none() {
    let cursor = CursorState::new();
    let selection = get_selection(&cursor);

    assert_eq!(selection, Selection::None);
}
