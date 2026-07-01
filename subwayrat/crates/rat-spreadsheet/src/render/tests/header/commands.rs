const TEST_GRID_COLS: u64 = 5;
const TEST_GRID_ROWS: u64 = 5;
const ACTIVE_COL_PUBLIC: u64 = 1;
const ACTIVE_ROW_PUBLIC: u64 = 1;
const OUT_OF_BOUNDS_COL_PUBLIC: u64 = 5;
const RESIZED_COLUMN_WIDTH: u16 = 12;
const TOO_NARROW_COLUMN_WIDTH: u16 = 1;

#[test]
fn emits_supported_intents() {
    let state = spreadsheet_state();
    let select = super::project_header_command(
        &state,
        super::HeaderCommandRequest::new(
            super::HeaderAffordanceKind::Column,
            ACTIVE_COL_PUBLIC,
            super::HeaderCommand::Select,
        ),
    );
    let column_width_projection = super::project_header_command(
        &state,
        super::HeaderCommandRequest::new(
            super::HeaderAffordanceKind::Column,
            ACTIVE_COL_PUBLIC,
            super::HeaderCommand::Resize {
                width_cells: RESIZED_COLUMN_WIDTH,
            },
        ),
    );
    let insert = super::project_header_command(
        &state,
        super::HeaderCommandRequest::new(
            super::HeaderAffordanceKind::Row,
            ACTIVE_ROW_PUBLIC,
            super::HeaderCommand::InsertBefore,
        ),
    );
    let unfreeze = super::project_header_command(
        &state,
        super::HeaderCommandRequest::new(
            super::HeaderAffordanceKind::Column,
            ACTIVE_COL_PUBLIC,
            super::HeaderCommand::Unfreeze,
        ),
    );

    assert_eq!(select.diagnostic, None);
    assert_eq!(column_width_projection.diagnostic, None);
    assert_eq!(insert.diagnostic, None);
    assert_eq!(unfreeze.diagnostic, None);
    assert_eq!(
        select.intent.map(|intent| intent.command),
        Some(super::HeaderCommand::Select)
    );
    assert_eq!(
        column_width_projection.intent.map(|intent| intent.command),
        Some(super::HeaderCommand::Resize {
            width_cells: RESIZED_COLUMN_WIDTH,
        })
    );
    assert_eq!(
        insert.intent.map(|intent| intent.command),
        Some(super::HeaderCommand::InsertBefore)
    );
    assert_eq!(
        unfreeze.intent.map(|intent| intent.command),
        Some(super::HeaderCommand::Unfreeze)
    );
}

#[test]
fn rejects_invalid_requests() {
    let state = spreadsheet_state();
    let out_of_bounds = super::project_header_command(
        &state,
        super::HeaderCommandRequest::new(
            super::HeaderAffordanceKind::Column,
            OUT_OF_BOUNDS_COL_PUBLIC,
            super::HeaderCommand::Select,
        ),
    );
    let too_narrow = super::project_header_command(
        &state,
        super::HeaderCommandRequest::new(
            super::HeaderAffordanceKind::Column,
            ACTIVE_COL_PUBLIC,
            super::HeaderCommand::Resize {
                width_cells: TOO_NARROW_COLUMN_WIDTH,
            },
        ),
    );
    let row_width_projection = super::project_header_command(
        &state,
        super::HeaderCommandRequest::new(
            super::HeaderAffordanceKind::Row,
            ACTIVE_ROW_PUBLIC,
            super::HeaderCommand::Resize {
                width_cells: RESIZED_COLUMN_WIDTH,
            },
        ),
    );
    let blocked_delete_projection = super::project_header_command(
        &state,
        super::HeaderCommandRequest::new(
            super::HeaderAffordanceKind::Column,
            ACTIVE_COL_PUBLIC,
            super::HeaderCommand::Delete,
        )
        .without_destructive_support(),
    );

    assert_eq!(out_of_bounds.intent, None);
    assert_eq!(too_narrow.intent, None);
    assert_eq!(row_width_projection.intent, None);
    assert_eq!(blocked_delete_projection.intent, None);
    assert_eq!(
        diagnostic_code(out_of_bounds),
        Some(super::DiagnosticCode::HeaderTargetOutOfBounds)
    );
    assert_eq!(
        diagnostic_code(too_narrow),
        Some(super::DiagnosticCode::HeaderResizeTooNarrow)
    );
    assert_eq!(
        diagnostic_code(row_width_projection),
        Some(super::DiagnosticCode::UnsupportedHeaderCommand)
    );
    assert_eq!(
        diagnostic_code(blocked_delete_projection),
        Some(super::DiagnosticCode::UnsupportedHeaderCommand)
    );
}

fn spreadsheet_state() -> super::model::SpreadsheetState {
    let state = super::model::SpreadsheetState::new(TEST_GRID_COLS, TEST_GRID_ROWS);
    debug_assert_eq!(state.grid.col_count(), usize_from_u64(TEST_GRID_COLS));
    debug_assert_eq!(state.grid.row_count(), usize_from_u64(TEST_GRID_ROWS));
    state
}

fn diagnostic_code(projection: super::HeaderCommandProjection) -> Option<super::DiagnosticCode> {
    projection.diagnostic.map(|diagnostic| diagnostic.code)
}

fn usize_from_u64(value: u64) -> usize {
    match usize::try_from(value) {
        Ok(converted) => converted,
        Err(_) => usize::MAX,
    }
}
