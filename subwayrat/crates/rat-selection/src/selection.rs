//! Generation-bound linear/rectangular reducers and exact extraction.

use crate::coordinates::{
    BoundaryAffinity, DisplayCellBoundary, GraphemeBoundary, SelectionSnapshotGeneration,
    SelectionSnapshotId, SnapshotCellPoint, SnapshotTextBoundary, VisualRowIndex,
};
use crate::snapshot::{RowBreak, SelectionTextSnapshot};

/// Maximum bytes emitted by one exact extraction.
pub const MAX_SELECTION_EXTRACTION_BYTES: usize = 65_536;

/// Whether an out-of-row endpoint rejects or clamps to the nearest boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellClampPolicy {
    /// Reject coordinates outside accepted row geometry.
    Reject,
    /// Clamp only the display-cell coordinate to the row's accepted extent.
    Clamp,
}

/// Kind of selection represented by an extraction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionClass {
    /// Logical characterwise selection across visible rows.
    Linear,
    /// Display-cell rectangle across visible rows.
    Rectangular,
}

/// Current linear half-open selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinearSelection {
    /// Generation-bound anchor.
    pub anchor: SnapshotCellPoint,
    /// Generation-bound moving endpoint.
    pub head: SnapshotCellPoint,
    /// Whether a pointer drag is still active.
    pub active: bool,
}

impl LinearSelection {
    /// Starts a selection after validating the point against the current snapshot.
    pub fn start(
        snapshot: &SelectionTextSnapshot,
        point: SnapshotCellPoint,
        clamp: CellClampPolicy,
    ) -> Result<Self, SelectionError> {
        point_to_boundary(snapshot, point, clamp)?;
        Ok(Self {
            anchor: point,
            head: point,
            active: true,
        })
    }

    /// Applies a current endpoint atomically.
    pub fn update(
        &mut self,
        snapshot: &SelectionTextSnapshot,
        point: SnapshotCellPoint,
        clamp: CellClampPolicy,
    ) -> Result<(), SelectionError> {
        point_to_boundary(snapshot, self.anchor, clamp)?;
        point_to_boundary(snapshot, point, clamp)?;
        self.head = point;
        Ok(())
    }

    /// Finishes the drag without changing its range.
    pub fn finish(&mut self) {
        self.active = false;
    }

    /// Returns direction-independent ordered text boundaries.
    pub fn normalized(
        &self,
        snapshot: &SelectionTextSnapshot,
        clamp: CellClampPolicy,
    ) -> Result<(SnapshotTextBoundary, SnapshotTextBoundary), SelectionError> {
        let anchor = point_to_boundary(snapshot, self.anchor, clamp)?;
        let head = point_to_boundary(snapshot, self.head, clamp)?;
        Ok(if anchor <= head {
            (anchor, head)
        } else {
            (head, anchor)
        })
    }
}

/// Current rectangular half-open display-cell selection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RectangularSelection {
    /// Generation-bound rectangle anchor.
    pub anchor: SnapshotCellPoint,
    /// Generation-bound opposite corner.
    pub head: SnapshotCellPoint,
    /// Whether a pointer drag is still active.
    pub active: bool,
}

impl RectangularSelection {
    /// Starts a rectangular selection after validating the point.
    pub fn start(
        snapshot: &SelectionTextSnapshot,
        point: SnapshotCellPoint,
        clamp: CellClampPolicy,
    ) -> Result<Self, SelectionError> {
        point_to_boundary(snapshot, point, clamp)?;
        Ok(Self {
            anchor: point,
            head: point,
            active: true,
        })
    }

    /// Applies a current opposite corner atomically.
    pub fn update(
        &mut self,
        snapshot: &SelectionTextSnapshot,
        point: SnapshotCellPoint,
        clamp: CellClampPolicy,
    ) -> Result<(), SelectionError> {
        point_to_boundary(snapshot, self.anchor, clamp)?;
        point_to_boundary(snapshot, point, clamp)?;
        self.head = point;
        Ok(())
    }

    /// Finishes the drag.
    pub fn finish(&mut self) {
        self.active = false;
    }

    fn normalized_cells(
        &self,
        snapshot: &SelectionTextSnapshot,
        clamp: CellClampPolicy,
    ) -> Result<(u32, u32, u32, u32), SelectionError> {
        let anchor = normalized_point(snapshot, self.anchor, clamp)?;
        let head = normalized_point(snapshot, self.head, clamp)?;
        Ok((
            anchor.row.get().min(head.row.get()),
            anchor.row.get().max(head.row.get()),
            anchor.cell.get().min(head.cell.get()),
            anchor.cell.get().max(head.cell.get()),
        ))
    }
}

/// Exact bounded extraction with source identity and content digest.
#[derive(Clone, PartialEq, Eq)]
pub struct SelectionExtraction {
    text: String,
    /// Immutable source snapshot identity.
    pub snapshot_id: SelectionSnapshotId,
    /// Immutable source generation.
    pub generation: SelectionSnapshotGeneration,
    /// Selection class.
    pub class: SelectionClass,
    /// Number of emitted graphemes (newlines excluded).
    pub grapheme_count: usize,
    /// Number of logical output lines.
    pub line_count: usize,
    /// BLAKE3 digest of exact UTF-8 output.
    pub digest: String,
}

impl std::fmt::Debug for SelectionExtraction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SelectionExtraction")
            .field("snapshot_id", &self.snapshot_id)
            .field("generation", &self.generation)
            .field("class", &self.class)
            .field("bytes", &self.text.len())
            .field("grapheme_count", &self.grapheme_count)
            .field("line_count", &self.line_count)
            .field("digest", &self.digest)
            .finish()
    }
}

impl SelectionExtraction {
    /// Exact extracted UTF-8 text.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Exact UTF-8 byte count.
    #[must_use]
    pub fn byte_count(&self) -> usize {
        self.text.len()
    }

    /// Builds the existing bounded application-owned clipboard intent.
    pub fn clipboard_request(
        &self,
        id: crate::ClipboardRequestId,
        cause: crate::ClipboardRequestCause,
    ) -> Result<Option<crate::ClipboardRequest>, crate::ClipboardRequestError> {
        crate::ClipboardRequest::try_new(
            id,
            crate::ClipboardSnapshotGeneration(self.generation.get()),
            cause,
            self.text.clone(),
        )
    }
}

/// Extracts a normalized linear selection. Empty ranges return `None`.
pub fn extract_linear(
    snapshot: &SelectionTextSnapshot,
    selection: &LinearSelection,
    clamp: CellClampPolicy,
) -> Result<Option<SelectionExtraction>, SelectionError> {
    let (start, end) = selection.normalized(snapshot, clamp)?;
    if start == end {
        return Ok(None);
    }
    let start_row = usize::try_from(start.row.get()).map_err(|_| SelectionError::OutOfBounds)?;
    let end_row = usize::try_from(end.row.get()).map_err(|_| SelectionError::OutOfBounds)?;
    let mut text = String::new();
    let mut grapheme_count = 0_usize;
    let mut hard_breaks = 0_usize;
    for row_index in start_row..=end_row {
        let row = snapshot
            .rows()
            .get(row_index)
            .ok_or(SelectionError::OutOfBounds)?;
        let first = if row_index == start_row {
            usize::try_from(start.grapheme.get()).map_err(|_| SelectionError::OutOfBounds)?
        } else {
            0
        };
        let last = if row_index == end_row {
            usize::try_from(end.grapheme.get()).map_err(|_| SelectionError::OutOfBounds)?
        } else {
            row.graphemes.len()
        };
        if first > last || last > row.graphemes.len() {
            return Err(SelectionError::MalformedBoundary);
        }
        for span in &row.graphemes[first..last] {
            append_bounded(&mut text, span.text())?;
            grapheme_count = grapheme_count
                .checked_add(1)
                .ok_or(SelectionError::ExtractionCapacity)?;
        }
        if row_index < end_row && row.break_after == RowBreak::HardBreak {
            append_bounded(&mut text, "\n")?;
            hard_breaks = hard_breaks
                .checked_add(1)
                .ok_or(SelectionError::ExtractionCapacity)?;
        }
    }
    // Distinct boundaries can still select nothing (the end of a soft-wrapped
    // row and the start of the next are one text position).
    if text.is_empty() {
        return Ok(None);
    }
    Ok(Some(extraction(
        snapshot,
        SelectionClass::Linear,
        text,
        grapheme_count,
        hard_breaks.saturating_add(1),
    )))
}

/// Extracts whole graphemes fully contained in a display-cell rectangle.
///
/// Highlight expansion is intentionally not used to widen copied text.
pub fn extract_rectangular(
    snapshot: &SelectionTextSnapshot,
    selection: &RectangularSelection,
    clamp: CellClampPolicy,
) -> Result<Option<SelectionExtraction>, SelectionError> {
    let (top, bottom, left, right) = selection.normalized_cells(snapshot, clamp)?;
    if left == right {
        return Ok(None);
    }
    let mut text = String::new();
    let mut grapheme_count = 0_usize;
    let mut emitted_rows = 0_usize;
    for row_value in top..=bottom {
        if emitted_rows > 0 {
            append_bounded(&mut text, "\n")?;
        }
        let row = snapshot
            .row(VisualRowIndex::new(row_value))
            .ok_or(SelectionError::OutOfBounds)?;
        for span in &row.graphemes {
            if span.cell_start().get() >= left && span.cell_end().get() <= right {
                append_bounded(&mut text, span.text())?;
                grapheme_count = grapheme_count
                    .checked_add(1)
                    .ok_or(SelectionError::ExtractionCapacity)?;
            }
        }
        emitted_rows = emitted_rows
            .checked_add(1)
            .ok_or(SelectionError::ExtractionCapacity)?;
    }
    // Row separators alone are not selected text.
    if grapheme_count == 0 {
        return Ok(None);
    }
    Ok(Some(extraction(
        snapshot,
        SelectionClass::Rectangular,
        text,
        grapheme_count,
        emitted_rows,
    )))
}

/// Converts a current display-cell point to a grapheme boundary.
pub fn point_to_boundary(
    snapshot: &SelectionTextSnapshot,
    point: SnapshotCellPoint,
    clamp: CellClampPolicy,
) -> Result<SnapshotTextBoundary, SelectionError> {
    let point = normalized_point(snapshot, point, clamp)?;
    let row = snapshot.row(point.row).ok_or(SelectionError::OutOfBounds)?;
    let cell = point.cell.get();
    for (index, span) in row.graphemes.iter().enumerate() {
        if cell == span.cell_start().get() {
            return boundary(snapshot, point.row, index);
        }
        if cell < span.cell_end().get() {
            let boundary_index = match point.affinity {
                BoundaryAffinity::Before => index,
                BoundaryAffinity::After => index.saturating_add(1),
            };
            return boundary(snapshot, point.row, boundary_index);
        }
    }
    boundary(snapshot, point.row, row.graphemes.len())
}

fn normalized_point(
    snapshot: &SelectionTextSnapshot,
    mut point: SnapshotCellPoint,
    clamp: CellClampPolicy,
) -> Result<SnapshotCellPoint, SelectionError> {
    if point.snapshot_id != snapshot.id() || point.generation != snapshot.generation() {
        return Err(SelectionError::StaleSnapshot);
    }
    let row = snapshot.row(point.row).ok_or(SelectionError::OutOfBounds)?;
    if point.cell.get() > row.cell_width {
        match clamp {
            CellClampPolicy::Reject => return Err(SelectionError::OutOfBounds),
            CellClampPolicy::Clamp => {
                point.cell = DisplayCellBoundary::new(row.cell_width);
            }
        }
    }
    Ok(point)
}

fn boundary(
    snapshot: &SelectionTextSnapshot,
    row: VisualRowIndex,
    grapheme: usize,
) -> Result<SnapshotTextBoundary, SelectionError> {
    Ok(SnapshotTextBoundary {
        snapshot_id: snapshot.id(),
        generation: snapshot.generation(),
        row,
        grapheme: GraphemeBoundary::new(
            u32::try_from(grapheme).map_err(|_| SelectionError::OutOfBounds)?,
        ),
    })
}

fn append_bounded(target: &mut String, value: &str) -> Result<(), SelectionError> {
    let next = target
        .len()
        .checked_add(value.len())
        .ok_or(SelectionError::ExtractionCapacity)?;
    if next > MAX_SELECTION_EXTRACTION_BYTES {
        return Err(SelectionError::ExtractionCapacity);
    }
    target.push_str(value);
    Ok(())
}

fn extraction(
    snapshot: &SelectionTextSnapshot,
    class: SelectionClass,
    text: String,
    grapheme_count: usize,
    line_count: usize,
) -> SelectionExtraction {
    let digest = blake3::hash(text.as_bytes()).to_hex().to_string();
    SelectionExtraction {
        text,
        snapshot_id: snapshot.id(),
        generation: snapshot.generation(),
        class,
        grapheme_count,
        line_count,
        digest,
    }
}

/// Content-free selection transition/extraction diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionError {
    /// Identity or generation differs from the immutable source snapshot.
    StaleSnapshot,
    /// Row or cell lies outside accepted geometry.
    OutOfBounds,
    /// A grapheme boundary is inconsistent with its row.
    MalformedBoundary,
    /// Exact extraction would exceed its reviewed byte/work bound.
    ExtractionCapacity,
}
