//! Support helpers for chrome diagnostics and header affordances.

pub(super) const DIAGNOSTIC_ERROR_VALUE: &str = "selection contains an error value";
pub(super) const DIAGNOSTIC_NON_FINITE_NUMBER: &str = "selection contains a non-finite number";
const DIAGNOSTIC_ACTIVE_TARGET_OUT_OF_BOUNDS: &str = "active target is outside the grid";
const DIAGNOSTIC_SELECTION_OUT_OF_BOUNDS: &str = "selection extends outside the grid";
const DIAGNOSTIC_TINY_CHROME_AREA: &str = "chrome area is too small";
const DIAGNOSTIC_MISSING_HEADER_GEOMETRY: &str = "header geometry is missing";
const DIAGNOSTIC_INVALID_HEADER_GEOMETRY: &str = "header geometry has no visible header";
const DIAGNOSTIC_CODE_COUNT: usize = 7;
const MIN_CHROME_WIDTH_CELLS: u16 = 4;
const MIN_VIEWPORT_ROWS: u16 = 1;

pub(super) fn collect(
    state: &super::super::model::SpreadsheetState,
    request: super::ProjectionRequest,
    active: crate::cell::CellAddr,
    range: crate::cell::CellRange,
) -> Vec<super::Diagnostic> {
    let mut diagnostics = Vec::with_capacity(DIAGNOSTIC_CODE_COUNT);
    debug_assert!(diagnostics.is_empty());
    if let Some(diagnostic) = active_target_issue(state, active) {
        diagnostics.push(diagnostic);
    }
    if let Some(diagnostic) = selection_issue(state, range) {
        diagnostics.push(diagnostic);
    }
    if let Some(diagnostic) = area_issue(request) {
        diagnostics.push(diagnostic);
    }
    if let Some(diagnostic) = header_issue(request) {
        diagnostics.push(diagnostic);
    }
    debug_assert!(diagnostics.len() <= DIAGNOSTIC_CODE_COUNT);
    diagnostics
}

pub(super) fn project_header_affordances(
    state: &super::super::model::SpreadsheetState,
    request: super::ProjectionRequest,
) -> (Vec<super::HeaderAffordance>, Vec<super::HeaderAffordance>) {
    let Some(geometry) = request.header_geometry else {
        return (Vec::new(), Vec::new());
    };
    if header_projection_is_hidden(request, geometry) {
        return (Vec::new(), Vec::new());
    }
    let column_headers = visible_columns(state, request.width_cells, geometry);
    let row_headers = visible_rows(state, request.viewport_rows);
    debug_assert!(column_headers.len() <= state.grid.col_count());
    debug_assert!(row_headers.len() <= state.grid.row_count());
    (column_headers, row_headers)
}

fn active_target_issue(
    state: &super::super::model::SpreadsheetState,
    active: crate::cell::CellAddr,
) -> Option<super::Diagnostic> {
    if addr_in_grid(state, active) {
        None
    } else {
        Some(diagnostic(
            super::DiagnosticCode::ActiveTargetOutOfBounds,
            DIAGNOSTIC_ACTIVE_TARGET_OUT_OF_BOUNDS,
        ))
    }
}

fn selection_issue(
    state: &super::super::model::SpreadsheetState,
    range: crate::cell::CellRange,
) -> Option<super::Diagnostic> {
    if range_in_grid(state, range) {
        None
    } else {
        Some(diagnostic(
            super::DiagnosticCode::SelectionOutOfBounds,
            DIAGNOSTIC_SELECTION_OUT_OF_BOUNDS,
        ))
    }
}

fn area_issue(request: super::ProjectionRequest) -> Option<super::Diagnostic> {
    if !is_tiny_area(request) {
        None
    } else {
        Some(diagnostic(
            super::DiagnosticCode::TinyChromeArea,
            DIAGNOSTIC_TINY_CHROME_AREA,
        ))
    }
}

fn header_issue(request: super::ProjectionRequest) -> Option<super::Diagnostic> {
    let Some(geometry) = request.header_geometry else {
        return Some(diagnostic(
            super::DiagnosticCode::MissingHeaderGeometry,
            DIAGNOSTIC_MISSING_HEADER_GEOMETRY,
        ));
    };
    if header_geometry_is_valid(geometry) {
        None
    } else {
        Some(diagnostic(
            super::DiagnosticCode::InvalidHeaderGeometry,
            DIAGNOSTIC_INVALID_HEADER_GEOMETRY,
        ))
    }
}

fn diagnostic(code: super::DiagnosticCode, message: &'static str) -> super::Diagnostic {
    super::Diagnostic { code, message }
}

fn addr_in_grid(
    state: &super::super::model::SpreadsheetState,
    addr: crate::cell::CellAddr,
) -> bool {
    if addr.col >= state.grid.col_count() {
        return false;
    }
    addr.row < state.grid.row_count()
}

fn range_in_grid(
    state: &super::super::model::SpreadsheetState,
    range: crate::cell::CellRange,
) -> bool {
    if !addr_in_grid(state, range.start) {
        return false;
    }
    addr_in_grid(state, range.end)
}

fn is_tiny_area(request: super::ProjectionRequest) -> bool {
    if request.width_cells < MIN_CHROME_WIDTH_CELLS {
        return true;
    }
    request.viewport_rows < MIN_VIEWPORT_ROWS
}

fn header_projection_is_hidden(
    request: super::ProjectionRequest,
    geometry: super::HeaderGeometry,
) -> bool {
    if !header_geometry_is_valid(geometry) {
        return true;
    }
    is_tiny_area(request)
}

fn header_geometry_is_valid(geometry: super::HeaderGeometry) -> bool {
    if geometry.row_number_width_cells == 0 {
        return false;
    }
    geometry.header_height_cells != 0
}

fn visible_columns(
    state: &super::super::model::SpreadsheetState,
    width_cells: u16,
    geometry: super::HeaderGeometry,
) -> Vec<super::HeaderAffordance> {
    let first_col = super::super::core::usize_from_public_count(state.scroll.offset_col);
    let max_columns = state.grid.col_count().saturating_sub(first_col);
    let mut remaining_width = width_cells.saturating_sub(geometry.row_number_width_cells);
    let mut headers = Vec::with_capacity(max_columns);
    debug_assert!(remaining_width <= width_cells);
    for col in first_col..state.grid.col_count() {
        if remaining_width == 0 {
            break;
        }
        let width = state.col_width_at(col).min(remaining_width);
        if width == 0 {
            break;
        }
        headers.push(column_header(state, col));
        remaining_width = remaining_width.saturating_sub(width);
        debug_assert!(headers.len() <= state.grid.col_count());
    }
    headers
}

fn column_header(
    state: &super::super::model::SpreadsheetState,
    col: usize,
) -> super::HeaderAffordance {
    super::HeaderAffordance {
        kind: super::HeaderAffordanceKind::Column,
        index: col,
        label: super::super::core::col_name(col),
        frozen: u64_from_usize(col) < state.frozen_cols,
    }
}

fn visible_rows(
    state: &super::super::model::SpreadsheetState,
    viewport_rows: u16,
) -> Vec<super::HeaderAffordance> {
    let first_row = super::super::core::usize_from_public_count(state.scroll.offset_row);
    let visible_rows = usize::from(viewport_rows);
    let last_visible_row = first_row
        .saturating_add(visible_rows)
        .min(state.grid.row_count());
    let mut headers = Vec::with_capacity(last_visible_row.saturating_sub(first_row));
    debug_assert!(last_visible_row <= state.grid.row_count());
    for row in first_row..last_visible_row {
        headers.push(row_header(state, row));
        debug_assert!(headers.len() <= state.grid.row_count());
    }
    headers
}

fn row_header(
    state: &super::super::model::SpreadsheetState,
    row: usize,
) -> super::HeaderAffordance {
    super::HeaderAffordance {
        kind: super::HeaderAffordanceKind::Row,
        index: row,
        label: row
            .saturating_add(super::super::core::ROW_NUMBER_DISPLAY_OFFSET)
            .to_string(),
        frozen: u64_from_usize(row) < state.frozen_rows,
    }
}

fn u64_from_usize(value: usize) -> u64 {
    match u64::try_from(value) {
        Ok(converted) => converted,
        Err(_) => u64::MAX,
    }
}
