use super::*;

const GRID_FIVE: usize = 5;
const COL_THREE: usize = 3;
const ROW_TWO: usize = 2;
const ROW_THREE: usize = 3;
const ROW_FOUR: usize = 4;
const CELL_WIDTH: u16 = 80;
const ROW_HEIGHT: u16 = 20;
const HEADER_WIDTH: u16 = 50;
const HEADER_HEIGHT: u16 = 30;

fn grid_hit_geometry() -> HitTestGeometry {
    HitTestGeometry {
        row_height_cells: ROW_HEIGHT,
        header_width_cells: HEADER_WIDTH,
        header_height_cells: HEADER_HEIGHT,
    }
}

fn point(coords: TestPoint) -> HitTestPoint {
    HitTestPoint {
        x_cells: coords.x_cells,
        y_cells: coords.y_cells,
    }
}

struct TestPoint {
    x_cells: u16,
    y_cells: u16,
}

#[test]
fn test_mouse_hit_test_headers() {
    let scroll = ScrollState::new();
    let col_widths = vec![CELL_WIDTH, CELL_WIDTH, CELL_WIDTH];

    assert_eq!(
        cell_at_pixel(
            point(TestPoint {
                x_cells: 10,
                y_cells: 50,
            }),
            &scroll,
            &col_widths,
            grid_hit_geometry()
        ),
        None
    );
    assert_eq!(
        cell_at_pixel(
            point(TestPoint {
                x_cells: 100,
                y_cells: 10,
            }),
            &scroll,
            &col_widths,
            grid_hit_geometry()
        ),
        None
    );
}

#[test]
fn test_mouse_hit_test_grid() {
    let scroll = ScrollState::new();
    let col_widths = vec![CELL_WIDTH, CELL_WIDTH, CELL_WIDTH];

    assert_eq!(
        cell_at_pixel(
            point(TestPoint {
                x_cells: 60,
                y_cells: 40,
            }),
            &scroll,
            &col_widths,
            grid_hit_geometry()
        ),
        Some(crate::cell::CellAddr::from_host(0, 0))
    );
    assert_eq!(
        cell_at_pixel(
            point(TestPoint {
                x_cells: 140,
                y_cells: 90,
            }),
            &scroll,
            &col_widths,
            grid_hit_geometry()
        ),
        Some(crate::cell::CellAddr::from_host(1, ROW_THREE))
    );
}

#[test]
fn hit_test_rejects_zero_row_height() {
    let scroll = ScrollState::new();
    let col_widths = vec![CELL_WIDTH];
    let geometry = HitTestGeometry {
        row_height_cells: 0,
        header_width_cells: HEADER_WIDTH,
        header_height_cells: HEADER_HEIGHT,
    };

    let result = cell_at_pixel(
        point(TestPoint {
            x_cells: 60,
            y_cells: 40,
        }),
        &scroll,
        &col_widths,
        geometry,
    );

    assert_eq!(result, None);
}

#[test]
fn test_move_end_all_with_content() {
    let mut cursor = CursorState::new();
    let mut grid = crate::cell::Grid::new(
        crate::ColumnCount::from_host(GRID_FIVE),
        crate::RowCount::from_host(GRID_FIVE),
    );
    grid.set(
        crate::cell::CellAddr::from_host(COL_THREE, ROW_TWO),
        crate::cell::CellValue::Number(42.0),
    );
    grid.set(
        crate::cell::CellAddr::from_host(1, ROW_FOUR),
        crate::cell::CellValue::Text("test".to_string()),
    );

    move_end_all(&mut cursor, &grid);

    assert_ne!(cursor.position, crate::cell::CellAddr::from_host(0, 0));
    assert_eq!(
        cursor.position,
        crate::cell::CellAddr::from_host(COL_THREE, ROW_FOUR)
    );
}

#[test]
fn test_move_end_all_empty_grid() {
    let mut cursor = CursorState::new();
    let grid = crate::cell::Grid::new(
        crate::ColumnCount::from_host(0),
        crate::RowCount::from_host(0),
    );

    move_end_all(&mut cursor, &grid);

    assert_eq!(cursor.position, crate::cell::CellAddr::from_host(0, 0));
}
