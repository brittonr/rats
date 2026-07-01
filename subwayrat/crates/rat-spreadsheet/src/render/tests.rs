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
const TEST_COLUMN: u64 = 2;
const TEST_INVALID_COLUMN: u64 = u64::MAX;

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
    let range = crate::cell::CellRange {
        start: crate::cell::CellAddr { col: 1, row: 1 },
        end: crate::cell::CellAddr { col: 3, row: 3 },
    };

    assert!(super::core::is_in_range(
        crate::cell::CellAddr { col: 2, row: 2 },
        range
    ));
    assert!(super::core::is_in_range(
        crate::cell::CellAddr { col: 1, row: 1 },
        range
    ));
    assert!(super::core::is_in_range(
        crate::cell::CellAddr { col: 3, row: 3 },
        range
    ));
    assert!(!super::core::is_in_range(
        crate::cell::CellAddr { col: 0, row: 0 },
        range
    ));
    assert!(!super::core::is_in_range(
        crate::cell::CellAddr { col: 4, row: 4 },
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
    let mut state = super::model::SpreadsheetState::new(TEST_GRID_COLS, TEST_GRID_ROWS);

    state.set_col_width(TEST_COLUMN, VALID_COLUMN_WIDTH);

    assert_eq!(state.col_width(TEST_COLUMN), VALID_COLUMN_WIDTH);
}

#[test]
fn column_width_api_rejects_unrepresentable_columns() {
    let mut state = super::model::SpreadsheetState::new(TEST_GRID_COLS, TEST_GRID_ROWS);

    state.set_col_width(TEST_INVALID_COLUMN, VALID_COLUMN_WIDTH);

    assert_eq!(
        state.col_width(TEST_INVALID_COLUMN),
        super::core::DEFAULT_COLUMN_WIDTH
    );
}

#[test]
fn column_width_api_clamps_too_small_widths() {
    let mut state = super::model::SpreadsheetState::new(TEST_GRID_COLS, TEST_GRID_ROWS);

    state.set_col_width(TEST_COLUMN, TOO_SMALL_COLUMN_WIDTH);

    assert_eq!(state.col_width(TEST_COLUMN), super::core::MIN_COLUMN_WIDTH);
}
