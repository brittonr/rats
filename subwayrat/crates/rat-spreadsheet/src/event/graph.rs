//! Formula dependency recalculation helpers for event handling.

pub(super) fn recalc_dependents(
    state: &mut crate::render::SpreadsheetState,
    changed: crate::cell::CellAddr,
) {
    match state.dep_graph.get_recalc_order(changed) {
        Ok(order) => recalc_order(state, order),
        Err(_) => mark_dependents_cycle(state, changed),
    }
}

fn mark_dependents_cycle(
    state: &mut crate::render::SpreadsheetState,
    changed: crate::cell::CellAddr,
) {
    for dep in state.dep_graph.get_dependents(changed) {
        state.grid.set(
            dep,
            crate::cell::CellValue::Error(crate::cell::CellError::CycleError),
        );
    }
}

fn recalc_order(state: &mut crate::render::SpreadsheetState, order: Vec<crate::cell::CellAddr>) {
    for dep_addr in order {
        recalc_formula_cell(state, dep_addr);
    }
}

fn recalc_formula_cell(
    state: &mut crate::render::SpreadsheetState,
    dep_addr: crate::cell::CellAddr,
) {
    let cell = state.grid.get(dep_addr).clone();
    let crate::cell::CellValue::Formula { expr, .. } = cell else {
        return;
    };
    let value = match crate::formula::parse(&expr) {
        Ok(parsed) => cached_formula_value(expr, &parsed, state),
        Err(_) => crate::cell::CellValue::Error(crate::cell::CellError::ParseError),
    };
    state.grid.set(dep_addr, value);
}

pub(super) fn cached_formula_value(
    expr: String,
    parsed: &crate::formula::Expr,
    state: &crate::render::SpreadsheetState,
) -> crate::cell::CellValue {
    let cached = crate::formula::evaluate_with_registry(parsed, &state.grid, &state.fn_registry);
    crate::cell::CellValue::Formula {
        expr,
        cached: Box::new(cached),
    }
}

/// Point the dependency links of `addr` at the content it holds now.
///
/// A restored formula (undo) is linked again and its cached result refreshed
/// against the current grid; any other content drops the cell's links.
pub(super) fn relink_cell(
    state: &mut crate::render::SpreadsheetState,
    addr: crate::cell::CellAddr,
) {
    let crate::cell::CellValue::Formula { expr, .. } = state.grid.get(addr).clone() else {
        state.dep_graph.clear_deps(addr);
        return;
    };
    match crate::formula::parse(&expr) {
        Ok(parsed) => {
            state.dep_graph.update_deps(addr, &parsed);
            let value = cached_formula_value(expr, &parsed, state);
            state.grid.set(addr, value);
        }
        Err(_) => state.dep_graph.clear_deps(addr),
    }
}
