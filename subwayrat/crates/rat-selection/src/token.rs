//! Deterministic bounded Unicode run and compound-token snapping.

use crate::coordinates::{BoundaryAffinity, SnapshotCellPoint};
use crate::selection::{CellClampPolicy, LinearSelection, SelectionError};
use crate::snapshot::{GraphemeSpan, SelectionPolicyId, SelectionTextSnapshot};

/// Maximum graphemes inspected by one run-snap operation.
pub const MAX_UNICODE_RUN_GRAPHEMES: usize = 4_096;

/// Application-oriented compound token policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnicodeRunPolicy {
    /// Stable policy identity included in deterministic evidence.
    pub id: SelectionPolicyId,
    /// Join word runs through `_` and `-` when bounded by word graphemes.
    pub identifiers: bool,
    /// Join path/location runs through `/`, `\\`, `.`, `:`, `~`, and `@`.
    pub paths: bool,
    /// Join URI components through `:/?#[]@!$&'()*+;=%.-_~`.
    pub uris: bool,
    /// Maximum inspected/selected graphemes.
    pub max_graphemes: usize,
}

impl UnicodeRunPolicy {
    /// Default deterministic policy used by the selection package.
    pub fn standard() -> Result<Self, crate::SnapshotError> {
        Ok(Self {
            id: SelectionPolicyId::try_new("rats-unicode-run-v1")?,
            identifiers: true,
            paths: true,
            uris: true,
            max_graphemes: 1_024,
        })
    }

    fn validate(&self) -> Result<(), RunSnapError> {
        if self.max_graphemes == 0 || self.max_graphemes > MAX_UNICODE_RUN_GRAPHEMES {
            Err(RunSnapError::InvalidPolicy)
        } else {
            Ok(())
        }
    }
}

/// Snaps a current cell point to one deterministic grapheme run.
pub fn snap_unicode_run(
    snapshot: &SelectionTextSnapshot,
    point: SnapshotCellPoint,
    policy: &UnicodeRunPolicy,
) -> Result<LinearSelection, RunSnapError> {
    policy.validate()?;
    if point.snapshot_id != snapshot.id() || point.generation != snapshot.generation() {
        return Err(RunSnapError::Selection(SelectionError::StaleSnapshot));
    }
    let row = snapshot.row(point.row).ok_or(RunSnapError::NoGrapheme)?;
    if row.graphemes.len() > policy.max_graphemes {
        return Err(RunSnapError::WorkCapacity);
    }
    let clicked = row
        .graphemes
        .iter()
        .position(|span| {
            point.cell.get() >= span.cell_start().get() && point.cell.get() < span.cell_end().get()
        })
        .ok_or(RunSnapError::NoGrapheme)?;
    let class = classify(&row.graphemes[clicked]);
    let (mut start, mut end) = (clicked, clicked + 1);
    match class {
        RunClass::Whitespace | RunClass::Punctuation | RunClass::Other => {
            while start > 0 && classify(&row.graphemes[start - 1]) == class {
                start -= 1;
            }
            while end < row.graphemes.len() && classify(&row.graphemes[end]) == class {
                end += 1;
            }
        }
        RunClass::Word => {
            while start > 0 && joins_word(&row.graphemes, start - 1, policy) {
                start -= 1;
            }
            while end < row.graphemes.len() && joins_word(&row.graphemes, end, policy) {
                end += 1;
            }
            while start < end
                && classify(&row.graphemes[start]) != RunClass::Word
                && !(policy.paths && matches!(row.graphemes[start].text(), "/" | "\\" | "~" | "."))
            {
                start += 1;
            }
            while end > start && classify(&row.graphemes[end - 1]) != RunClass::Word {
                end -= 1;
            }
        }
    }
    if end.saturating_sub(start) > policy.max_graphemes || start == end {
        return Err(RunSnapError::WorkCapacity);
    }
    let anchor = SnapshotCellPoint::new(
        snapshot.id(),
        snapshot.generation(),
        point.row,
        row.graphemes[start].cell_start(),
        BoundaryAffinity::Before,
    );
    let head = SnapshotCellPoint::new(
        snapshot.id(),
        snapshot.generation(),
        point.row,
        row.graphemes[end - 1].cell_end(),
        BoundaryAffinity::After,
    );
    let mut selection = LinearSelection::start(snapshot, anchor, CellClampPolicy::Reject)?;
    selection.update(snapshot, head, CellClampPolicy::Reject)?;
    selection.finish();
    Ok(selection)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RunClass {
    Whitespace,
    Word,
    Punctuation,
    Other,
}

fn classify(span: &GraphemeSpan) -> RunClass {
    let mut chars = span.text().chars();
    let Some(first) = chars.next() else {
        return RunClass::Other;
    };
    if first.is_whitespace() {
        return RunClass::Whitespace;
    }
    if first.is_alphanumeric()
        || first == '_'
        || is_combining_mark(first)
        || chars.any(|character| character.is_alphanumeric() || is_combining_mark(character))
    {
        return RunClass::Word;
    }
    if first.is_ascii_punctuation() || !first.is_alphanumeric() && !first.is_control() {
        RunClass::Punctuation
    } else {
        RunClass::Other
    }
}

fn joins_word(spans: &[GraphemeSpan], index: usize, policy: &UnicodeRunPolicy) -> bool {
    if classify(&spans[index]) == RunClass::Word {
        return true;
    }
    let text = spans[index].text();
    let connector = (policy.identifiers && matches!(text, "_" | "-"))
        || (policy.paths && matches!(text, "/" | "\\" | "." | ":" | "~" | "@"))
        || (policy.uris
            && text.len() == 1
            && text
                .chars()
                .next()
                .is_some_and(|character| ":/?#[]@!$&'()*+;=%.-_~".contains(character)));
    if !connector {
        return false;
    }
    connector
}

// Public Unicode data is represented through a bounded set of Mark ranges
// sufficient for independently authored fixtures. Combining marks attached to
// a base are already one extended grapheme under unicode-segmentation.
fn is_combining_mark(character: char) -> bool {
    matches!(
        character as u32,
        0x0300..=0x036F
            | 0x1AB0..=0x1AFF
            | 0x1DC0..=0x1DFF
            | 0x20D0..=0x20FF
            | 0xFE20..=0xFE2F
    )
}

/// Content-free run snapping error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunSnapError {
    /// Compound policy is empty or excessive.
    InvalidPolicy,
    /// The selected row or token exceeds the work bound.
    WorkCapacity,
    /// The point does not intersect a selectable grapheme.
    NoGrapheme,
    /// Underlying generation/geometry validation failed.
    Selection(SelectionError),
}

impl From<SelectionError> for RunSnapError {
    fn from(value: SelectionError) -> Self {
        Self::Selection(value)
    }
}
