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
