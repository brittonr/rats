#[test]
fn number_commit_updates_grid() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();

    super::dispatch(&mut state, super::super::Action::EnterEdit(None), &mut clip);
    assert!(state.edit.editing);
    super::type_text(&mut state, &mut clip, "42.5");
    super::dispatch(&mut state, super::super::Action::CommitEdit, &mut clip);

    assert!(!state.edit.editing);
    assert_eq!(
        *state.grid.get(crate::cell::CellAddr::from_host(
            super::COL_A,
            super::ROW_ONE
        )),
        crate::cell::CellValue::Number(42.5)
    );
}

#[test]
fn text_commit_updates_grid() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();

    super::dispatch(&mut state, super::super::Action::EnterEdit(None), &mut clip);
    super::type_text(&mut state, &mut clip, "hello");
    super::dispatch(&mut state, super::super::Action::CommitEdit, &mut clip);

    assert!(!state.edit.editing);
    assert_eq!(
        *state.grid.get(crate::cell::CellAddr::from_host(
            super::COL_A,
            super::ROW_ONE
        )),
        crate::cell::CellValue::Text("hello".to_string())
    );
}

#[test]
fn cancel_restores_previous_value() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();
    state.grid.set(
        crate::cell::CellAddr::from_host(super::COL_A, super::ROW_ONE),
        crate::cell::CellValue::Text("old".to_string()),
    );

    super::dispatch(&mut state, super::super::Action::EnterEdit(None), &mut clip);
    super::type_text(&mut state, &mut clip, "new");
    super::dispatch(&mut state, super::super::Action::CancelEdit, &mut clip);

    assert!(!state.edit.editing);
    assert_eq!(
        *state.grid.get(crate::cell::CellAddr::from_host(
            super::COL_A,
            super::ROW_ONE
        )),
        crate::cell::CellValue::Text("old".to_string())
    );
}

#[test]
fn undo_restores_single_previous_value() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();
    state.grid.set(
        crate::cell::CellAddr::from_host(super::COL_A, super::ROW_ONE),
        crate::cell::CellValue::Text("old".to_string()),
    );

    super::dispatch(
        &mut state,
        super::super::Action::EnterEdit(Some('n')),
        &mut clip,
    );
    super::type_text(&mut state, &mut clip, "ew");
    super::dispatch(&mut state, super::super::Action::CommitEdit, &mut clip);
    assert_eq!(
        *state.grid.get(crate::cell::CellAddr::from_host(
            super::COL_A,
            super::ROW_ONE
        )),
        crate::cell::CellValue::Text("new".to_string())
    );

    super::dispatch(&mut state, super::super::Action::Undo, &mut clip);
    assert_eq!(
        *state.grid.get(crate::cell::CellAddr::from_host(
            super::COL_A,
            super::ROW_ONE
        )),
        crate::cell::CellValue::Text("old".to_string())
    );
}

#[test]
fn typing_character_starts_fresh_buffer() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();

    super::dispatch(
        &mut state,
        super::super::Action::EnterEdit(Some('x')),
        &mut clip,
    );

    assert!(state.edit.editing);
    assert_eq!(state.edit.buffer, "x");
}

#[test]
fn validation_rejects_text_and_accepts_number() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();
    state.set_column_validator(crate::ColumnIndex::ZERO, |input| {
        if input.parse::<f64>().is_ok() || input.is_empty() {
            Ok(())
        } else {
            Err("Must be numeric".to_string())
        }
    });

    super::dispatch(&mut state, super::super::Action::EnterEdit(None), &mut clip);
    super::type_text(&mut state, &mut clip, "abc");
    super::dispatch(&mut state, super::super::Action::CommitEdit, &mut clip);
    assert!(state.edit.editing);

    super::dispatch(&mut state, super::super::Action::CancelEdit, &mut clip);
    super::dispatch(&mut state, super::super::Action::EnterEdit(None), &mut clip);
    super::type_text(&mut state, &mut clip, "42");
    super::dispatch(&mut state, super::super::Action::CommitEdit, &mut clip);

    assert!(!state.edit.editing);
    assert_eq!(
        *state.grid.get(crate::cell::CellAddr::from_host(
            super::COL_A,
            super::ROW_ONE
        )),
        crate::cell::CellValue::Number(42.0)
    );
}

#[test]
fn rejected_commit_keeps_the_cursor_on_tab_and_click() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();
    state.set_column_validator(crate::ColumnIndex::ZERO, |input| {
        if input.parse::<f64>().is_ok() || input.is_empty() {
            Ok(())
        } else {
            Err("Must be numeric".to_string())
        }
    });
    let first_cell = crate::cell::CellAddr::from_host(super::COL_A, super::ROW_ONE);
    super::dispatch(&mut state, super::super::Action::EnterEdit(None), &mut clip);
    super::type_text(&mut state, &mut clip, "abc");

    // The invalid commit reopens the edit, so the cursor must stay in the cell.
    assert!(!super::dispatch(
        &mut state,
        super::super::Action::Tab,
        &mut clip
    ));
    assert!(!super::dispatch(
        &mut state,
        super::super::Action::ClickCell(crate::cell::CellAddr::from_host(
            super::COL_C,
            super::ROW_THREE,
        )),
        &mut clip,
    ));

    assert!(state.edit.editing);
    assert_eq!(state.cursor.position, first_cell);
    assert_eq!(
        *state.grid.get(crate::cell::CellAddr::from_host(
            super::COL_B,
            super::ROW_ONE
        )),
        crate::cell::CellValue::Empty
    );
}
