//! Pure selection status aggregation for spreadsheet chrome.

const MAX_EXACT_AVERAGE_COUNT: u64 = 4_294_967_295;
const MAX_FORMULA_SUMMARY_DEPTH: usize = 32;
const SUMMARY_DIAGNOSTIC_CAPACITY: usize = 2;

pub(super) fn summarize_range(
    grid: &crate::cell::Grid,
    range: crate::cell::CellRange,
) -> super::SelectionStatusSummary {
    let normalized = normalize_range(range);
    let mut summary = super::SelectionStatusSummary {
        total_cells: total_cells(normalized),
        ..super::SelectionStatusSummary::empty()
    };
    debug_assert!(summary.total_cells >= summary.numeric_cells);
    let Some(clamped) = clamp_range_to_grid(grid, normalized) else {
        return summary;
    };

    for addr in clamped {
        summarize_cell(grid.get(addr), &mut summary);
    }
    summary.average = average(summary.sum, summary.numeric_cells);
    debug_assert!(summary.non_empty_cells <= summary.total_cells);
    debug_assert!(summary.numeric_cells <= summary.non_empty_cells);
    summary
}

pub(super) fn status_diagnostics(
    summary: &super::SelectionStatusSummary,
) -> Vec<super::Diagnostic> {
    let mut diagnostics = Vec::with_capacity(SUMMARY_DIAGNOSTIC_CAPACITY);
    if summary.has_errors {
        diagnostics.push(super::Diagnostic {
            code: super::DiagnosticCode::ErrorValue,
            message: super::support::DIAGNOSTIC_ERROR_VALUE,
        });
    }
    if summary.has_non_finite_numbers {
        diagnostics.push(super::Diagnostic {
            code: super::DiagnosticCode::NonFiniteNumber,
            message: super::support::DIAGNOSTIC_NON_FINITE_NUMBER,
        });
    }
    debug_assert!(diagnostics.len() <= SUMMARY_DIAGNOSTIC_CAPACITY);
    diagnostics
}

fn normalize_range(range: crate::cell::CellRange) -> crate::cell::CellRange {
    crate::cell::CellRange {
        start: crate::cell::CellAddr {
            col: range.start.col.min(range.end.col),
            row: range.start.row.min(range.end.row),
        },
        end: crate::cell::CellAddr {
            col: range.start.col.max(range.end.col),
            row: range.start.row.max(range.end.row),
        },
    }
}

fn total_cells(range: crate::cell::CellRange) -> u64 {
    let cols = range
        .end
        .col
        .saturating_sub(range.start.col)
        .saturating_add(1);
    let rows = range
        .end
        .row
        .saturating_sub(range.start.row)
        .saturating_add(1);
    u64_from_usize(cols).saturating_mul(u64_from_usize(rows))
}

fn clamp_range_to_grid(
    grid: &crate::cell::Grid,
    range: crate::cell::CellRange,
) -> Option<crate::cell::CellRange> {
    let max_col = grid.col_count().checked_sub(1)?;
    let max_row = grid.row_count().checked_sub(1)?;
    if range.start.col > max_col {
        return None;
    }
    if range.start.row > max_row {
        return None;
    }
    Some(crate::cell::CellRange {
        start: range.start,
        end: crate::cell::CellAddr {
            col: range.end.col.min(max_col),
            row: range.end.row.min(max_row),
        },
    })
}

fn summarize_cell(value: &crate::cell::CellValue, summary: &mut super::SelectionStatusSummary) {
    let Some(scalar) = scalar_cell_value(value, summary) else {
        debug_assert!(summary.numeric_cells <= summary.non_empty_cells);
        return;
    };
    match scalar {
        crate::cell::CellValue::Empty => {}
        crate::cell::CellValue::Number(number) => summarize_number(*number, summary),
        crate::cell::CellValue::Error(_) => summarize_error(summary),
        _ => {
            summary.non_empty_cells = summary.non_empty_cells.saturating_add(1);
        }
    }
    debug_assert!(summary.numeric_cells <= summary.non_empty_cells);
}

fn scalar_cell_value<'a>(
    value: &'a crate::cell::CellValue,
    summary: &mut super::SelectionStatusSummary,
) -> Option<&'a crate::cell::CellValue> {
    let mut current = value;
    for _ in 0..MAX_FORMULA_SUMMARY_DEPTH {
        match current {
            crate::cell::CellValue::Formula { cached, .. } => current = cached,
            _ => return Some(current),
        }
    }
    summary.non_empty_cells = summary.non_empty_cells.saturating_add(1);
    summary.has_errors = true;
    None
}

fn summarize_number(number: f64, summary: &mut super::SelectionStatusSummary) {
    summary.non_empty_cells = summary.non_empty_cells.saturating_add(1);
    if !number.is_finite() {
        summary.has_non_finite_numbers = true;
        return;
    }
    summary.numeric_cells = summary.numeric_cells.saturating_add(1);
    summary.sum += number;
    summary.minimum = Some(
        summary
            .minimum
            .map_or(number, |current| current.min(number)),
    );
    summary.maximum = Some(
        summary
            .maximum
            .map_or(number, |current| current.max(number)),
    );
    debug_assert!(summary.numeric_cells <= summary.non_empty_cells);
}

fn summarize_error(summary: &mut super::SelectionStatusSummary) {
    summary.non_empty_cells = summary.non_empty_cells.saturating_add(1);
    summary.has_errors = true;
}

fn average(sum: f64, numeric_cells: u64) -> Option<f64> {
    if numeric_cells == 0 {
        None
    } else {
        Some(sum / f64_from_u64(numeric_cells))
    }
}

fn f64_from_u64(value: u64) -> f64 {
    let clamped = value.min(MAX_EXACT_AVERAGE_COUNT);
    match u32::try_from(clamped) {
        Ok(converted) => f64::from(converted),
        Err(_) => f64::from(u32::MAX),
    }
}

fn u64_from_usize(value: usize) -> u64 {
    match u64::try_from(value) {
        Ok(converted) => converted,
        Err(_) => u64::MAX,
    }
}
