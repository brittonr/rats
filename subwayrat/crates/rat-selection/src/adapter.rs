//! Named Ratatui geometry adapter for current snapshot cell points.

use ratatui::layout::Rect;

use crate::coordinates::{
    BoundaryAffinity, DisplayCellBoundary, SnapshotCellPoint, VisualRowIndex,
};
use crate::snapshot::SelectionTextSnapshot;

/// Generation of one accepted renderer measurement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SelectionMeasurementGeneration(u64);

impl SelectionMeasurementGeneration {
    /// Creates a renderer-owned measurement generation.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the plain generation value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Current supplied Ratatui viewport facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RatatuiSelectionMeasurement {
    /// Generation visible when geometry was measured.
    pub generation: SelectionMeasurementGeneration,
    /// Widget area including a one-cell border.
    pub area: Rect,
    /// First visible row in snapshot coordinates.
    pub scroll_visual_rows: u32,
}

/// Converts one current screen cell into a generation-bound snapshot point.
///
/// This adapter performs no segmentation, wrapping, extraction, or clipboard
/// authorization; those facts belong to the immutable snapshot and application.
pub fn ratatui_screen_to_snapshot_point(
    measurement: RatatuiSelectionMeasurement,
    current_measurement: SelectionMeasurementGeneration,
    snapshot: &SelectionTextSnapshot,
    screen_col: u16,
    screen_row: u16,
    affinity: BoundaryAffinity,
) -> Result<SnapshotCellPoint, SelectionAdapterError> {
    if measurement.generation != current_measurement {
        return Err(SelectionAdapterError::StaleMeasurement);
    }
    let inner_x = measurement
        .area
        .x
        .checked_add(1)
        .ok_or(SelectionAdapterError::ImpossibleGeometry)?;
    let inner_y = measurement
        .area
        .y
        .checked_add(1)
        .ok_or(SelectionAdapterError::ImpossibleGeometry)?;
    let inner_width = measurement.area.width.saturating_sub(2);
    let inner_height = measurement.area.height.saturating_sub(2);
    if inner_width == 0 || inner_height == 0 {
        return Err(SelectionAdapterError::ImpossibleGeometry);
    }
    let end_x = inner_x
        .checked_add(inner_width)
        .ok_or(SelectionAdapterError::ImpossibleGeometry)?;
    let end_y = inner_y
        .checked_add(inner_height)
        .ok_or(SelectionAdapterError::ImpossibleGeometry)?;
    if screen_col < inner_x || screen_col >= end_x || screen_row < inner_y || screen_row >= end_y {
        return Err(SelectionAdapterError::OutsideContent);
    }
    let visible_row = u32::from(screen_row - inner_y);
    let row = measurement
        .scroll_visual_rows
        .checked_add(visible_row)
        .ok_or(SelectionAdapterError::ImpossibleGeometry)?;
    let row_index = VisualRowIndex::new(row);
    let snapshot_row = snapshot
        .row(row_index)
        .ok_or(SelectionAdapterError::OutsideSnapshot)?;
    let cell = u32::from(screen_col - inner_x);
    if cell > snapshot_row.cell_width {
        return Err(SelectionAdapterError::OutsideSnapshot);
    }
    Ok(SnapshotCellPoint::new(
        snapshot.id(),
        snapshot.generation(),
        row_index,
        DisplayCellBoundary::new(cell),
        affinity,
    ))
}

/// Content-free adapter diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionAdapterError {
    /// Geometry belongs to another visible frame.
    StaleMeasurement,
    /// Border/extent arithmetic is empty or overflowing.
    ImpossibleGeometry,
    /// Physical cell lies on a border or outside the measured area.
    OutsideContent,
    /// Converted row/cell lies outside the immutable snapshot.
    OutsideSnapshot,
}
