#[test]
fn commit_formula_caches_value() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();
    state.grid.set(
        crate::cell::CellAddr {
            col: super::COL_A,
            row: super::ROW_ONE,
        },
        crate::cell::CellValue::Number(10.0),
    );

    super::dispatch(&mut state, super::super::Action::MoveRight, &mut clip);
    super::dispatch(&mut state, super::super::Action::EnterEdit(None), &mut clip);
    super::type_text(&mut state, &mut clip, "=A1+5");
    super::dispatch(&mut state, super::super::Action::CommitEdit, &mut clip);

    let value = state.grid.get(crate::cell::CellAddr {
        col: super::COL_B,
        row: super::ROW_ONE,
    });
    assert!(matches!(value, crate::cell::CellValue::Formula { .. }));
    assert_eq!(state.grid.row_count(), super::GRID_ROWS_USIZE);
    assert_formula_cached(value, crate::cell::CellValue::Number(15.0));
}

#[test]
fn dependency_change_recalculates_formula() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();
    state.grid.set(
        crate::cell::CellAddr {
            col: super::COL_A,
            row: super::ROW_ONE,
        },
        crate::cell::CellValue::Number(1.0),
    );

    state.cursor.position = crate::cell::CellAddr {
        col: super::COL_B,
        row: super::ROW_ONE,
    };
    super::dispatch(&mut state, super::super::Action::EnterEdit(None), &mut clip);
    super::type_text(&mut state, &mut clip, "=A1+1");
    super::dispatch(&mut state, super::super::Action::CommitEdit, &mut clip);
    assert!(!state.edit.editing);
    assert_formula_cached(
        state.grid.get(crate::cell::CellAddr {
            col: super::COL_B,
            row: super::ROW_ONE,
        }),
        crate::cell::CellValue::Number(2.0),
    );

    state.cursor.position = crate::cell::CellAddr {
        col: super::COL_A,
        row: super::ROW_ONE,
    };
    super::dispatch(&mut state, super::super::Action::EnterEdit(None), &mut clip);
    while !state.edit.buffer.is_empty() {
        super::dispatch(&mut state, super::super::Action::Backspace, &mut clip);
    }
    super::type_text(&mut state, &mut clip, "10");
    super::dispatch(&mut state, super::super::Action::CommitEdit, &mut clip);
    assert_eq!(
        *state.grid.get(crate::cell::CellAddr {
            col: super::COL_A,
            row: super::ROW_ONE,
        }),
        crate::cell::CellValue::Number(10.0)
    );

    assert_formula_cached(
        state.grid.get(crate::cell::CellAddr {
            col: super::COL_B,
            row: super::ROW_ONE,
        }),
        crate::cell::CellValue::Number(11.0),
    );
}

fn assert_formula_cached(value: &crate::cell::CellValue, expected: crate::cell::CellValue) {
    match value {
        crate::cell::CellValue::Formula { cached, .. } => assert_eq!(**cached, expected),
        other => panic!("Expected formula, got {other:?}"),
    }
}
