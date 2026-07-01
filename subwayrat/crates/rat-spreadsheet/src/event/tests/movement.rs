#[test]
fn actions_move_cursor() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();

    super::dispatch(&mut state, super::super::Action::MoveRight, &mut clip);
    assert_eq!(
        state.cursor.position,
        crate::cell::CellAddr {
            col: super::COL_B,
            row: super::ROW_ONE,
        }
    );

    super::dispatch(&mut state, super::super::Action::MoveDown, &mut clip);
    assert_eq!(
        state.cursor.position,
        crate::cell::CellAddr {
            col: super::COL_B,
            row: super::ROW_TWO,
        }
    );

    super::dispatch(&mut state, super::super::Action::MoveLeft, &mut clip);
    assert_eq!(
        state.cursor.position,
        crate::cell::CellAddr {
            col: super::COL_A,
            row: super::ROW_TWO,
        }
    );

    super::dispatch(&mut state, super::super::Action::MoveUp, &mut clip);
    assert_eq!(
        state.cursor.position,
        crate::cell::CellAddr {
            col: super::COL_A,
            row: super::ROW_ONE,
        }
    );
}

#[test]
fn delete_content_clears_cell() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();
    state.grid.set(
        crate::cell::CellAddr {
            col: super::COL_A,
            row: super::ROW_ONE,
        },
        crate::cell::CellValue::Number(42.0),
    );

    super::dispatch(&mut state, super::super::Action::DeleteContent, &mut clip);

    assert!(state.last_undo.is_some());
    assert_eq!(
        *state.grid.get(crate::cell::CellAddr {
            col: super::COL_A,
            row: super::ROW_ONE,
        }),
        crate::cell::CellValue::Empty
    );
}
