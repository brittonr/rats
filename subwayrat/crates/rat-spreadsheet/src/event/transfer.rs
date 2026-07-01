//! Clipboard copy/paste helpers for event handling.

const SINGLE_CELL_EXTENT: usize = 1;

pub(super) fn copy_selection(
    state: &crate::render::SpreadsheetState,
    clipboard: &mut super::types::Clipboard,
) -> bool {
    clipboard.cells.clear();
    let (start, end) = selected_bounds(state);
    let (width, height) = inclusive_extent(start, end);
    debug_assert!(width >= SINGLE_CELL_EXTENT);
    debug_assert!(height >= SINGLE_CELL_EXTENT);
    clipboard.width = width;
    clipboard.height = height;
    copy_cells(state, clipboard, start, end);
    true
}

fn selected_bounds(
    state: &crate::render::SpreadsheetState,
) -> (crate::cell::CellAddr, crate::cell::CellAddr) {
    match crate::nav::get_selection(&state.cursor) {
        crate::nav::Selection::Range(range) => (range.start, range.end),
        crate::nav::Selection::None => (state.cursor.position, state.cursor.position),
    }
}

fn inclusive_extent(start: crate::cell::CellAddr, end: crate::cell::CellAddr) -> (usize, usize) {
    let width = end
        .col
        .saturating_sub(start.col)
        .saturating_add(SINGLE_CELL_EXTENT);
    let height = end
        .row
        .saturating_sub(start.row)
        .saturating_add(SINGLE_CELL_EXTENT);
    (width, height)
}

fn copy_cells(
    state: &crate::render::SpreadsheetState,
    clipboard: &mut super::types::Clipboard,
    start: crate::cell::CellAddr,
    end: crate::cell::CellAddr,
) {
    for row in start.row..=end.row {
        for col in start.col..=end.col {
            let addr = crate::cell::CellAddr { col, row };
            let rel_col = col.saturating_sub(start.col);
            let rel_row = row.saturating_sub(start.row);
            clipboard
                .cells
                .push((rel_col, rel_row, state.grid.get(addr).clone()));
        }
    }
}

pub(super) fn paste_clipboard(
    state: &mut crate::render::SpreadsheetState,
    clipboard: &super::types::Clipboard,
) -> bool {
    if clipboard.cells.is_empty() {
        return true;
    }
    debug_assert!(clipboard.width >= SINGLE_CELL_EXTENT);
    debug_assert!(clipboard.height >= SINGLE_CELL_EXTENT);
    paste_cells(state, clipboard);
    recalc_pasted_targets(state, clipboard);
    true
}

fn paste_cells(state: &mut crate::render::SpreadsheetState, clipboard: &super::types::Clipboard) {
    let origin = state.cursor.position;
    for (rel_col, rel_row, value) in &clipboard.cells {
        let target = target_addr(
            origin,
            PasteOffset {
                col_delta: *rel_col,
                row_delta: *rel_row,
            },
        );
        state.grid.set(target, value.clone());
        update_pasted_formula(state, target, value);
    }
}

fn update_pasted_formula(
    state: &mut crate::render::SpreadsheetState,
    target: crate::cell::CellAddr,
    value: &crate::cell::CellValue,
) {
    let crate::cell::CellValue::Formula { expr, .. } = value else {
        return;
    };
    if let Ok(parsed) = crate::formula::parse(expr) {
        state.dep_graph.update_deps(target, &parsed);
        state.grid.set(
            target,
            super::graph::cached_formula_value(expr.clone(), &parsed, state),
        );
    }
}

fn recalc_pasted_targets(
    state: &mut crate::render::SpreadsheetState,
    clipboard: &super::types::Clipboard,
) {
    let origin = state.cursor.position;
    for (rel_col, rel_row, _) in &clipboard.cells {
        super::graph::recalc_dependents(
            state,
            target_addr(
                origin,
                PasteOffset {
                    col_delta: *rel_col,
                    row_delta: *rel_row,
                },
            ),
        );
    }
}

struct PasteOffset {
    col_delta: usize,
    row_delta: usize,
}

fn target_addr(origin: crate::cell::CellAddr, offset: PasteOffset) -> crate::cell::CellAddr {
    crate::cell::CellAddr {
        col: origin.col.saturating_add(offset.col_delta),
        row: origin.row.saturating_add(offset.row_delta),
    }
}
