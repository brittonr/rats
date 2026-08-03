//! Pure selection status aggregation for spreadsheet chrome.

const MAX_EXACT_AVERAGE_COUNT: u64 = 4_294_967_295;
const MAX_FORMULA_SUMMARY_DEPTH: usize = 32;
const SUMMARY_DIAGNOSTIC_CAPACITY: usize = 3;
const DIAGNOSTIC_RANGE_SIZE_OVERFLOW: &str = "selection range size is not representable";

pub(super) fn summarize_range(
    grid: &crate::cell::Grid,
    range: crate::cell::CellRange,
) -> super::SelectionStatusSummary {
    let normalized = normalize_range(range);
    let total_cells = total_cells(normalized);
    let mut summary = super::SelectionStatusSummary {
        total_cells: total_cells.unwrap_or_default(),
        has_size_overflow: total_cells.is_none(),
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
    if summary.has_size_overflow {
        diagnostics.push(super::Diagnostic {
            code: super::DiagnosticCode::RangeSizeOverflow,
            message: DIAGNOSTIC_RANGE_SIZE_OVERFLOW,
        });
    }
    debug_assert!(diagnostics.len() <= SUMMARY_DIAGNOSTIC_CAPACITY);
    diagnostics
}

fn normalize_range(range: crate::cell::CellRange) -> crate::cell::CellRange {
    crate::cell::CellRange::new(range.start(), range.end())
}

fn total_cells(range: crate::cell::CellRange) -> Option<u64> {
    let cols = range
        .end()
        .column()
        .host()
        .checked_sub(range.start().column().host())?
        .checked_add(1)?;
    let rows = range
        .end()
        .row()
        .host()
        .checked_sub(range.start().row().host())?
        .checked_add(1)?;
    u64::try_from(cols)
        .ok()?
        .checked_mul(u64::try_from(rows).ok()?)
}

fn clamp_range_to_grid(
    grid: &crate::cell::Grid,
    range: crate::cell::CellRange,
) -> Option<crate::cell::CellRange> {
    let max_col = grid.col_count().host().checked_sub(1)?;
    let max_row = grid.row_count().host().checked_sub(1)?;
    if range.start().column().host() > max_col {
        return None;
    }
    if range.start().row().host() > max_row {
        return None;
    }
    Some(crate::cell::CellRange::new(
        range.start(),
        crate::cell::CellAddr::from_host(
            range.end().column().host().min(max_col),
            range.end().row().host().min(max_row),
        ),
    ))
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
