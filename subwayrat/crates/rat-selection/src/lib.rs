//! Finite cell-aware text selection and pure clipboard intents.
//!
//! Selection operates on immutable generation-bound snapshots. Display cells,
//! grapheme boundaries, UTF-8 boundaries, logical rows, and visual rows are
//! nominally distinct. Host effects and renderer lifecycle remain outside.

mod adapter;
mod clipboard;
mod coordinates;
mod selection;
mod snapshot;
mod token;

pub use adapter::{
    RatatuiSelectionMeasurement, SelectionAdapterError, SelectionMeasurementGeneration,
    ratatui_screen_to_snapshot_point,
};
pub use clipboard::{
    ClipboardDiagnostic, ClipboardOutcome, ClipboardOutcomeDisposition, ClipboardOutcomeMessage,
    ClipboardRequest, ClipboardRequestCause, ClipboardRequestError, ClipboardRequestId,
    ClipboardSnapshotGeneration, MAX_CLIPBOARD_REQUEST_BYTES, classify_clipboard_outcome,
};
pub use coordinates::{
    BoundaryAffinity, DisplayCellBoundary, GraphemeBoundary, LogicalRowIndex,
    SelectionSnapshotGeneration, SelectionSnapshotId, SnapshotCellPoint, SnapshotTextBoundary,
    Utf8Boundary, VisualRowIndex,
};
pub use selection::{
    CellClampPolicy, LinearSelection, MAX_SELECTION_EXTRACTION_BYTES, RectangularSelection,
    SelectionClass, SelectionError, SelectionExtraction, extract_linear, extract_rectangular,
    point_to_boundary,
};
pub use snapshot::{
    GraphemeSpan, MAX_SELECTION_GRAPHEME_BYTES, MAX_SELECTION_GRAPHEMES, MAX_SELECTION_ROW_CELLS,
    MAX_SELECTION_TEXT_BYTES, MAX_SELECTION_VISUAL_ROWS, RowBreak, SelectionPolicyId,
    SelectionTextSnapshot, SelectionVisualRow, SnapshotError, snapshot_from_plain_lines,
};
pub use token::{MAX_UNICODE_RUN_GRAPHEMES, RunSnapError, UnicodeRunPolicy, snap_unicode_run};

#[cfg(test)]
mod tests;
