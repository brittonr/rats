#[test]
fn commit_formula_caches_value() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();
    state.grid.set(
        crate::cell::CellAddr::from_host(super::COL_A, super::ROW_ONE),
        crate::cell::CellValue::Number(10.0),
    );

    super::dispatch(&mut state, super::super::Action::MoveRight, &mut clip);
    super::dispatch(&mut state, super::super::Action::EnterEdit(None), &mut clip);
    super::type_text(&mut state, &mut clip, "=A1+5");
    super::dispatch(&mut state, super::super::Action::CommitEdit, &mut clip);

    let value = state.grid.get(crate::cell::CellAddr::from_host(
        super::COL_B,
        super::ROW_ONE,
    ));
    assert!(matches!(value, crate::cell::CellValue::Formula { .. }));
    assert_eq!(state.grid.row_count().host(), super::GRID_ROWS_USIZE);
    assert_formula_cached(value, crate::cell::CellValue::Number(15.0));
}

#[test]
fn dependency_change_recalculates_formula() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();
    state.grid.set(
        crate::cell::CellAddr::from_host(super::COL_A, super::ROW_ONE),
        crate::cell::CellValue::Number(1.0),
    );

    state.cursor.position = crate::cell::CellAddr::from_host(super::COL_B, super::ROW_ONE);
    super::dispatch(&mut state, super::super::Action::EnterEdit(None), &mut clip);
    super::type_text(&mut state, &mut clip, "=A1+1");
    super::dispatch(&mut state, super::super::Action::CommitEdit, &mut clip);
    assert!(!state.edit.editing);
    assert_formula_cached(
        state.grid.get(crate::cell::CellAddr::from_host(
            super::COL_B,
            super::ROW_ONE,
        )),
        crate::cell::CellValue::Number(2.0),
    );

    state.cursor.position = crate::cell::CellAddr::from_host(super::COL_A, super::ROW_ONE);
    super::dispatch(&mut state, super::super::Action::EnterEdit(None), &mut clip);
    while !state.edit.buffer.is_empty() {
        super::dispatch(&mut state, super::super::Action::Backspace, &mut clip);
    }
    super::type_text(&mut state, &mut clip, "10");
    super::dispatch(&mut state, super::super::Action::CommitEdit, &mut clip);
    assert_eq!(
        *state.grid.get(crate::cell::CellAddr::from_host(
            super::COL_A,
            super::ROW_ONE
        )),
        crate::cell::CellValue::Number(10.0)
    );

    assert_formula_cached(
        state.grid.get(crate::cell::CellAddr::from_host(
            super::COL_B,
            super::ROW_ONE,
        )),
        crate::cell::CellValue::Number(11.0),
    );
}

#[test]
fn dependency_change_recalculates_chained_formulas_in_order() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();
    state.grid.set(
        crate::cell::CellAddr::from_host(super::COL_A, super::ROW_ONE),
        crate::cell::CellValue::Number(1.0),
    );

    // B1 = A1+1 and C1 = B1+1.
    for (column, formula) in [(super::COL_B, "=A1+1"), (super::COL_C, "=B1+1")] {
        state.cursor.position = crate::cell::CellAddr::from_host(column, super::ROW_ONE);
        super::dispatch(&mut state, super::super::Action::EnterEdit(None), &mut clip);
        super::type_text(&mut state, &mut clip, formula);
        super::dispatch(&mut state, super::super::Action::CommitEdit, &mut clip);
    }

    state.cursor.position = crate::cell::CellAddr::from_host(super::COL_A, super::ROW_ONE);
    super::dispatch(
        &mut state,
        super::super::Action::EnterEdit(Some('9')),
        &mut clip,
    );
    super::dispatch(&mut state, super::super::Action::CommitEdit, &mut clip);

    assert_formula_cached(
        state.grid.get(crate::cell::CellAddr::from_host(
            super::COL_C,
            super::ROW_ONE,
        )),
        crate::cell::CellValue::Number(11.0),
    );
}

fn assert_formula_cached(value: &crate::cell::CellValue, expected: crate::cell::CellValue) {
    match value {
        crate::cell::CellValue::Formula { cached, .. } => assert_eq!(**cached, expected),
        other => panic!("Expected formula, got {other:?}"),
    }
}
