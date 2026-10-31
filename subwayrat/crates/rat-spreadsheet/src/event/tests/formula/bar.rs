const TARGET_B1: &str = "B1";
const TARGET_C1: &str = "C1";
const INVALID_TARGET: &str = "not-a-cell";
const OUT_OF_BOUNDS_TARGET: &str = "Z99";
const INITIAL_VALUE: f64 = 7.0;
const FIRST_VALUE: f64 = 5.0;
const SECOND_VALUE: f64 = 9.0;
const DEPENDENT_DELTA: f64 = 1.0;
const DEPENDENT_FORMULA: &str = "=B1+1";
const INVALID_FORMULA: &str = "=A1+";
const INVALID_TEXT: &str = "abc";

#[test]
fn commits_value_and_undo() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();

    set_target(&mut state, &mut clip, TARGET_B1);
    set_text(&mut state, &mut clip, FIRST_VALUE.to_string());
    commit(&mut state, &mut clip);
    assert_eq!(
        cell_value(&state, super::COL_B),
        crate::cell::CellValue::Number(FIRST_VALUE)
    );

    set_text(&mut state, &mut clip, SECOND_VALUE.to_string());
    commit(&mut state, &mut clip);
    assert_eq!(
        cell_value(&state, super::COL_B),
        crate::cell::CellValue::Number(SECOND_VALUE)
    );

    assert!(super::dispatch(
        &mut state,
        super::super::Action::Undo,
        &mut clip
    ));
    assert_eq!(
        cell_value(&state, super::COL_B),
        crate::cell::CellValue::Number(FIRST_VALUE)
    );
}

#[test]
fn recalculates_dependents() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();

    set_target(&mut state, &mut clip, TARGET_B1);
    set_text(&mut state, &mut clip, FIRST_VALUE.to_string());
    commit(&mut state, &mut clip);
    set_target(&mut state, &mut clip, TARGET_C1);
    set_text(&mut state, &mut clip, DEPENDENT_FORMULA.to_string());
    commit(&mut state, &mut clip);
    assert_dependent(&state, FIRST_VALUE + DEPENDENT_DELTA);

    set_target(&mut state, &mut clip, TARGET_B1);
    set_text(&mut state, &mut clip, SECOND_VALUE.to_string());
    commit(&mut state, &mut clip);
    assert_dependent(&state, SECOND_VALUE + DEPENDENT_DELTA);
}

#[test]
fn rejects_invalid_target_validator_parse_and_cancel() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();
    let active_addr = active_addr();
    state
        .grid
        .set(active_addr, crate::cell::CellValue::Number(INITIAL_VALUE));

    assert!(!super::dispatch(
        &mut state,
        super::super::Action::SetFormulaBarTarget(INVALID_TARGET.to_string()),
        &mut clip,
    ));
    assert!(!super::dispatch(
        &mut state,
        super::super::Action::SetFormulaBarTarget(OUT_OF_BOUNDS_TARGET.to_string()),
        &mut clip,
    ));
    assert_eq!(state.cursor.position, active_addr);

    reject_validator(&mut state, &mut clip, active_addr);
    reject_parse(&mut state, &mut clip, active_addr);
    reject_cancel(&mut state, &mut clip, active_addr);
}

#[test]
fn invalid_target_leaves_the_open_edit_uncommitted() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();
    set_text(&mut state, &mut clip, FIRST_VALUE.to_string());

    assert!(!super::dispatch(
        &mut state,
        super::super::Action::SetFormulaBarTarget(INVALID_TARGET.to_string()),
        &mut clip,
    ));

    assert!(state.edit.editing);
    assert_eq!(
        *state.grid.get(active_addr()),
        crate::cell::CellValue::Empty
    );
}

fn reject_validator(
    state: &mut crate::render::SpreadsheetState,
    clip: &mut super::super::Clipboard,
    active_addr: crate::cell::CellAddr,
) {
    state.set_column_validator(crate::ColumnIndex::ZERO, |input| {
        if input.parse::<f64>().is_ok() || input.is_empty() {
            Ok(())
        } else {
            Err("Must be numeric".to_string())
        }
    });
    set_text(state, clip, INVALID_TEXT.to_string());
    commit(state, clip);
    assert!(state.edit.editing);
    assert_eq!(
        *state.grid.get(active_addr),
        crate::cell::CellValue::Number(INITIAL_VALUE)
    );
    cancel(state, clip);
    state.validators.clear();
}

fn reject_parse(
    state: &mut crate::render::SpreadsheetState,
    clip: &mut super::super::Clipboard,
    active_addr: crate::cell::CellAddr,
) {
    set_text(state, clip, INVALID_FORMULA.to_string());
    commit(state, clip);
    assert!(state.edit.editing);
    assert_eq!(
        *state.grid.get(active_addr),
        crate::cell::CellValue::Number(INITIAL_VALUE)
    );
    cancel(state, clip);
}

fn reject_cancel(
    state: &mut crate::render::SpreadsheetState,
    clip: &mut super::super::Clipboard,
    active_addr: crate::cell::CellAddr,
) {
    set_text(state, clip, SECOND_VALUE.to_string());
    cancel(state, clip);
    assert_eq!(
        *state.grid.get(active_addr),
        crate::cell::CellValue::Number(INITIAL_VALUE)
    );
}

fn set_target(
    state: &mut crate::render::SpreadsheetState,
    clip: &mut super::super::Clipboard,
    target: &str,
) {
    assert!(super::dispatch(
        state,
        super::super::Action::SetFormulaBarTarget(target.to_string()),
        clip,
    ));
}

fn set_text(
    state: &mut crate::render::SpreadsheetState,
    clip: &mut super::super::Clipboard,
    input: String,
) {
    assert!(super::dispatch(
        state,
        super::super::Action::SetFormulaBarText(input),
        clip,
    ));
}

fn commit(state: &mut crate::render::SpreadsheetState, clip: &mut super::super::Clipboard) {
    assert!(super::dispatch(
        state,
        super::super::Action::CommitEdit,
        clip
    ));
}

fn cancel(state: &mut crate::render::SpreadsheetState, clip: &mut super::super::Clipboard) {
    assert!(super::dispatch(
        state,
        super::super::Action::CancelEdit,
        clip
    ));
}

fn assert_dependent(state: &crate::render::SpreadsheetState, expected: f64) {
    assert_cached_value(
        state.grid.get(crate::cell::CellAddr::from_host(
            super::COL_C,
            super::ROW_ONE,
        )),
        crate::cell::CellValue::Number(expected),
    );
}

fn cell_value(state: &crate::render::SpreadsheetState, col: usize) -> crate::cell::CellValue {
    state
        .grid
        .get(crate::cell::CellAddr::from_host(col, super::ROW_ONE))
        .clone()
}

fn active_addr() -> crate::cell::CellAddr {
    crate::cell::CellAddr::from_host(super::COL_A, super::ROW_ONE)
}

fn assert_cached_value(value: &crate::cell::CellValue, expected: crate::cell::CellValue) {
    match value {
        crate::cell::CellValue::Formula { cached, .. } => assert_eq!(**cached, expected),
        other => panic!("Expected formula, got {other:?}"),
    }
}
