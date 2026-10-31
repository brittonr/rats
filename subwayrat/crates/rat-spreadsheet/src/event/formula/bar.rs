//! Formula/name-bar action helpers.

pub(super) fn focus(state: &mut crate::render::SpreadsheetState) -> bool {
    super::core::start_edit(state, None)
}

pub(super) fn set_text(state: &mut crate::render::SpreadsheetState, input: String) -> bool {
    if !state.edit.editing {
        super::core::start_edit(state, None);
    }
    state.edit.start_edit(input);
    true
}

pub(super) fn set_target(state: &mut crate::render::SpreadsheetState, label: &str) -> bool {
    let Some(addr) = parse_a1_label(label) else {
        return false;
    };
    if !addr_in_grid(state, addr) {
        return false;
    }
    // Only commit once the target is known to be reachable, so a bad label
    // cannot close the edit as a side effect.
    if state.edit.editing {
        super::core::commit_edit(state);
        if state.edit.editing {
            return false;
        }
    }
    crate::nav::clear_selection(&mut state.cursor);
    state.cursor.position = addr;
    state.scroll.ensure_visible(addr);
    true
}

fn parse_a1_label(label: &str) -> Option<crate::cell::CellAddr> {
    label.trim().parse().ok()
}

fn addr_in_grid(state: &crate::render::SpreadsheetState, addr: crate::cell::CellAddr) -> bool {
    if addr.column().host() >= state.grid.col_count().host() {
        return false;
    }
    addr.row().host() < state.grid.row_count().host()
}
