const COL_A: usize = 0;
const TEST_GRID_COLS: u64 = 5;
const TEST_GRID_ROWS: u64 = 5;
const TEST_GRID_ROWS_USIZE: usize = 5;
const CHROME_WIDTH_CELLS: u16 = 40;
const CHROME_VIEWPORT_ROWS: u16 = 4;
const CHROME_TINY_WIDTH_CELLS: u16 = 2;
const CHROME_ZERO_VIEWPORT_ROWS: u16 = 0;
const CHROME_ROW_HEADER_WIDTH: u16 = 3;
const CHROME_HEADER_HEIGHT: u16 = 1;
const ACTIVE_COL: usize = 1;
const ACTIVE_ROW: usize = 1;
const ANCHOR_COL: usize = 2;
const ANCHOR_ROW: usize = 2;
const FIRST_COL: usize = 0;
const FIRST_ROW: usize = 0;
const OUT_OF_BOUNDS_COL: usize = 5;
const OUT_OF_BOUNDS_ROW: usize = 5;
const ACTIVE_COL_PUBLIC: usize = 1;
const FROZEN_COUNT: usize = 1;
const FORMULA_NUMBER_VALUE: f64 = 4.0;
const RANGE_NUMBER_VALUE: f64 = 6.0;
const SUMMARY_SUM: f64 = 10.0;
const SUMMARY_AVERAGE: f64 = 5.0;
const STATUS_TOTAL_CELLS: u64 = 4;
const STATUS_NON_EMPTY_CELLS: u64 = 3;
const STATUS_NUMERIC_CELLS: u64 = 2;
const ERROR_STATUS_TOTAL_CELLS: u64 = 2;
const OUT_OF_BOUNDS_STATUS_TOTAL_CELLS: u64 = 36;
const INITIAL_CELL_VALUE: f64 = 7.0;
const INITIAL_CELL_TEXT: &str = "7";

#[test]
fn projection_reflects_formula_selection_and_headers() {
    let mut state = spreadsheet_state();
    let request = projection_request();

    let projection = super::project_chrome(&state, request);

    assert_eq!(projection.active_target_label, "B2");
    assert_eq!(projection.selected_range_label.as_deref(), Some("B2:C3"));
    assert_eq!(projection.raw_input_text, "=A1+3");
    assert_eq!(projection.mode, super::Mode::Selecting);
    assert!(projection.active_column_has_validator);
    assert_eq!(projection.status_summary.total_cells, STATUS_TOTAL_CELLS);
    assert_eq!(
        projection.status_summary.non_empty_cells,
        STATUS_NON_EMPTY_CELLS
    );
    assert_eq!(
        projection.status_summary.numeric_cells,
        STATUS_NUMERIC_CELLS
    );
    assert_eq!(projection.status_summary.sum, SUMMARY_SUM);
    assert_eq!(projection.status_summary.average, Some(SUMMARY_AVERAGE));
    assert_eq!(
        projection.status_summary.minimum,
        Some(FORMULA_NUMBER_VALUE)
    );
    assert_eq!(projection.status_summary.maximum, Some(RANGE_NUMBER_VALUE));
    assert_eq!(projection.column_headers[COL_A].label, "A");
    assert!(projection.column_headers[COL_A].frozen);
    assert_eq!(projection.row_headers[FIRST_ROW].label, "1");
    assert!(projection.row_headers[FIRST_ROW].frozen);
    assert!(projection.diagnostics.is_empty());

    state.grid.set(
        crate::cell::CellAddr::from_host(ACTIVE_COL, ACTIVE_ROW),
        crate::cell::CellValue::Number(INITIAL_CELL_VALUE),
    );
    assert_eq!(
        state
            .grid
            .get(crate::cell::CellAddr::from_host(ACTIVE_COL, ACTIVE_ROW))
            .to_string(),
        INITIAL_CELL_TEXT
    );
}

#[test]
fn projection_uses_edit_buffer_for_inline_edit_mode() {
    let mut state = spreadsheet_state();
    state.edit.start_edit("typed".to_string());

    let projection = super::project_chrome(&state, projection_request());

    assert_eq!(projection.raw_input_text, "typed");
    assert_eq!(projection.mode, super::Mode::Editing);
    assert_eq!(
        state
            .grid
            .get(crate::cell::CellAddr::from_host(ACTIVE_COL, ACTIVE_ROW)),
        &crate::cell::CellValue::Formula {
            expr: "A1+3".to_string(),
            cached: Box::new(crate::cell::CellValue::Number(FORMULA_NUMBER_VALUE)),
        }
    );
}

#[test]
fn projection_reports_unrepresentable_range_size() {
    let mut state =
        super::model::SpreadsheetState::from_zero_based_u64(1, 1).expect("test dimensions");
    state.cursor.anchor = Some(crate::cell::CellAddr::from_host(usize::MAX, usize::MAX));

    let projection = super::project_chrome(
        &state,
        super::ProjectionRequest::new(CHROME_WIDTH_CELLS, CHROME_VIEWPORT_ROWS, None),
    );

    assert!(projection.status_summary.has_size_overflow);
    assert!(
        projection
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == super::DiagnosticCode::RangeSizeOverflow)
    );
}

#[test]
fn projection_reports_malformed_tiny_and_out_of_bounds_inputs() {
    let mut state = spreadsheet_state();
    state.cursor.position = crate::cell::CellAddr::from_host(OUT_OF_BOUNDS_COL, OUT_OF_BOUNDS_ROW);
    state.cursor.anchor = Some(crate::cell::CellAddr::from_host(FIRST_COL, FIRST_ROW));
    let request =
        super::ProjectionRequest::new(CHROME_TINY_WIDTH_CELLS, CHROME_ZERO_VIEWPORT_ROWS, None);

    let projection = super::project_chrome(&state, request);

    assert!(diagnostic_exists(
        &projection,
        super::DiagnosticCode::ActiveTargetOutOfBounds,
    ));
    assert!(diagnostic_exists(
        &projection,
        super::DiagnosticCode::SelectionOutOfBounds,
    ));
    assert!(diagnostic_exists(
        &projection,
        super::DiagnosticCode::TinyChromeArea,
    ));
    assert!(diagnostic_exists(
        &projection,
        super::DiagnosticCode::MissingHeaderGeometry,
    ));
    assert!(projection.column_headers.is_empty());
    assert!(projection.row_headers.is_empty());
    assert_eq!(
        projection.status_summary.total_cells,
        OUT_OF_BOUNDS_STATUS_TOTAL_CELLS
    );
    assert_eq!(state.grid.row_count().host(), TEST_GRID_ROWS_USIZE);
}

#[test]
fn projection_summarizes_errors_and_non_finite_numbers_safely() {
    let mut state =
        super::model::SpreadsheetState::from_zero_based_u64(TEST_GRID_COLS, TEST_GRID_ROWS)
            .expect("test dimensions");
    state.cursor.position = crate::cell::CellAddr::from_host(FIRST_COL, FIRST_ROW);
    state.cursor.anchor = Some(crate::cell::CellAddr::from_host(ACTIVE_COL, FIRST_ROW));
    state.grid.set(
        crate::cell::CellAddr::from_host(FIRST_COL, FIRST_ROW),
        crate::cell::CellValue::Number(f64::NAN),
    );
    state.grid.set(
        crate::cell::CellAddr::from_host(ACTIVE_COL, FIRST_ROW),
        crate::cell::CellValue::Error(crate::cell::CellError::ValueError),
    );

    let projection = super::project_chrome(&state, projection_request());

    assert_eq!(
        projection.status_summary.total_cells,
        ERROR_STATUS_TOTAL_CELLS
    );
    assert_eq!(
        projection.status_summary.non_empty_cells,
        ERROR_STATUS_TOTAL_CELLS
    );
    assert_eq!(projection.status_summary.numeric_cells, 0);
    assert_eq!(projection.status_summary.average, None);
    assert!(projection.status_summary.has_errors);
    assert!(projection.status_summary.has_non_finite_numbers);
    assert!(diagnostic_exists(
        &projection,
        super::DiagnosticCode::ErrorValue,
    ));
    assert!(diagnostic_exists(
        &projection,
        super::DiagnosticCode::NonFiniteNumber,
    ));
}

fn spreadsheet_state() -> super::model::SpreadsheetState {
    let mut state =
        super::model::SpreadsheetState::from_zero_based_u64(TEST_GRID_COLS, TEST_GRID_ROWS)
            .expect("test dimensions");
    state.cursor.position = crate::cell::CellAddr::from_host(ACTIVE_COL, ACTIVE_ROW);
    state.cursor.anchor = Some(crate::cell::CellAddr::from_host(ANCHOR_COL, ANCHOR_ROW));
    state.frozen_cols = crate::ColumnCount::from_host(FROZEN_COUNT);
    state.frozen_rows = crate::RowCount::from_host(FROZEN_COUNT);
    state.set_column_validator(crate::ColumnIndex::from_host(ACTIVE_COL_PUBLIC), |_| Ok(()));
    set_spreadsheet_cells(&mut state);
    debug_assert_eq!(state.grid.row_count().host(), TEST_GRID_ROWS_USIZE);
    debug_assert!(
        state
            .validators
            .contains_key(&crate::ColumnIndex::from_host(ACTIVE_COL_PUBLIC))
    );
    state
}

fn set_spreadsheet_cells(state: &mut super::model::SpreadsheetState) {
    state.grid.set(
        crate::cell::CellAddr::from_host(ACTIVE_COL, ACTIVE_ROW),
        crate::cell::CellValue::Formula {
            expr: "A1+3".to_string(),
            cached: Box::new(crate::cell::CellValue::Number(FORMULA_NUMBER_VALUE)),
        },
    );
    state.grid.set(
        crate::cell::CellAddr::from_host(ANCHOR_COL, ANCHOR_ROW),
        crate::cell::CellValue::Number(RANGE_NUMBER_VALUE),
    );
    state.grid.set(
        crate::cell::CellAddr::from_host(ACTIVE_COL, ANCHOR_ROW),
        crate::cell::CellValue::Text("label".to_string()),
    );
    debug_assert!(matches!(
        state
            .grid
            .get(crate::cell::CellAddr::from_host(ACTIVE_COL, ACTIVE_ROW)),
        crate::cell::CellValue::Formula { .. }
    ));
    debug_assert_eq!(
        state
            .grid
            .get(crate::cell::CellAddr::from_host(ANCHOR_COL, ANCHOR_ROW))
            .to_string(),
        RANGE_NUMBER_VALUE.to_string()
    );
}

fn projection_request() -> super::ProjectionRequest {
    super::ProjectionRequest::new(
        CHROME_WIDTH_CELLS,
        CHROME_VIEWPORT_ROWS,
        Some(super::HeaderGeometry {
            row_number_width_cells: CHROME_ROW_HEADER_WIDTH,
            header_height_cells: CHROME_HEADER_HEIGHT,
        }),
    )
}

fn diagnostic_exists(projection: &super::Projection, code: super::DiagnosticCode) -> bool {
    projection
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == code)
}
