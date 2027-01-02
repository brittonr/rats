//! Event action dispatcher implementation.

const FORMULA_MARKER: char = '=';
const FORMULA_TEXT_PREFIX: &str = "=";
const REJECTED_FORMULA_PREFIX: char = ' ';

pub fn handle_action(
    state: &mut crate::render::SpreadsheetState,
    action: super::types::Action,
    clipboard: &mut super::types::Clipboard,
) -> bool {
    debug_assert!(state.edit.cursor_pos <= state.edit.buffer.len());
    match action {
        super::types::Action::MoveUp
        | super::types::Action::MoveDown
        | super::types::Action::MoveLeft
        | super::types::Action::MoveRight
        | super::types::Action::MoveHome
        | super::types::Action::MoveEnd
        | super::types::Action::MoveHomeAll
        | super::types::Action::MoveEndAll
        | super::types::Action::PageUp
        | super::types::Action::PageDown
        | super::types::Action::Tab
        | super::types::Action::TabBack => move_cursor(state, action),
        super::types::Action::EnterEdit(ch) => start_edit(state, ch),
        super::types::Action::FocusFormulaBar => super::formula::focus(state),
        super::types::Action::SetFormulaBarText(input) => super::formula::set_text(state, input),
        super::types::Action::SetFormulaBarTarget(label) => {
            super::formula::set_target(state, &label)
        }
        super::types::Action::CommitEdit => finish_edit(state),
        super::types::Action::CancelEdit => cancel_edit(state),
        super::types::Action::Undo => undo_last_edit(state),
        super::types::Action::Copy => super::transfer::copy_selection(state, clipboard),
        super::types::Action::Paste => super::transfer::paste_clipboard(state, clipboard),
        super::types::Action::StartSelection => start_selection(state),
        super::types::Action::ClearSelection => clear_selection(state),
        super::types::Action::ClickCell(addr) => click_cell(state, addr),
        super::types::Action::DeleteContent => delete_content(state),
        super::types::Action::TypeChar(ch) => type_char(state, ch),
        super::types::Action::Backspace => backspace(state),
        super::types::Action::Delete => delete_char(state),
        super::types::Action::EditCursorLeft => edit_cursor_left(state),
        super::types::Action::EditCursorRight => edit_cursor_right(state),
    }
}

fn move_cursor(state: &mut crate::render::SpreadsheetState, action: super::types::Action) -> bool {
    if state.edit.editing && !allows_editing_move(&action) {
        return false;
    }
    if state.edit.editing {
        commit_edit(state);
        if state.edit.editing {
            // The commit was rejected and the edit reopened: stay in the cell.
            return false;
        }
    }
    crate::nav::clear_selection(&mut state.cursor);
    apply_cursor_move(state, action);
    state.scroll.ensure_visible(state.cursor.position);
    true
}

fn allows_editing_move(action: &super::types::Action) -> bool {
    matches!(
        action,
        super::types::Action::Tab | super::types::Action::TabBack
    )
}

fn apply_cursor_move(state: &mut crate::render::SpreadsheetState, action: super::types::Action) {
    match action {
        super::types::Action::MoveUp => crate::nav::move_up(&mut state.cursor, &state.grid),
        super::types::Action::MoveDown => crate::nav::move_down(&mut state.cursor, &state.grid),
        super::types::Action::MoveLeft => crate::nav::move_left(&mut state.cursor, &state.grid),
        super::types::Action::MoveRight => crate::nav::move_right(&mut state.cursor, &state.grid),
        super::types::Action::MoveHome => crate::nav::move_home(&mut state.cursor, &state.grid),
        super::types::Action::MoveEnd => crate::nav::move_end(&mut state.cursor, &state.grid),
        super::types::Action::MoveHomeAll => {
            crate::nav::move_home_all(&mut state.cursor, &state.grid);
        }
        super::types::Action::MoveEndAll => {
            crate::nav::move_end_all(&mut state.cursor, &state.grid)
        }
        super::types::Action::PageUp => {
            crate::nav::move_page_up(&mut state.cursor, &state.grid, state.scroll.visible_rows);
        }
        super::types::Action::PageDown => {
            crate::nav::move_page_down(&mut state.cursor, &state.grid, state.scroll.visible_rows);
        }
        super::types::Action::Tab => crate::nav::move_tab(&mut state.cursor, &state.grid),
        super::types::Action::TabBack => crate::nav::move_tab_back(&mut state.cursor, &state.grid),
        _ => debug_assert!(false, "non-navigation action reached cursor movement"),
    }
}

pub(super) fn start_edit(state: &mut crate::render::SpreadsheetState, ch: Option<char>) -> bool {
    if !state.edit.editing {
        let current = state.grid.get(state.cursor.position);
        state.edit.previous_value = Some(current.clone());
        match ch {
            Some(c) => start_fresh_edit(state, c),
            None => state.edit.start_edit(cell_to_edit_text(current)),
        }
    }
    true
}

fn start_fresh_edit(state: &mut crate::render::SpreadsheetState, ch: char) {
    state.edit.start_edit(String::new());
    state.edit.insert_char(ch);
}

fn cell_to_edit_text(value: &crate::cell::CellValue) -> String {
    match value {
        crate::cell::CellValue::Formula { expr, .. } => format!("{FORMULA_TEXT_PREFIX}{expr}"),
        crate::cell::CellValue::Empty => String::new(),
        other => other.to_string(),
    }
}

fn finish_edit(state: &mut crate::render::SpreadsheetState) -> bool {
    if state.edit.editing {
        commit_edit(state);
    }
    true
}

pub(super) fn commit_edit(state: &mut crate::render::SpreadsheetState) {
    let addr = state.cursor.position;
    let input = state.edit.commit_buffer();
    debug_assert!(!state.edit.editing);
    debug_assert!(state.edit.buffer.is_empty());
    if state.validate_input(addr.column(), &input).is_err() {
        state.edit.start_edit(input);
        return;
    }
    let Some(value) = parse_committed_value(state, addr, &input) else {
        state.edit.start_edit(input);
        return;
    };
    let prev = state.grid.get(addr).clone();
    state.last_undo = Some((addr, prev));
    if !matches!(value, crate::cell::CellValue::Formula { .. }) {
        // A plain value reads nothing: drop the links of the formula it replaces.
        state.dep_graph.clear_deps(addr);
    }
    state.grid.set(addr, value);
    super::graph::recalc_dependents(state, addr);
}

fn parse_committed_value(
    state: &mut crate::render::SpreadsheetState,
    addr: crate::cell::CellAddr,
    input: &str,
) -> Option<crate::cell::CellValue> {
    if let Some(expr) = formula_body(input) {
        return parse_formula_value(state, addr, expr);
    }
    if let Ok(n) = input.parse::<f64>()
        && n.is_finite()
    {
        return Some(crate::cell::CellValue::Number(n));
    }
    Some(parse_literal_value(input))
}

fn formula_body(input: &str) -> Option<&str> {
    let body = input.strip_prefix(FORMULA_MARKER)?;
    if body.is_empty() || body.starts_with(REJECTED_FORMULA_PREFIX) {
        None
    } else {
        Some(body)
    }
}

fn parse_formula_value(
    state: &mut crate::render::SpreadsheetState,
    addr: crate::cell::CellAddr,
    expr: &str,
) -> Option<crate::cell::CellValue> {
    match crate::formula::parse(expr) {
        Ok(parsed) => {
            state.dep_graph.update_deps(addr, &parsed);
            Some(super::graph::cached_formula_value(
                expr.to_string(),
                &parsed,
                state,
            ))
        }
        Err(_) => None,
    }
}

fn parse_literal_value(input: &str) -> crate::cell::CellValue {
    if input.eq_ignore_ascii_case("true") {
        crate::cell::CellValue::Boolean(true)
    } else if input.eq_ignore_ascii_case("false") {
        crate::cell::CellValue::Boolean(false)
    } else if input.is_empty() {
        crate::cell::CellValue::Empty
    } else {
        crate::cell::CellValue::Text(input.to_string())
    }
}

fn cancel_edit(state: &mut crate::render::SpreadsheetState) -> bool {
    if let Some(prev) = state.edit.editing.then(|| state.edit.cancel()).flatten() {
        state.grid.set(state.cursor.position, prev);
    }
    true
}

fn undo_last_edit(state: &mut crate::render::SpreadsheetState) -> bool {
    if let Some((addr, prev_value)) = (!state.edit.editing)
        .then(|| state.last_undo.take())
        .flatten()
    {
        state.grid.set(addr, prev_value);
        super::graph::relink_cell(state, addr);
        super::graph::recalc_dependents(state, addr);
    }
    true
}

fn start_selection(state: &mut crate::render::SpreadsheetState) -> bool {
    crate::nav::start_selection(&mut state.cursor);
    true
}

fn clear_selection(state: &mut crate::render::SpreadsheetState) -> bool {
    crate::nav::clear_selection(&mut state.cursor);
    true
}

fn click_cell(state: &mut crate::render::SpreadsheetState, addr: crate::cell::CellAddr) -> bool {
    if state.edit.editing {
        commit_edit(state);
        if state.edit.editing {
            // The commit was rejected and the edit reopened: stay in the cell.
            return false;
        }
    }
    crate::nav::clear_selection(&mut state.cursor);
    state.cursor.position = addr;
    state.scroll.ensure_visible(addr);
    true
}

fn delete_content(state: &mut crate::render::SpreadsheetState) -> bool {
    if !state.edit.editing {
        let addr = state.cursor.position;
        let prev = state.grid.get(addr).clone();
        state.last_undo = Some((addr, prev));
        state.grid.set(addr, crate::cell::CellValue::Empty);
        state.dep_graph.clear_deps(addr);
        super::graph::recalc_dependents(state, addr);
    }
    true
}

fn type_char(state: &mut crate::render::SpreadsheetState, ch: char) -> bool {
    if state.edit.editing {
        state.edit.insert_char(ch);
    }
    true
}

fn backspace(state: &mut crate::render::SpreadsheetState) -> bool {
    if state.edit.editing {
        state.edit.backspace();
    }
    true
}

fn delete_char(state: &mut crate::render::SpreadsheetState) -> bool {
    if state.edit.editing {
        state.edit.delete_char();
    }
    true
}

fn edit_cursor_left(state: &mut crate::render::SpreadsheetState) -> bool {
    if state.edit.editing {
        state.edit.move_cursor_left();
    }
    true
}

fn edit_cursor_right(state: &mut crate::render::SpreadsheetState) -> bool {
    if state.edit.editing {
        state.edit.move_cursor_right();
    }
    true
}
