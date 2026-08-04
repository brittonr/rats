//! Finite immutable grapheme/display-cell snapshots.

use unicode_segmentation::UnicodeSegmentation as _;

use crate::coordinates::{
    DisplayCellBoundary, GraphemeBoundary, LogicalRowIndex, SelectionSnapshotGeneration,
    SelectionSnapshotId, Utf8Boundary, VisualRowIndex,
};

/// Maximum visible rows in one snapshot.
pub const MAX_SELECTION_VISUAL_ROWS: usize = 4_096;
/// Maximum grapheme spans in one snapshot.
pub const MAX_SELECTION_GRAPHEMES: usize = 131_072;
/// Maximum source text bytes in one snapshot.
pub const MAX_SELECTION_TEXT_BYTES: usize = 1_048_576;
/// Maximum display cells in one visible row.
pub const MAX_SELECTION_ROW_CELLS: u32 = 16_384;
/// Maximum UTF-8 bytes in one grapheme.
pub const MAX_SELECTION_GRAPHEME_BYTES: usize = 1_024;

/// Identity of the segmentation and display-width behavior used by an adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionPolicyId(String);

impl SelectionPolicyId {
    /// Pinned plain-line policy used by the built-in Subwayrat adapter.
    pub const PLAIN_UNICODE_V1: &'static str =
        "unicode-segmentation-1.13.3+unicode-width-0.2.2+tabstop-4";

    /// Validates a finite nonempty policy identity.
    pub fn try_new(value: impl Into<String>) -> Result<Self, SnapshotError> {
        let value = value.into();
        if value.is_empty() || value.len() > 128 || value.chars().any(char::is_control) {
            return Err(SnapshotError::InvalidPolicy);
        }
        Ok(Self(value))
    }

    /// Returns the stable policy label.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Relationship between one visible row and its successor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowBreak {
    /// The next visible row continues the same logical source row.
    SoftWrap,
    /// The next visible row begins after a source newline.
    HardBreak,
    /// This is the final visible row.
    End,
}

/// One selectable grapheme and its exact logical/display spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphemeSpan {
    text: String,
    logical_grapheme: GraphemeBoundary,
    byte_start: Utf8Boundary,
    byte_end: Utf8Boundary,
    cell_start: DisplayCellBoundary,
    cell_end: DisplayCellBoundary,
}

impl GraphemeSpan {
    /// Creates an explicit renderer-supplied span; the snapshot validator checks it.
    #[must_use]
    pub fn new(
        text: impl Into<String>,
        logical_grapheme: GraphemeBoundary,
        byte_start: Utf8Boundary,
        byte_end: Utf8Boundary,
        cell_start: DisplayCellBoundary,
        cell_end: DisplayCellBoundary,
    ) -> Self {
        Self {
            text: text.into(),
            logical_grapheme,
            byte_start,
            byte_end,
            cell_start,
            cell_end,
        }
    }

    /// Grapheme text emitted exactly once by extraction.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Logical grapheme index within the source row.
    #[must_use]
    pub const fn logical_grapheme(&self) -> GraphemeBoundary {
        self.logical_grapheme
    }

    /// Validated UTF-8 start boundary within the logical source row.
    #[must_use]
    pub const fn byte_start(&self) -> Utf8Boundary {
        self.byte_start
    }

    /// Validated UTF-8 end boundary within the logical source row.
    #[must_use]
    pub const fn byte_end(&self) -> Utf8Boundary {
        self.byte_end
    }

    /// First display cell occupied by this grapheme.
    #[must_use]
    pub const fn cell_start(&self) -> DisplayCellBoundary {
        self.cell_start
    }

    /// Half-open display-cell end; a difference greater than one denotes a wide grapheme.
    #[must_use]
    pub const fn cell_end(&self) -> DisplayCellBoundary {
        self.cell_end
    }
}

/// One ordered renderer-visible row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionVisualRow {
    /// Strict visible-row index.
    pub visual_row: VisualRowIndex,
    /// Source logical-row index.
    pub logical_row: LogicalRowIndex,
    /// Ordered grapheme spans in this visible row.
    pub graphemes: Vec<GraphemeSpan>,
    /// Relationship to the next visible row.
    pub break_after: RowBreak,
    /// Accepted row width in display cells.
    pub cell_width: u32,
}

/// Finite immutable text/layout snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionTextSnapshot {
    id: SelectionSnapshotId,
    generation: SelectionSnapshotGeneration,
    policy: SelectionPolicyId,
    rows: Vec<SelectionVisualRow>,
    grapheme_count: usize,
    text_bytes: usize,
}

impl SelectionTextSnapshot {
    /// Validates explicit renderer-supplied rows atomically.
    pub fn try_from_visual_rows(
        id: SelectionSnapshotId,
        generation: SelectionSnapshotGeneration,
        policy: SelectionPolicyId,
        rows: Vec<SelectionVisualRow>,
    ) -> Result<Self, SnapshotError> {
        validate_rows(&rows)?;
        let grapheme_count = rows.iter().map(|row| row.graphemes.len()).sum::<usize>();
        let text_bytes = rows
            .iter()
            .flat_map(|row| &row.graphemes)
            .map(|span| span.text.len())
            .try_fold(0_usize, usize::checked_add)
            .ok_or(SnapshotError::CapacityExceeded)?;
        if grapheme_count > MAX_SELECTION_GRAPHEMES || text_bytes > MAX_SELECTION_TEXT_BYTES {
            return Err(SnapshotError::CapacityExceeded);
        }
        Ok(Self {
            id,
            generation,
            policy,
            rows,
            grapheme_count,
            text_bytes,
        })
    }

    /// Snapshot identity.
    #[must_use]
    pub const fn id(&self) -> SelectionSnapshotId {
        self.id
    }

    /// Snapshot generation.
    #[must_use]
    pub const fn generation(&self) -> SelectionSnapshotGeneration {
        self.generation
    }

    /// Segmentation/width policy identity.
    #[must_use]
    pub fn policy(&self) -> &SelectionPolicyId {
        &self.policy
    }

    /// Ordered visible rows.
    #[must_use]
    pub fn rows(&self) -> &[SelectionVisualRow] {
        &self.rows
    }

    /// Gets one visible row by nominal index.
    #[must_use]
    pub fn row(&self, index: VisualRowIndex) -> Option<&SelectionVisualRow> {
        self.rows.get(usize::try_from(index.get()).ok()?)
    }

    /// Aggregate grapheme count.
    #[must_use]
    pub const fn grapheme_count(&self) -> usize {
        self.grapheme_count
    }

    /// Aggregate source text byte count excluding hard-break separators.
    #[must_use]
    pub const fn text_bytes(&self) -> usize {
        self.text_bytes
    }
}

/// Builds a snapshot from logical plain-text lines and a supplied display width.
///
/// This compatibility adapter is deterministic but does not claim to reproduce
/// arbitrary renderer wrapping. Explicit renderer rows remain authoritative.
pub fn snapshot_from_plain_lines(
    id: SelectionSnapshotId,
    generation: SelectionSnapshotGeneration,
    lines: &[String],
    display_width: u32,
) -> Result<SelectionTextSnapshot, SnapshotError> {
    if lines.is_empty() {
        return Err(SnapshotError::EmptySnapshot);
    }
    if display_width == 0 || display_width > MAX_SELECTION_ROW_CELLS {
        return Err(SnapshotError::InvalidRowWidth);
    }
    let mut rows = Vec::new();
    let mut total_bytes = 0_usize;
    let mut total_graphemes = 0_usize;
    for (logical_index, line) in lines.iter().enumerate() {
        total_bytes = total_bytes
            .checked_add(line.len())
            .ok_or(SnapshotError::CapacityExceeded)?;
        if total_bytes > MAX_SELECTION_TEXT_BYTES {
            return Err(SnapshotError::CapacityExceeded);
        }
        let logical_row = LogicalRowIndex::new(
            u32::try_from(logical_index).map_err(|_| SnapshotError::CapacityExceeded)?,
        );
        let mut current = Vec::new();
        let mut current_cell = 0_u32;
        let mut logical_grapheme = 0_u32;
        for (byte_start, grapheme) in line.grapheme_indices(true) {
            if grapheme.len() > MAX_SELECTION_GRAPHEME_BYTES {
                return Err(SnapshotError::GraphemeTooLarge);
            }
            let width = grapheme_display_width(grapheme, current_cell)?;
            if width > display_width {
                return Err(SnapshotError::GraphemeWiderThanRow);
            }
            if !current.is_empty() && current_cell.saturating_add(width) > display_width {
                push_visual_row(
                    &mut rows,
                    logical_row,
                    current,
                    RowBreak::SoftWrap,
                    current_cell,
                )?;
                current = Vec::new();
                current_cell = 0;
            }
            let cell_end = current_cell
                .checked_add(width)
                .ok_or(SnapshotError::CapacityExceeded)?;
            let byte_end = byte_start
                .checked_add(grapheme.len())
                .ok_or(SnapshotError::CapacityExceeded)?;
            current.push(GraphemeSpan::new(
                grapheme,
                GraphemeBoundary::new(logical_grapheme),
                Utf8Boundary::new(
                    u32::try_from(byte_start).map_err(|_| SnapshotError::CapacityExceeded)?,
                ),
                Utf8Boundary::new(
                    u32::try_from(byte_end).map_err(|_| SnapshotError::CapacityExceeded)?,
                ),
                DisplayCellBoundary::new(current_cell),
                DisplayCellBoundary::new(cell_end),
            ));
            current_cell = cell_end;
            logical_grapheme = logical_grapheme
                .checked_add(1)
                .ok_or(SnapshotError::CapacityExceeded)?;
            total_graphemes = total_graphemes
                .checked_add(1)
                .ok_or(SnapshotError::CapacityExceeded)?;
            if total_graphemes > MAX_SELECTION_GRAPHEMES {
                return Err(SnapshotError::CapacityExceeded);
            }
        }
        let break_after = if logical_index + 1 == lines.len() {
            RowBreak::End
        } else {
            RowBreak::HardBreak
        };
        push_visual_row(&mut rows, logical_row, current, break_after, current_cell)?;
    }
    SelectionTextSnapshot::try_from_visual_rows(
        id,
        generation,
        SelectionPolicyId::try_new(SelectionPolicyId::PLAIN_UNICODE_V1)?,
        rows,
    )
}

fn grapheme_display_width(grapheme: &str, current_cell: u32) -> Result<u32, SnapshotError> {
    if grapheme == "\t" {
        return Ok(4 - (current_cell % 4));
    }
    let width = unicode_width::UnicodeWidthStr::width(grapheme);
    u32::try_from(width.max(1)).map_err(|_| SnapshotError::CapacityExceeded)
}

fn push_visual_row(
    rows: &mut Vec<SelectionVisualRow>,
    logical_row: LogicalRowIndex,
    graphemes: Vec<GraphemeSpan>,
    break_after: RowBreak,
    cell_width: u32,
) -> Result<(), SnapshotError> {
    if rows.len() >= MAX_SELECTION_VISUAL_ROWS {
        return Err(SnapshotError::CapacityExceeded);
    }
    rows.push(SelectionVisualRow {
        visual_row: VisualRowIndex::new(
            u32::try_from(rows.len()).map_err(|_| SnapshotError::CapacityExceeded)?,
        ),
        logical_row,
        graphemes,
        break_after,
        cell_width,
    });
    Ok(())
}

fn validate_rows(rows: &[SelectionVisualRow]) -> Result<(), SnapshotError> {
    if rows.is_empty() {
        return Err(SnapshotError::EmptySnapshot);
    }
    if rows.len() > MAX_SELECTION_VISUAL_ROWS {
        return Err(SnapshotError::CapacityExceeded);
    }
    for (index, row) in rows.iter().enumerate() {
        let expected = u32::try_from(index).map_err(|_| SnapshotError::CapacityExceeded)?;
        if row.visual_row.get() != expected
            || row.cell_width > MAX_SELECTION_ROW_CELLS
            || (row.cell_width == 0 && !row.graphemes.is_empty())
        {
            return Err(SnapshotError::MalformedRow);
        }
        let mut previous_cell = 0_u32;
        let mut previous_byte = None;
        let mut previous_grapheme = None;
        for span in &row.graphemes {
            if span.text.is_empty()
                || span.text.len() > MAX_SELECTION_GRAPHEME_BYTES
                || span.text.graphemes(true).count() != 1
                || span.cell_start.get() != previous_cell
                || span.cell_end.get() <= span.cell_start.get()
                || span.cell_end.get() > row.cell_width
                || span.byte_end.get() <= span.byte_start.get()
                || usize::try_from(span.byte_end.get() - span.byte_start.get()).ok()
                    != Some(span.text.len())
            {
                return Err(SnapshotError::MalformedSpan);
            }
            if let Some(byte) = previous_byte
                && span.byte_start.get() != byte
            {
                return Err(SnapshotError::MalformedSpan);
            }
            if let Some(grapheme) = previous_grapheme
                && span.logical_grapheme.get() != grapheme + 1
            {
                return Err(SnapshotError::MalformedSpan);
            }
            previous_cell = span.cell_end.get();
            previous_byte = Some(span.byte_end.get());
            previous_grapheme = Some(span.logical_grapheme.get());
        }
        if previous_cell != row.cell_width {
            return Err(SnapshotError::MalformedRow);
        }
        if index + 1 == rows.len() {
            if row.break_after != RowBreak::End {
                return Err(SnapshotError::MalformedBreak);
            }
        } else {
            let next = &rows[index + 1];
            match row.break_after {
                RowBreak::SoftWrap if next.logical_row == row.logical_row => {}
                RowBreak::HardBreak
                    if next.logical_row.get() == row.logical_row.get().saturating_add(1) => {}
                RowBreak::End | RowBreak::SoftWrap | RowBreak::HardBreak => {
                    return Err(SnapshotError::MalformedBreak);
                }
            }
        }
    }
    Ok(())
}

/// Content-free snapshot validation failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapshotError {
    /// No visible rows were supplied.
    EmptySnapshot,
    /// Row or aggregate bounds were exceeded.
    CapacityExceeded,
    /// Policy identity is blank, excessive, or control-bearing.
    InvalidPolicy,
    /// Supplied row width is zero or excessive.
    InvalidRowWidth,
    /// One grapheme exceeds the per-item byte limit.
    GraphemeTooLarge,
    /// One grapheme cannot fit in the supplied plain-line width.
    GraphemeWiderThanRow,
    /// Visible/logical row geometry is inconsistent.
    MalformedRow,
    /// Grapheme, UTF-8, or display-cell spans are inconsistent.
    MalformedSpan,
    /// Soft/hard/end metadata disagrees with row order.
    MalformedBreak,
}
