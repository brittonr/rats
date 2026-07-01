//! Range geometry and cell-value coercion for formulas.

const SINGLE_VALUE_COUNT: usize = 1;
const MAX_EVAL_VALUES: usize = 4096;

#[derive(Debug, Clone, Copy)]
pub(super) struct NormalizedRange {
    pub(super) start_col: usize,
    pub(super) end_col: usize,
    pub(super) start_row: usize,
    pub(super) end_row: usize,
}

pub(super) fn normalized_range(
    start: crate::cell::CellAddr,
    end: crate::cell::CellAddr,
) -> NormalizedRange {
    NormalizedRange {
        start_col: start.col.min(end.col),
        end_col: start.col.max(end.col),
        start_row: start.row.min(end.row),
        end_row: start.row.max(end.row),
    }
}

pub(super) fn range_cell_count(range: NormalizedRange) -> Result<usize, crate::cell::CellError> {
    let cols = range
        .end_col
        .saturating_sub(range.start_col)
        .saturating_add(SINGLE_VALUE_COUNT);
    let rows = range
        .end_row
        .saturating_sub(range.start_row)
        .saturating_add(SINGLE_VALUE_COUNT);
    cols.checked_mul(rows)
        .filter(|count| *count <= MAX_EVAL_VALUES)
        .ok_or(crate::cell::CellError::ValueError)
}

pub(super) fn resolve_cell_value(value: &crate::cell::CellValue) -> crate::cell::CellValue {
    match value {
        crate::cell::CellValue::Formula { cached, .. } => (**cached).clone(),
        crate::cell::CellValue::Text(s) => match s.parse::<f64>() {
            Ok(n) => crate::cell::CellValue::Number(n),
            Err(_) => crate::cell::CellValue::Error(crate::cell::CellError::ValueError),
        },
        other => other.clone(),
    }
}
