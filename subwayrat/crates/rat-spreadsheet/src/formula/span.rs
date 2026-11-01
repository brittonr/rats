//! Range geometry and cell-value coercion for formulas.

const SINGLE_VALUE_COUNT: usize = 1;
const MAX_EVAL_VALUES: usize = 4096;

pub(super) fn normalized_range(
    start: crate::cell::CellAddr,
    end: crate::cell::CellAddr,
) -> crate::cell::CellRange {
    crate::cell::CellRange::new(start, end)
}

pub(super) fn range_cell_count(
    range: crate::cell::CellRange,
) -> Result<usize, crate::cell::CellError> {
    let cols = range
        .end()
        .column()
        .host()
        .checked_sub(range.start().column().host())
        .and_then(|value| value.checked_add(SINGLE_VALUE_COUNT))
        .ok_or(crate::cell::CellError::ValueError)?;
    let rows = range
        .end()
        .row()
        .host()
        .checked_sub(range.start().row().host())
        .and_then(|value| value.checked_add(SINGLE_VALUE_COUNT))
        .ok_or(crate::cell::CellError::ValueError)?;
    cols.checked_mul(rows)
        .filter(|count| *count <= MAX_EVAL_VALUES)
        .ok_or(crate::cell::CellError::ValueError)
}

/// One cell read as a value by an expression or a range.
///
/// A cell keeps its own value here: formulas contribute their cached result, text and blanks stay
/// as they are, and an error stays an error. `SUM` and friends ignore text and blanks and propagate
/// errors; resolving text to `#VALUE!` first would make a word and an error indistinguishable, and
/// arithmetic with text still reports `#VALUE!` at the operator.
pub(super) fn cell_value(value: &crate::cell::CellValue) -> crate::cell::CellValue {
    match value {
        crate::cell::CellValue::Formula { cached, .. } => (**cached).clone(),
        other => other.clone(),
    }
}
