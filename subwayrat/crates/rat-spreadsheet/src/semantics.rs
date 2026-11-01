//! Renderer-neutral semantic projection for the spreadsheet grid.

use ratcore::focus::{
    SemanticGeneration, SemanticNode, SemanticNodeId, SemanticRole, SemanticSnapshot,
    SemanticState, SemanticSurface, SemanticSurfaceId,
};

use crate::cell::CellAddr;
use crate::render::SpreadsheetState;
use crate::{ColumnIndex, RowIndex};

/// Semantic surface identity for the spreadsheet grid.
pub const SPREADSHEET_GRID_SURFACE: &str = "spreadsheet.grid";
/// Root node identity for the spreadsheet grid.
pub const SPREADSHEET_GRID_ROOT: &str = "spreadsheet.grid.root";
/// Maximum cells projected into one snapshot.
pub const MAX_SEMANTIC_CELLS: usize = 256;

/// Projects the visible grid as `Grid` and `GridCell` semantic nodes.
///
/// The projection reads only accepted state: the cursor owns selection and the
/// caller supplies the viewport bounds. Cells outside the grid or beyond
/// [`MAX_SEMANTIC_CELLS`] are omitted. No clock, focus handle, or renderer
/// geometry enters the snapshot.
#[must_use]
pub fn project_spreadsheet_semantics(
    state: &SpreadsheetState,
    rows: usize,
    columns: usize,
) -> SemanticSnapshot {
    let grid_rows = state.grid.row_count().host();
    let grid_columns = state.grid.col_count().host();
    let visible_rows = rows.min(grid_rows);
    let visible_columns = columns.min(grid_columns);
    let mut nodes = Vec::with_capacity(
        visible_rows
            .saturating_mul(visible_columns)
            .min(MAX_SEMANTIC_CELLS)
            + 1,
    );
    nodes.push(SemanticNode::new(
        SPREADSHEET_GRID_ROOT,
        SPREADSHEET_GRID_SURFACE,
        SemanticRole::Grid,
        "Spreadsheet",
    ));
    let cursor = state.cursor.position;
    let total = visible_rows.saturating_mul(visible_columns);
    let mut order = 0_u64;
    'cells: for row in 0..visible_rows {
        for column in 0..visible_columns {
            if nodes.len() > MAX_SEMANTIC_CELLS {
                break 'cells;
            }
            let address = CellAddr::new(ColumnIndex::from_host(column), RowIndex::from_host(row));
            let value = state.grid.get(address);
            let label = value.to_string();
            let name = if label.is_empty() {
                address.to_string()
            } else {
                label
            };
            let is_selected = address == cursor;
            let mut node = SemanticNode::new(
                SemanticNodeId::new(format!("spreadsheet.cell.{}", address)),
                SPREADSHEET_GRID_SURFACE,
                SemanticRole::GridCell,
                name,
            )
            .child_of(SPREADSHEET_GRID_ROOT, order);
            node.state = SemanticState {
                selected: Some(is_selected),
                ..SemanticState::default()
            };
            node.description = Some(address.to_string());
            node.collection = Some(ratcore::focus::SemanticCollection {
                level: 1,
                position: u64::try_from(order).unwrap_or(u64::MAX).saturating_add(1),
                set_size: u64::try_from(total).unwrap_or(u64::MAX),
            });
            nodes.push(node);
            order = order.saturating_add(1);
        }
    }
    SemanticSnapshot::new(
        SemanticGeneration::new(1),
        vec![SemanticSurface::new(
            SemanticSurfaceId::new(SPREADSHEET_GRID_SURFACE),
            SemanticNodeId::new(SPREADSHEET_GRID_ROOT),
        )],
        nodes,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cell::CellValue;

    fn state() -> SpreadsheetState {
        let mut state = SpreadsheetState::from_zero_based_u64(3, 3).expect("grid");
        state.grid.set(
            CellAddr::new(ColumnIndex::from_host(1), RowIndex::from_host(0)),
            CellValue::Text("Beta".into()),
        );
        state
    }

    #[test]
    fn the_grid_projects_a_root_and_one_node_per_visible_cell() {
        let state = state();
        let snapshot = project_spreadsheet_semantics(&state, 2, 2);
        assert_eq!(snapshot.nodes.len(), 5);
        assert_eq!(snapshot.nodes[0].role, SemanticRole::Grid);
        assert_eq!(snapshot.nodes[0].name, "Spreadsheet");
        assert!(
            snapshot.nodes[1..]
                .iter()
                .all(|node| node.role == SemanticRole::GridCell)
        );
        assert_eq!(snapshot.nodes[2].name, "Beta");
        let selected = snapshot.nodes[1..]
            .iter()
            .filter(|node| node.state.selected == Some(true))
            .count();
        assert_eq!(selected, 1, "exactly the cursor cell is selected");
    }

    #[test]
    fn the_projection_is_bounded_and_validates_against_the_shared_schema() {
        let state = state();
        let snapshot = project_spreadsheet_semantics(&state, usize::MAX, usize::MAX);
        assert!(snapshot.nodes.len() <= MAX_SEMANTIC_CELLS + 1);
        let validation = ratcore::focus::validate_semantic_snapshot(&snapshot, None);
        assert!(
            validation.issues.is_empty(),
            "projection issues: {:?}",
            validation.issues
        );
    }

    #[test]
    fn an_empty_cell_uses_its_address_as_the_accessible_name() {
        let state = state();
        let snapshot = project_spreadsheet_semantics(&state, 1, 1);
        assert_eq!(snapshot.nodes[1].name, "A1");
    }
}
