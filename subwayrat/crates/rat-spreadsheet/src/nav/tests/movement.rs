use super::*;

const GRID_FIVE: usize = 5;
const GRID_THREE: usize = 3;
const GRID_TWENTY_FIVE: usize = 25;
const COL_TWO: usize = 2;
const COL_THREE: usize = 3;
const ROW_TWO: usize = 2;
const ROW_FOUR: usize = 4;
const PAGE_FIVE: usize = 5;
const PAGE_TEN: usize = 10;
const VISIBLE_COLS_FIVE: usize = 5;
const VISIBLE_ROWS_TEN: usize = 10;
const CLICK_COL_FIFTEEN: usize = 15;
const CLICK_ROW_TWENTY_FIVE: usize = 25;
const OFFSET_COL_ELEVEN: usize = 11;
const OFFSET_ROW_SIXTEEN: usize = 16;

#[test]
fn test_cursor_state_new() {
    let cursor = CursorState::new();
    assert_eq!(cursor.position, crate::cell::CellAddr::from_host(0, 0));
    assert_eq!(cursor.anchor, None);
}

#[test]
fn test_move_clamping() {
    let mut cursor = CursorState::new();
    let grid = crate::cell::Grid::new(
        crate::ColumnCount::from_host(GRID_THREE),
        crate::RowCount::from_host(GRID_THREE),
    );

    move_up(&mut cursor, &grid);
    move_left(&mut cursor, &grid);
    assert_eq!(cursor.position, crate::cell::CellAddr::from_host(0, 0));

    cursor.position = crate::cell::CellAddr::from_host(COL_TWO, ROW_TWO);
    move_down(&mut cursor, &grid);
    move_right(&mut cursor, &grid);
    assert_eq!(
        cursor.position,
        crate::cell::CellAddr::from_host(COL_TWO, ROW_TWO)
    );
}

#[test]
fn test_tab_wrapping() {
    let mut cursor = CursorState::new();
    let grid = crate::cell::Grid::new(
        crate::ColumnCount::from_host(GRID_THREE),
        crate::RowCount::from_host(GRID_THREE),
    );
    cursor.position = crate::cell::CellAddr::from_host(COL_TWO, 0);

    move_tab(&mut cursor, &grid);
    assert_eq!(cursor.position, crate::cell::CellAddr::from_host(0, 1));

    move_tab_back(&mut cursor, &grid);
    assert_eq!(
        cursor.position,
        crate::cell::CellAddr::from_host(COL_TWO, 0)
    );
}

#[test]
fn test_home_end_navigation() {
    let mut cursor = CursorState::new();
    let grid = crate::cell::Grid::new(
        crate::ColumnCount::from_host(GRID_FIVE),
        crate::RowCount::from_host(GRID_FIVE),
    );
    cursor.position = crate::cell::CellAddr::from_host(COL_THREE, ROW_TWO);

    move_home(&mut cursor, &grid);
    assert_eq!(
        cursor.position,
        crate::cell::CellAddr::from_host(0, ROW_TWO)
    );

    move_end(&mut cursor, &grid);
    assert_eq!(
        cursor.position,
        crate::cell::CellAddr::from_host(ROW_FOUR, ROW_TWO)
    );
}

#[test]
fn test_page_up_down() {
    let mut cursor = CursorState::new();
    let grid = crate::cell::Grid::new(
        crate::ColumnCount::from_host(GRID_FIVE),
        crate::RowCount::from_host(GRID_TWENTY_FIVE),
    );
    cursor.position = crate::cell::CellAddr::from_host(COL_TWO, PAGE_TEN);

    move_page_up(&mut cursor, &grid, crate::RowCount::from_host(PAGE_FIVE));
    assert_eq!(
        cursor.position,
        crate::cell::CellAddr::from_host(COL_TWO, 5)
    );

    move_page_down(&mut cursor, &grid, crate::RowCount::from_host(PAGE_TEN));
    assert_eq!(
        cursor.position,
        crate::cell::CellAddr::from_host(COL_TWO, 15)
    );

    cursor.position = crate::cell::CellAddr::from_host(COL_TWO, ROW_TWO);
    move_page_up(&mut cursor, &grid, crate::RowCount::from_host(PAGE_FIVE));
    assert_eq!(
        cursor.position,
        crate::cell::CellAddr::from_host(COL_TWO, 0)
    );
}

#[test]
fn test_scroll_state_ensure_visible() {
    let mut scroll = ScrollState::new();
    scroll.visible_cols = crate::ColumnCount::from_host(VISIBLE_COLS_FIVE);
    scroll.visible_rows = crate::RowCount::from_host(VISIBLE_ROWS_TEN);

    scroll.ensure_visible(crate::cell::CellAddr::from_host(
        CLICK_COL_FIFTEEN,
        GRID_FIVE,
    ));
    assert_eq!(
        scroll.offset_col,
        crate::ColumnIndex::from_host(OFFSET_COL_ELEVEN)
    );

    scroll.ensure_visible(crate::cell::CellAddr::from_host(GRID_FIVE, GRID_FIVE));
    assert_eq!(
        scroll.offset_col,
        crate::ColumnIndex::from_host(VISIBLE_COLS_FIVE)
    );

    scroll.ensure_visible(crate::cell::CellAddr::from_host(
        GRID_FIVE,
        CLICK_ROW_TWENTY_FIVE,
    ));
    assert_eq!(
        scroll.offset_row,
        crate::RowIndex::from_host(OFFSET_ROW_SIXTEEN)
    );

    scroll.ensure_visible(crate::cell::CellAddr::from_host(GRID_FIVE, GRID_FIVE));
    assert_eq!(
        scroll.offset_row,
        crate::RowIndex::from_host(VISIBLE_COLS_FIVE)
    );
}

#[test]
fn test_selection_start_clear_and_range() {
    let mut cursor = CursorState::new();
    cursor.position = crate::cell::CellAddr::from_host(COL_TWO, COL_THREE);

    start_selection(&mut cursor);
    assert_eq!(
        cursor.anchor,
        Some(crate::cell::CellAddr::from_host(COL_TWO, COL_THREE))
    );

    cursor.anchor = Some(crate::cell::CellAddr::from_host(0, 1));
    match get_selection(&cursor) {
        Selection::Range(range) => {
            assert_eq!(range.start(), crate::cell::CellAddr::from_host(0, 1));
            assert_eq!(
                range.end(),
                crate::cell::CellAddr::from_host(COL_TWO, COL_THREE)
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
