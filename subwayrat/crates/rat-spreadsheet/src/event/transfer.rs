//! Clipboard copy/paste helpers for event handling.

const SINGLE_CELL_EXTENT: usize = 1;

pub(super) fn copy_selection(
    state: &crate::render::SpreadsheetState,
    clipboard: &mut super::types::Clipboard,
) -> bool {
    clipboard.cells.clear();
    let (start, end) = selected_bounds(state);
    let Some((width, height)) = inclusive_extent(start, end) else {
        return false;
    };
    debug_assert!(width.host() >= SINGLE_CELL_EXTENT);
    debug_assert!(height.host() >= SINGLE_CELL_EXTENT);
    clipboard.width = width;
    clipboard.height = height;
    copy_cells(state, clipboard, start, end);
    true
}

fn selected_bounds(
    state: &crate::render::SpreadsheetState,
) -> (crate::cell::CellAddr, crate::cell::CellAddr) {
    match crate::nav::get_selection(&state.cursor) {
        crate::nav::Selection::Range(range) => (range.start(), range.end()),
        crate::nav::Selection::None => (state.cursor.position, state.cursor.position),
    }
}

fn inclusive_extent(
    start: crate::cell::CellAddr,
    end: crate::cell::CellAddr,
) -> Option<(crate::ColumnCount, crate::RowCount)> {
    let width = end
        .column()
        .host()
        .checked_sub(start.column().host())?
        .checked_add(1)?;
    let height = end
        .row()
        .host()
        .checked_sub(start.row().host())?
        .checked_add(1)?;
    Some((
        crate::ColumnCount::from_host(width),
        crate::RowCount::from_host(height),
    ))
}

fn copy_cells(
    state: &crate::render::SpreadsheetState,
    clipboard: &mut super::types::Clipboard,
    start: crate::cell::CellAddr,
    end: crate::cell::CellAddr,
) {
    for row in start.row().host()..=end.row().host() {
        for col in start.column().host()..=end.column().host() {
            let addr = crate::cell::CellAddr::from_host(col, row);
            let rel_col = col.saturating_sub(start.column().host());
            let rel_row = row.saturating_sub(start.row().host());
            clipboard.cells.push((
                crate::ColumnCount::from_host(rel_col),
                crate::RowCount::from_host(rel_row),
                state.grid.get(addr).clone(),
            ));
        }
    }
}

pub(super) fn paste_clipboard(
    state: &mut crate::render::SpreadsheetState,
    clipboard: &super::types::Clipboard,
) -> bool {
    // A paste would change cells under an open edit, and cancelling that edit
    // writes its saved value back without recalculating dependents.
    if state.edit.editing {
        return false;
    }
    if clipboard.cells.is_empty() {
        return true;
    }
    debug_assert!(clipboard.width.host() >= SINGLE_CELL_EXTENT);
    debug_assert!(clipboard.height.host() >= SINGLE_CELL_EXTENT);
    let targets = clipboard
        .cells
        .iter()
        .map(|(column, row, _)| {
            target_addr(
                state.cursor.position,
                PasteOffset {
                    col_delta: *column,
                    row_delta: *row,
                },
            )
        })
        .collect::<Option<Vec<_>>>();
    let Some(targets) = targets else {
        return false;
    };
    paste_cells(state, clipboard, &targets);
    recalc_pasted_targets(state, &targets);
    true
}

fn paste_cells(
    state: &mut crate::render::SpreadsheetState,
    clipboard: &super::types::Clipboard,
    targets: &[crate::cell::CellAddr],
) {
    for (target, (_, _, value)) in targets.iter().copied().zip(&clipboard.cells) {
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
        state.dep_graph.clear_deps(target);
        return;
    };
    match crate::formula::parse(expr) {
        Ok(parsed) => {
            state.dep_graph.update_deps(target, &parsed);
            state.grid.set(
                target,
                super::graph::cached_formula_value(expr.clone(), &parsed, state),
            );
        }
        Err(_) => state.dep_graph.clear_deps(target),
    }
}

fn recalc_pasted_targets(
    state: &mut crate::render::SpreadsheetState,
    targets: &[crate::cell::CellAddr],
) {
    for target in targets {
        super::graph::recalc_dependents(state, *target);
    }
}

struct PasteOffset {
    col_delta: crate::ColumnCount,
    row_delta: crate::RowCount,
}

fn target_addr(
    origin: crate::cell::CellAddr,
    offset: PasteOffset,
) -> Option<crate::cell::CellAddr> {
    Some(crate::cell::CellAddr::from_host(
        origin
            .column()
            .host()
            .checked_add(offset.col_delta.host())?,
        origin.row().host().checked_add(offset.row_delta.host())?,
    ))
}
