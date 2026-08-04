//! Heading index: parallel structure tracking heading positions and metadata.

use crate::parse::{HeadingParser, ParsedHeading};

/// Buffer line number (0-based).
///
/// A buffer line is a distinct role from a heading depth ([`HeadingLevel`]) or
/// a position in the heading vector ([`HeadingIndex`]).
///
/// Feeding a heading level where a buffer line is expected must not compile.
///
/// ```compile_fail
/// use rat_outline::{HeadingLevel, OutlineLine};
/// let level = HeadingLevel::new_unchecked(2);
/// let line: OutlineLine = level;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OutlineLine(usize);

impl OutlineLine {
    /// Creates a buffer line from a zero-based backing value.
    #[must_use]
    pub const fn from_zero_based(value: usize) -> Self {
        Self(value)
    }

    /// Returns the zero-based backing value for checked buffer indexing.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0
    }
}

/// Heading depth (1-based, nonzero).
///
/// A heading level is a distinct role from a buffer line ([`OutlineLine`]) or
/// a heading-vector position ([`HeadingIndex`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HeadingLevel(usize);

/// Error returned when a heading level below 1 is constructed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidHeadingLevel(usize);

impl HeadingLevel {
    /// Creates a heading level from a parsed marker count (always at least 1).
    #[must_use]
    pub(crate) fn from_parsed(value: usize) -> Self {
        Self(value.max(1))
    }

    /// Creates a heading level from a known-valid 1-based value.
    #[must_use]
    pub const fn new_unchecked(value: usize) -> Self {
        Self(value)
    }

    /// Returns the 1-based heading depth value.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0
    }
}

impl TryFrom<usize> for HeadingLevel {
    type Error = InvalidHeadingLevel;

    fn try_from(value: usize) -> Result<Self, Self::Error> {
        if value == 0 {
            Err(InvalidHeadingLevel(value))
        } else {
            Ok(Self(value))
        }
    }
}

/// Position of a heading within the heading vector (0-based).
///
/// A heading-vector position is a distinct role from a buffer line
/// ([`OutlineLine`]) or a heading depth ([`HeadingLevel`]).
///
/// Passing a heading level where a heading-vector position is required must
/// not compile.
///
/// ```compile_fail
/// use rat_outline::{HeadingIndex, HeadingLevel};
/// let level = HeadingLevel::new_unchecked(2);
/// let position: HeadingIndex = level;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HeadingIndex(usize);

impl HeadingIndex {
    /// Creates a heading-vector position from a zero-based backing value.
    #[must_use]
    pub const fn from_zero_based(value: usize) -> Self {
        Self(value)
    }

    /// Returns the zero-based backing value for checked heading-vector access.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0
    }
}

/// Visibility state for a heading's subtree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FoldState {
    /// Only the heading line is visible.
    Folded,
    /// Heading + direct child heading lines visible; bodies and grandchildren hidden.
    Children,
    /// Entire subtree visible.
    All,
}

impl FoldState {
    /// Advance to the next state in the cycle: Folded → Children → All → Folded.
    pub fn cycle(self) -> Self {
        match self {
            Self::Folded => Self::Children,
            Self::Children => Self::All,
            Self::All => Self::Folded,
        }
    }
}

/// Metadata for a single heading in the document.
#[derive(Debug, Clone)]
pub struct HeadingInfo {
    /// Line number in the buffer (0-indexed).
    pub line: OutlineLine,
    /// Heading level (1+).
    pub level: HeadingLevel,
    /// Current fold state.
    pub fold: FoldState,
    /// TODO keyword if present.
    pub todo: Option<String>,
    /// Priority cookie character.
    pub priority: Option<char>,
    /// Tags from trailing `:tag:` syntax.
    pub tags: Vec<String>,
    /// Title text (stripped of markers, TODO, priority, tags).
    pub title: String,
}

impl HeadingInfo {
    fn from_parsed(line: usize, parsed: ParsedHeading) -> Self {
        Self {
            line: OutlineLine::from_zero_based(line),
            level: HeadingLevel::from_parsed(parsed.level),
            fold: FoldState::All,
            todo: parsed.todo,
            priority: parsed.priority,
            tags: parsed.tags,
            title: parsed.title,
        }
    }
}

/// Scan buffer lines and produce a heading index.
///
/// Preserves fold state from `prev` for headings that still exist at the same
/// line with the same level.
pub fn build_heading_index(
    lines: &[String],
    parser: &dyn HeadingParser,
    prev: &[HeadingInfo],
) -> Vec<HeadingInfo> {
    let mut index = Vec::new();
    // Build a quick lookup: (line, level) → FoldState from the previous index
    // so that editing doesn't reset all folds.
    let prev_folds: std::collections::HashMap<(usize, usize), FoldState> = prev
        .iter()
        .map(|h| ((h.line.get(), h.level.get()), h.fold))
        .collect();

    for (line_num, line_text) in lines.iter().enumerate() {
        if let Some(parsed) = parser.parse_line(line_text) {
            let mut info = HeadingInfo::from_parsed(line_num, parsed);
            // Restore fold state if the heading is at the same position and level
            if let Some(&fold) = prev_folds.get(&(line_num, info.level.get())) {
                info.fold = fold;
            }
            index.push(info);
        }
    }
    index
}

/// Find the position in `headings` of the heading at or before `line`.
/// Returns `None` if `line` is before all headings.
pub fn heading_at_or_before(headings: &[HeadingInfo], line: OutlineLine) -> Option<HeadingIndex> {
    // Binary search for the last heading whose line <= `line`
    match headings.binary_search_by(|h| h.line.cmp(&line)) {
        Ok(i) => Some(HeadingIndex::from_zero_based(i)),
        Err(0) => None,
        Err(i) => Some(HeadingIndex::from_zero_based(i - 1)),
    }
}

/// Return the line range (start..end exclusive) of the subtree rooted at
/// heading index `idx`. The subtree extends until the next heading at the
/// same or higher level, or end of document.
pub fn subtree_range(
    headings: &[HeadingInfo],
    idx: HeadingIndex,
    total_lines: usize,
) -> std::ops::Range<OutlineLine> {
    let start = headings[idx.get()].line;
    let level = headings[idx.get()].level;
    let end = headings[idx.get() + 1..]
        .iter()
        .find(|h| h.level <= level)
        .map(|h| h.line)
        .unwrap_or(OutlineLine::from_zero_based(total_lines));
    start..end
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::OrgParser;

    fn lines(s: &str) -> Vec<String> {
        s.lines().map(|l| l.to_string()).collect()
    }

    #[test]
    fn build_index_basic() {
        let buf = lines("* Heading 1\nbody\n** Heading 2\nmore body");
        let idx = build_heading_index(&buf, &OrgParser, &[]);
        assert_eq!(idx.len(), 2);
        assert_eq!(idx[0].line.get(), 0);
        assert_eq!(idx[0].level.get(), 1);
        assert_eq!(idx[0].title, "Heading 1");
        assert_eq!(idx[1].line.get(), 2);
        assert_eq!(idx[1].level.get(), 2);
    }

    #[test]
    fn build_index_no_headings() {
        let buf = lines("just some text\nno headings here");
        let idx = build_heading_index(&buf, &OrgParser, &[]);
        assert!(idx.is_empty());
    }

    #[test]
    fn preserves_fold_state() {
        let buf = lines("* A\nbody\n** B\n");
        let prev = vec![HeadingInfo {
            line: OutlineLine::from_zero_based(0),
            level: HeadingLevel::new_unchecked(1),
            fold: FoldState::Folded,
            todo: None,
            priority: None,
            tags: vec![],
            title: "A".into(),
        }];
        let idx = build_heading_index(&buf, &OrgParser, &prev);
        assert_eq!(idx[0].fold, FoldState::Folded);
        // New heading gets default All
        assert_eq!(idx[1].fold, FoldState::All);
    }

    #[test]
    fn heading_at_or_before_finds_correct() {
        let buf = lines("* A\nbody\n** B\nbody2\n* C");
        let idx = build_heading_index(&buf, &OrgParser, &[]);
        // Line 0 -> heading 0
        assert_eq!(
            heading_at_or_before(&idx, OutlineLine::from_zero_based(0)),
            Some(HeadingIndex::from_zero_based(0))
        );
        // Line 1 (body) -> heading 0
        assert_eq!(
            heading_at_or_before(&idx, OutlineLine::from_zero_based(1)),
            Some(HeadingIndex::from_zero_based(0))
        );
        // Line 2 -> heading 1
        assert_eq!(
            heading_at_or_before(&idx, OutlineLine::from_zero_based(2)),
            Some(HeadingIndex::from_zero_based(1))
        );
        // Line 3 -> heading 1
        assert_eq!(
            heading_at_or_before(&idx, OutlineLine::from_zero_based(3)),
            Some(HeadingIndex::from_zero_based(1))
        );
        // Line 4 -> heading 2
        assert_eq!(
            heading_at_or_before(&idx, OutlineLine::from_zero_based(4)),
            Some(HeadingIndex::from_zero_based(2))
        );
    }

    #[test]
    fn subtree_range_basic() {
        let buf = lines("* A\nbody\n** B\nbody2\n* C\nbody3");
        let idx = build_heading_index(&buf, &OrgParser, &[]);
        // Subtree of heading 0 (A, level 1): lines 0..4 (before C at line 4)
        assert_eq!(
            subtree_range(&idx, HeadingIndex::from_zero_based(0), 6),
            OutlineLine::from_zero_based(0)..OutlineLine::from_zero_based(4)
        );
        // Subtree of heading 1 (B, level 2): lines 2..4
        assert_eq!(
            subtree_range(&idx, HeadingIndex::from_zero_based(1), 6),
            OutlineLine::from_zero_based(2)..OutlineLine::from_zero_based(4)
        );
        // Subtree of heading 2 (C, level 1): lines 4..6 (end of doc)
        assert_eq!(
            subtree_range(&idx, HeadingIndex::from_zero_based(2), 6),
            OutlineLine::from_zero_based(4)..OutlineLine::from_zero_based(6)
        );
    }

    #[test]
    fn heading_level_is_nonzero_and_one_based() {
        assert!(HeadingLevel::try_from(0).is_err());
        assert!(HeadingLevel::try_from(1).is_ok());
        assert_eq!(HeadingLevel::new_unchecked(3).get(), 3);
    }
}
