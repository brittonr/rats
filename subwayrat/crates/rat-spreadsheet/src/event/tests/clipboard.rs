#[test]
fn single_cell_round_trip() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();
    state.grid.set(
        crate::cell::CellAddr {
            col: super::COL_A,
            row: super::ROW_ONE,
        },
        crate::cell::CellValue::Number(42.0),
    );

    super::dispatch(&mut state, super::super::Action::Copy, &mut clip);
    assert_eq!(clip.cells.len(), 1);

    state.cursor.position = crate::cell::CellAddr {
        col: super::COL_B,
        row: super::ROW_TWO,
    };
    super::dispatch(&mut state, super::super::Action::Paste, &mut clip);

    assert_eq!(
        *state.grid.get(crate::cell::CellAddr {
            col: super::COL_B,
            row: super::ROW_TWO,
        }),
        crate::cell::CellValue::Number(42.0)
    );
}

#[test]
fn selected_range_round_trip() {
    let mut state = super::new_state();
    let mut clip = super::new_clipboard();
    seed_source_cells(&mut state);
    state.cursor.position = crate::cell::CellAddr {
        col: super::COL_A,
        row: super::ROW_ONE,
    };
    state.cursor.anchor = Some(crate::cell::CellAddr {
        col: super::COL_B,
        row: super::ROW_TWO,
    });

    super::dispatch(&mut state, super::super::Action::Copy, &mut clip);
    assert_eq!(clip.cells.len(), 4);
    assert_eq!(clip.width, 2);
    assert_eq!(clip.height, 2);

    state.cursor.position = crate::cell::CellAddr {
        col: super::COL_C,
        row: super::ROW_THREE,
    };
    super::dispatch(&mut state, super::super::Action::Paste, &mut clip);

    assert_eq!(
        target_value(
            &state,
            TargetCell {
                col: super::COL_C,
                row: super::ROW_THREE
            }
        ),
        1.0
    );
    assert_eq!(
        target_value(
            &state,
            TargetCell {
                col: super::COL_D,
                row: super::ROW_THREE
            }
        ),
        2.0
    );
    assert_eq!(
        target_value(
            &state,
            TargetCell {
                col: super::COL_C,
                row: super::ROW_FOUR
            }
        ),
        3.0
    );
    assert_eq!(
        target_value(
            &state,
            TargetCell {
                col: super::COL_D,
                row: super::ROW_FOUR
            }
        ),
        4.0
    );
}

struct TargetCell {
    col: usize,
    row: usize,
}

fn seed_source_cells(state: &mut crate::render::SpreadsheetState) {
    let seeds = [
        (super::COL_A, super::ROW_ONE, 1.0),
        (super::COL_B, super::ROW_ONE, 2.0),
        (super::COL_A, super::ROW_TWO, 3.0),
        (super::COL_B, super::ROW_TWO, 4.0),
    ];
    for (col, row, value) in seeds {
        state.grid.set(
            crate::cell::CellAddr { col, row },
            crate::cell::CellValue::Number(value),
        );
    }
    assert_eq!(
        target_value(
            state,
            TargetCell {
                col: super::COL_A,
                row: super::ROW_ONE
            }
        ),
        1.0
    );
    assert_eq!(
        target_value(
            state,
            TargetCell {
                col: super::COL_B,
                row: super::ROW_TWO
            }
        ),
        4.0
    );
}

fn target_value(state: &crate::render::SpreadsheetState, cell: TargetCell) -> f64 {
    match state.grid.get(crate::cell::CellAddr {
        col: cell.col,
        row: cell.row,
    }) {
        crate::cell::CellValue::Number(value) => *value,
        other => panic!("Expected number, got {other:?}"),
    }
}
