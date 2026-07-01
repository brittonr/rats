//! Mouse hit-testing helpers for grid coordinates.

const FIRST_INDEX_STEP: usize = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HitTestPoint {
    pub x_cells: u16,
    pub y_cells: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HitTestGeometry {
    pub row_height_cells: u16,
    pub header_width_cells: u16,
    pub header_height_cells: u16,
}

pub fn cell_at_pixel(
    point: HitTestPoint,
    scroll: &super::ScrollState,
    col_widths: &[u16],
    geometry: HitTestGeometry,
) -> Option<crate::cell::CellAddr> {
    if is_header_or_invalid(point, geometry) {
        return None;
    }
    let grid_point = grid_point(point, geometry);
    let row = hit_row(
        scroll,
        RowScan {
            grid_y_cells: grid_point.y_cells,
            row_height_cells: geometry.row_height_cells,
        },
    )?;
    let col = hit_col(scroll, grid_point.x_cells, col_widths)?;
    Some(crate::cell::CellAddr { col, row })
}

fn is_header_or_invalid(point: HitTestPoint, geometry: HitTestGeometry) -> bool {
    geometry.row_height_cells == 0
        || point.x_cells < geometry.header_width_cells
        || point.y_cells < geometry.header_height_cells
}

fn grid_point(point: HitTestPoint, geometry: HitTestGeometry) -> HitTestPoint {
    HitTestPoint {
        x_cells: point.x_cells.saturating_sub(geometry.header_width_cells),
        y_cells: point.y_cells.saturating_sub(geometry.header_height_cells),
    }
}

fn hit_row(scroll: &super::ScrollState, row_scan: RowScan) -> Option<usize> {
    let row_delta = row_scan
        .grid_y_cells
        .checked_div(row_scan.row_height_cells)?;
    Some(usize_from_public_index(
        scroll.offset_row.saturating_add(u64::from(row_delta)),
    ))
}

fn hit_col(scroll: &super::ScrollState, grid_x_cells: u16, col_widths: &[u16]) -> Option<usize> {
    let mut consumed = u16::default();
    let mut col = usize_from_public_index(scroll.offset_col);

    while consumed < grid_x_cells {
        let width = col_widths.get(col).copied()?;
        if consumed.saturating_add(width) > grid_x_cells {
            break;
        }
        consumed = consumed.saturating_add(width);
        col = col.saturating_add(FIRST_INDEX_STEP);
    }

    Some(col)
}

struct RowScan {
    grid_y_cells: u16,
    row_height_cells: u16,
}

fn usize_from_public_index(value: u64) -> usize {
    let clamped = value.min(u64::from(u16::MAX));
    match u16::try_from(clamped) {
        Ok(converted) => usize::from(converted),
        Err(_) => usize::from(u16::MAX),
    }
}
