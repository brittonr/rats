const COL_A: usize = 0;
const COL_Z: usize = 25;
const COL_AA: usize = 26;
const COL_AB: usize = 27;
const COL_AZ: usize = 51;
const COL_BA: usize = 52;
const COL_ZZ: usize = 701;
const COL_AAA: usize = 702;
const ROW_COUNT_ZERO: usize = 0;
const ROW_COUNT_SINGLE_DIGIT: usize = 9;
const ROW_COUNT_DOUBLE_DIGIT: usize = 99;
const ROW_COUNT_TRIPLE_DIGIT: usize = 100;
const ROW_COUNT_TRIPLE_DIGIT_MAX: usize = 999;
const ROW_COUNT_FOUR_DIGIT: usize = 1000;
const ROW_NUMBER_WIDTH_FOUR: u16 = 4;
const TEXT_WIDTH_TEN: u16 = 10;
const TEXT_WIDTH_FIVE: u16 = 5;
const TEST_GRID_COLS: u64 = 5;
const TEST_GRID_ROWS: u64 = 5;
const TOO_SMALL_COLUMN_WIDTH: u16 = 1;
const VALID_COLUMN_WIDTH: u16 = 12;
const TEST_COLUMN: usize = 2;
const TEST_INVALID_COLUMN: usize = usize::MAX;
const CHROME_BUFFER_WIDTH: u16 = 72;
const CHROME_BUFFER_HEIGHT: u16 = 6;
const TINY_BUFFER_HEIGHT: u16 = 3;
const NARROW_AREA_X: u16 = 2;
const NARROW_AREA_RIGHT_EDGE: u16 = 4;
const NARROW_AREA_HEIGHT: u16 = 3;
const WIDE_SHEET_WIDTH: u16 = 72;
const WIDE_SHEET_HEIGHT: u16 = 6;
const WIDE_SHEET_COLUMNS: u64 = 20;
const WIDE_SHEET_TARGET_COLUMN: usize = 8;
const CHROME_FORMULA_ROW: u16 = 0;
const CHROME_STATUS_ROW: u16 = 1;
const CHROME_HEADER_ROW: u16 = 2;
const CHROME_FIRST_COLUMN_X: u16 = 3;
const CHROME_ACTIVE_COL: usize = 1;
const CHROME_ACTIVE_ROW: usize = 1;
const CHROME_ANCHOR_COL: usize = 2;
const CHROME_FORMULA_VALUE: f64 = 4.0;
const CHROME_RANGE_VALUE: f64 = 6.0;

#[test]
fn test_col_name() {
    assert_eq!(super::core::col_name(COL_A), "A");
    assert_eq!(super::core::col_name(COL_Z), "Z");
    assert_eq!(super::core::col_name(COL_AA), "AA");
    assert_eq!(super::core::col_name(COL_AB), "AB");
    assert_eq!(super::core::col_name(COL_AZ), "AZ");
    assert_eq!(super::core::col_name(COL_BA), "BA");
    assert_eq!(super::core::col_name(COL_ZZ), "ZZ");
    assert_eq!(super::core::col_name(COL_AAA), "AAA");
}

#[test]
fn test_format_cell_value() {
    let (content, right_align) = super::core::format_cell_value(&crate::cell::CellValue::Empty);
    assert_eq!(content, "");
    assert!(!right_align);

    let (content, right_align) =
        super::core::format_cell_value(&crate::cell::CellValue::Number(42.5));
    assert_eq!(content, "42.5");
    assert!(right_align);

    let (content, right_align) =
        super::core::format_cell_value(&crate::cell::CellValue::Text("hello".to_string()));
    assert_eq!(content, "hello");
    assert!(!right_align);

    let (content, right_align) =
        super::core::format_cell_value(&crate::cell::CellValue::Boolean(true));
    assert_eq!(content, "TRUE");
    assert!(!right_align);

    let (content, right_align) = super::core::format_cell_value(&crate::cell::CellValue::Error(
        crate::cell::CellError::DivByZero,
    ));
    assert_eq!(content, "#DIV/0!");
    assert!(!right_align);
}

#[test]
fn formula_formatting_unwraps_cached_value_without_recursion() {
    let value = crate::cell::CellValue::Formula {
        expr: "=A1".to_string(),
        cached: Box::new(crate::cell::CellValue::Formula {
            expr: "=B1".to_string(),
            cached: Box::new(crate::cell::CellValue::Number(42.5)),
        }),
    };

    let (content, right_align) = super::core::format_cell_value(&value);

    assert_eq!(content, "42.5");
    assert!(right_align);
}

#[test]
fn test_truncate_text() {
    assert_eq!(super::core::truncate_text("hello", TEXT_WIDTH_TEN), "hello");
    assert_eq!(
        super::core::truncate_text("hello world", TEXT_WIDTH_FIVE),
        "hello"
    );
    assert_eq!(super::core::truncate_text("test", 0), "");
}

#[test]
fn test_is_in_range() {
    let range = crate::cell::CellRange::new(
        crate::cell::CellAddr::from_host(1, 1),
        crate::cell::CellAddr::from_host(3, 3),
    );

    assert!(super::core::is_in_range(
        crate::cell::CellAddr::from_host(2, 2),
        range
    ));
    assert!(super::core::is_in_range(
        crate::cell::CellAddr::from_host(1, 1),
        range
    ));
    assert!(super::core::is_in_range(
        crate::cell::CellAddr::from_host(3, 3),
        range
    ));
    assert!(!super::core::is_in_range(
        crate::cell::CellAddr::from_host(0, 0),
        range
    ));
    assert!(!super::core::is_in_range(
        crate::cell::CellAddr::from_host(4, 4),
        range
    ));
}

#[test]
fn test_calculate_row_number_width() {
    assert_eq!(
        super::core::calculate_row_number_width(ROW_COUNT_ZERO),
        super::core::MIN_ROW_NUMBER_WIDTH
    );
    assert_eq!(
        super::core::calculate_row_number_width(ROW_COUNT_SINGLE_DIGIT),
        super::core::MIN_ROW_NUMBER_WIDTH
    );
    assert_eq!(
        super::core::calculate_row_number_width(ROW_COUNT_DOUBLE_DIGIT),
        super::core::MIN_ROW_NUMBER_WIDTH
    );
    assert_eq!(
        super::core::calculate_row_number_width(ROW_COUNT_TRIPLE_DIGIT),
        super::core::MIN_ROW_NUMBER_WIDTH
    );
    assert_eq!(
        super::core::calculate_row_number_width(ROW_COUNT_TRIPLE_DIGIT_MAX),
        super::core::MIN_ROW_NUMBER_WIDTH
    );
    assert_eq!(
        super::core::calculate_row_number_width(ROW_COUNT_FOUR_DIGIT),
        ROW_NUMBER_WIDTH_FOUR
    );
}

#[test]
fn column_width_api_clamps_valid_widths() {
    let mut state =
        super::model::SpreadsheetState::from_zero_based_u64(TEST_GRID_COLS, TEST_GRID_ROWS)
            .expect("test dimensions");

    state.set_col_width(
        crate::ColumnIndex::from_host(TEST_COLUMN),
        VALID_COLUMN_WIDTH,
    );

    assert_eq!(
        state.col_width(crate::ColumnIndex::from_host(TEST_COLUMN)),
        VALID_COLUMN_WIDTH
    );
}

#[test]
fn column_width_api_rejects_unrepresentable_columns() {
    let mut state =
        super::model::SpreadsheetState::from_zero_based_u64(TEST_GRID_COLS, TEST_GRID_ROWS)
            .expect("test dimensions");

    state.set_col_width(
        crate::ColumnIndex::from_host(TEST_INVALID_COLUMN),
        VALID_COLUMN_WIDTH,
    );

    assert_eq!(
        state.col_width(crate::ColumnIndex::from_host(TEST_INVALID_COLUMN)),
        super::core::DEFAULT_COLUMN_WIDTH
    );
}

#[test]
fn widget_renders_formula_name_and_status_chrome() {
    let area = ratatui::layout::Rect::new(
        u16::default(),
        u16::default(),
        CHROME_BUFFER_WIDTH,
        CHROME_BUFFER_HEIGHT,
    );
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    let mut state = sheet_state_with_chrome_data();

    ratatui::widgets::StatefulWidget::render(
        super::widget::Spreadsheet::new(),
        area,
        &mut buffer,
        &mut state,
    );

    assert!(buffer_line(&buffer, area, CHROME_FORMULA_ROW).contains("B2:C2 SELECT"));
    assert!(buffer_line(&buffer, area, CHROME_FORMULA_ROW).contains("=A1+3"));
    assert!(
        buffer_line(&buffer, area, CHROME_STATUS_ROW).contains("cells 2 filled 2 nums 2 sum 10")
    );
    assert_eq!(
        buffer[(CHROME_FIRST_COLUMN_X, CHROME_HEADER_ROW)].symbol(),
        "A"
    );
}

#[test]
fn repeated_render_changes_only_renderer_owned_viewport_facts() {
    let area = ratatui::layout::Rect::new(
        u16::default(),
        u16::default(),
        CHROME_BUFFER_WIDTH,
        CHROME_BUFFER_HEIGHT,
    );
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    let mut state = sheet_state_with_chrome_data();
    state.edit.start_edit("draft".into());
    state.last_undo = Some((
        crate::cell::CellAddr::from_host(0, 0),
        crate::cell::CellValue::Text("undo".into()),
    ));

    let before_cursor = state.cursor.clone();
    let before_edit = (
        state.edit.editing,
        state.edit.buffer.clone(),
        state.edit.cursor_pos,
        state.edit.previous_value.clone(),
    );
    let before_undo = state.last_undo.clone();
    let before_dimensions = (state.grid.col_count(), state.grid.row_count());
    let before_values = [
        state
            .grid
            .get(crate::cell::CellAddr::from_host(0, 0))
            .clone(),
        state
            .grid
            .get(crate::cell::CellAddr::from_host(
                CHROME_ACTIVE_COL,
                CHROME_ACTIVE_ROW,
            ))
            .clone(),
        state
            .grid
            .get(crate::cell::CellAddr::from_host(
                CHROME_ANCHOR_COL,
                CHROME_ACTIVE_ROW,
            ))
            .clone(),
    ];

    ratatui::widgets::StatefulWidget::render(
        super::widget::Spreadsheet::new(),
        area,
        &mut buffer,
        &mut state,
    );
    ratatui::widgets::StatefulWidget::render(
        super::widget::Spreadsheet::new(),
        area,
        &mut buffer,
        &mut state,
    );

    assert_eq!(state.cursor, before_cursor);
    assert_eq!(
        (
            state.edit.editing,
            state.edit.buffer.clone(),
            state.edit.cursor_pos,
            state.edit.previous_value.clone(),
        ),
        before_edit
    );
    assert_eq!(state.last_undo, before_undo);
    assert_eq!(
        (state.grid.col_count(), state.grid.row_count()),
        before_dimensions
    );
    assert_eq!(
        [
            state
                .grid
                .get(crate::cell::CellAddr::from_host(0, 0))
                .clone(),
            state
                .grid
                .get(crate::cell::CellAddr::from_host(
                    CHROME_ACTIVE_COL,
                    CHROME_ACTIVE_ROW
                ))
                .clone(),
            state
                .grid
                .get(crate::cell::CellAddr::from_host(
                    CHROME_ANCHOR_COL,
                    CHROME_ACTIVE_ROW
                ))
                .clone(),
        ],
        before_values
    );
}

#[test]
fn widget_omits_chrome_when_height_is_tiny() {
    let area = ratatui::layout::Rect::new(
        u16::default(),
        u16::default(),
        CHROME_BUFFER_WIDTH,
        TINY_BUFFER_HEIGHT,
    );
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    let mut state = sheet_state_with_chrome_data();

    ratatui::widgets::StatefulWidget::render(
        super::widget::Spreadsheet::new(),
        area,
        &mut buffer,
        &mut state,
    );

    assert_eq!(
        buffer[(CHROME_FIRST_COLUMN_X, CHROME_FORMULA_ROW)].symbol(),
        "A"
    );
    assert!(!buffer_line(&buffer, area, CHROME_FORMULA_ROW).contains("B2:C2"));
}

#[test]
fn widget_stays_inside_an_area_narrower_than_the_row_numbers() {
    let buffer_area = ratatui::layout::Rect::new(0, 0, NARROW_AREA_RIGHT_EDGE, NARROW_AREA_HEIGHT);
    let area = ratatui::layout::Rect::new(
        NARROW_AREA_X,
        0,
        NARROW_AREA_RIGHT_EDGE - NARROW_AREA_X,
        NARROW_AREA_HEIGHT,
    );
    let mut buffer = ratatui::buffer::Buffer::empty(buffer_area);
    let mut state =
        super::model::SpreadsheetState::from_zero_based_u64(TEST_GRID_COLS, TEST_GRID_ROWS)
            .expect("test dimensions");

    // The area ends at the buffer edge, so any cell written past it panics.
    ratatui::widgets::StatefulWidget::render(
        super::widget::Spreadsheet::new(),
        area,
        &mut buffer,
        &mut state,
    );

    // Nothing left of the area may be touched either.
    for y in 0..NARROW_AREA_HEIGHT {
        for x in 0..NARROW_AREA_X {
            assert_eq!(buffer[(x, y)].symbol(), " ");
        }
    }
}

#[test]
fn horizontal_scroll_follows_the_cursor_by_whole_columns() {
    let area = ratatui::layout::Rect::new(0, 0, WIDE_SHEET_WIDTH, WIDE_SHEET_HEIGHT);
    let mut buffer = ratatui::buffer::Buffer::empty(area);
    let mut state =
        super::model::SpreadsheetState::from_zero_based_u64(WIDE_SHEET_COLUMNS, TEST_GRID_ROWS)
            .expect("test dimensions");
    // The host reports the page extent before navigation; painting never writes it.
    let (visible_cols, visible_rows) =
        super::widget::Spreadsheet::new().visible_extent(area, &state);
    state.scroll.visible_cols = visible_cols;
    state.scroll.visible_rows = visible_rows;
    ratatui::widgets::StatefulWidget::render(
        super::widget::Spreadsheet::new(),
        area,
        &mut buffer,
        &mut state,
    );

    // Column I is past the columns that fit: scrolling must move to it.
    state
        .scroll
        .ensure_visible(crate::cell::CellAddr::from_host(
            WIDE_SHEET_TARGET_COLUMN,
            0,
        ));
    ratatui::widgets::StatefulWidget::render(
        super::widget::Spreadsheet::new(),
        area,
        &mut buffer,
        &mut state,
    );

    assert!(buffer_line(&buffer, area, CHROME_HEADER_ROW).contains('I'));
}

#[test]
fn cell_at_agrees_with_the_painted_cells_of_a_bordered_scrolled_sheet() {
    const WIDTHS: [u16; 5] = [5, 8, 4, 6, 7];
    let area = ratatui::layout::Rect::new(3, 2, 34, 12);
    let widget = || super::widget::Spreadsheet::new().block(ratatui::widgets::Block::bordered());
    let label = |col: usize, row: usize| format!("{}{row}", char::from(b'a' + col as u8));

    let mut state = super::model::SpreadsheetState::from_zero_based_u64(5, 5).expect("dimensions");
    for (col, width) in WIDTHS.iter().enumerate() {
        state.set_col_width(crate::ColumnIndex::from_host(col), *width);
        for row in 0..5 {
            state.grid.set(
                crate::cell::CellAddr::from_host(col, row),
                crate::cell::CellValue::Text(label(col, row)),
            );
        }
    }

    // Unscrolled, then scrolled by one column and two rows: every painted label is hit at its
    // first and last cell, whatever the column widths, border, chrome rows and headers.
    for (offset_col, offset_row) in [(0, 0), (1, 2)] {
        state.scroll.offset_col = crate::ColumnIndex::from_host(offset_col);
        state.scroll.offset_row = crate::RowIndex::from_host(offset_row);
        let mut buffer = ratatui::buffer::Buffer::empty(area);
        ratatui::widgets::StatefulWidget::render(widget(), area, &mut buffer, &mut state);

        let mut found = 0;
        for col in offset_col..5 {
            for row in offset_row..5 {
                let text = label(col, row);
                // Below the border, the two chrome rows (which echo the active cell's text) and
                // the header row.
                let painted = (area.y + 4..area.bottom() - 1).find_map(|y| {
                    let line: String = (area.x..area.right())
                        .map(|x| buffer[(x, y)].symbol().to_string())
                        .collect();
                    // The border glyphs are multi-byte: count characters, not bytes.
                    line.find(&text).map(|byte| {
                        let columns = line[..byte].chars().count();
                        (area.x + u16::try_from(columns).unwrap(), y)
                    })
                });
                let Some((x, y)) = painted else { continue };
                let expected = Some(crate::cell::CellAddr::from_host(col, row));
                assert_eq!(
                    widget().cell_at(area, &state, x, y),
                    expected,
                    "{text} first cell"
                );
                // A column cut off by the block's inner edge is hit up to that edge.
                let width = state.col_width_at(crate::ColumnIndex::from_host(col));
                let last = (x + width - 1).min(area.right() - 2);
                assert_eq!(
                    widget().cell_at(area, &state, last, y),
                    expected,
                    "{text} last cell"
                );
                found += 1;
            }
        }
        assert!(
            found >= 6,
            "offset ({offset_col}, {offset_row}): only {found} cells painted"
        );

        // The block border, the chrome rows, the header row and the row numbers are not cells.
        let inner_x = area.x + 1;
        for (x, y) in [
            (area.x, area.y + 5),
            (inner_x + 6, area.y + 1),
            (inner_x + 6, area.y + 3),
        ] {
            assert_eq!(widget().cell_at(area, &state, x, y), None, "({x}, {y})");
        }
        assert_eq!(
            widget().cell_at(area, &state, inner_x, area.y + 5),
            None,
            "row numbers"
        );
    }
}

#[test]
fn column_width_api_clamps_too_small_widths() {
    let mut state =
        super::model::SpreadsheetState::from_zero_based_u64(TEST_GRID_COLS, TEST_GRID_ROWS)
            .expect("test dimensions");

    state.set_col_width(
        crate::ColumnIndex::from_host(TEST_COLUMN),
        TOO_SMALL_COLUMN_WIDTH,
    );

    assert_eq!(
        state.col_width(crate::ColumnIndex::from_host(TEST_COLUMN)),
        super::core::MIN_COLUMN_WIDTH
    );
}

fn sheet_state_with_chrome_data() -> super::model::SpreadsheetState {
    let mut state =
        super::model::SpreadsheetState::from_zero_based_u64(TEST_GRID_COLS, TEST_GRID_ROWS)
            .expect("test dimensions");
    state.cursor.position = crate::cell::CellAddr::from_host(CHROME_ACTIVE_COL, CHROME_ACTIVE_ROW);
    state.cursor.anchor = Some(crate::cell::CellAddr::from_host(
        CHROME_ANCHOR_COL,
        CHROME_ACTIVE_ROW,
    ));
    state.grid.set(
        crate::cell::CellAddr::from_host(CHROME_ACTIVE_COL, CHROME_ACTIVE_ROW),
        crate::cell::CellValue::Formula {
            expr: "A1+3".to_string(),
            cached: Box::new(crate::cell::CellValue::Number(CHROME_FORMULA_VALUE)),
        },
    );
    state.grid.set(
        crate::cell::CellAddr::from_host(CHROME_ANCHOR_COL, CHROME_ACTIVE_ROW),
        crate::cell::CellValue::Number(CHROME_RANGE_VALUE),
    );
    debug_assert_eq!(state.grid.col_count().to_u64(), Ok(TEST_GRID_COLS));
    debug_assert_eq!(state.grid.row_count().to_u64(), Ok(TEST_GRID_ROWS));
    state
}

fn buffer_line(buffer: &ratatui::buffer::Buffer, area: ratatui::layout::Rect, row: u16) -> String {
    let y = area.y.saturating_add(row);
    let max_x = area.x.saturating_add(area.width);
    let mut line = String::new();
    for x in area.x..max_x {
        line.push_str(buffer[(x, y)].symbol());
    }
    line
}
