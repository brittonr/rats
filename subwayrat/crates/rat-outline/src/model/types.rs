use crate::index::{FoldState, HeadingLevel, OutlineLine};
use crate::parse::{HeadingParser, HeadingSyntax};

use super::index::{build_index, normalize_lines, validate_lines};
use super::messages::OutlineDiagnostic;

/// Maximum accepted line count.
pub const MAX_OUTLINE_LINES: usize = 100_000;
/// Maximum bytes in one accepted line.
pub const MAX_OUTLINE_LINE_BYTES: usize = 1_048_576;
/// Maximum accepted heading count.
pub const MAX_OUTLINE_HEADINGS: usize = 100_000;
/// Maximum accepted heading depth.
pub const MAX_HEADING_LEVEL: usize = 64;
/// Maximum accepted TODO keyword count.
pub const MAX_TODO_KEYWORDS: usize = 64;
/// Maximum bytes in one TODO keyword.
pub const MAX_TODO_KEYWORD_BYTES: usize = 64;
/// Maximum visible-row fact accepted from a renderer.
pub const MAX_VISIBLE_ROWS: usize = 1_000_000;

/// Revision of accepted content, parser, and built-in TODO policy facts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContentRevision(u64);

impl ContentRevision {
    /// Creates a revision from its backing value.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the backing value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    pub(super) fn next(self) -> Option<Self> {
        self.0.checked_add(1).map(Self)
    }
}

/// Stable identity assigned to one accepted heading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HeadingId(pub(super) u64);

impl HeadingId {
    /// Returns the backing value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Identity and revision of a caller-owned custom parser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParserIdentity {
    /// Caller-defined parser identity. Equal text in another identity domain
    /// does not imply authority or equivalence.
    pub key: String,
    /// Revision of the caller-owned parser behavior.
    pub revision: u64,
}

impl ParserIdentity {
    /// Creates parser identity facts.
    #[must_use]
    pub fn new(key: impl Into<String>, revision: u64) -> Self {
        Self {
            key: key.into(),
            revision,
        }
    }
}

/// Parser selection stored by value in the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParserStrategy {
    /// Built-in Org parser.
    Org,
    /// Built-in Markdown parser.
    Markdown,
    /// Caller-owned parser identified by supplied facts.
    Custom(ParserIdentity),
}

impl From<HeadingSyntax> for ParserStrategy {
    fn from(value: HeadingSyntax) -> Self {
        match value {
            HeadingSyntax::Org => Self::Org,
            HeadingSyntax::Markdown => Self::Markdown,
        }
    }
}

/// Scoped access to a custom parser. The model never stores this capability.
pub struct CustomParserCapability<'a> {
    /// Identity facts for the supplied parser.
    pub identity: &'a ParserIdentity,
    /// Borrowed caller-owned parser.
    pub parser: &'a dyn HeadingParser,
}

/// Accepted cursor position. Columns are UTF-8 byte offsets on character
/// boundaries.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CursorFacts {
    /// Zero-based document line.
    pub line: usize,
    /// Zero-based UTF-8 byte offset in the line.
    pub column: usize,
}

/// One accepted heading and its stable local identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadingFact {
    /// Stable identity within this model lifetime.
    pub id: HeadingId,
    /// Buffer line.
    pub line: OutlineLine,
    /// One-based heading depth.
    pub level: HeadingLevel,
    /// Current subtree visibility.
    pub fold: FoldState,
    /// Parsed TODO keyword.
    pub todo: Option<String>,
    /// Parsed priority.
    pub priority: Option<char>,
    /// Parsed tags.
    pub tags: Vec<String>,
    /// Parsed title.
    pub title: String,
}

/// Accepted local outline state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineModel {
    pub(super) revision: ContentRevision,
    pub(super) lines: Vec<String>,
    pub(super) cursor: CursorFacts,
    pub(super) headings: Vec<HeadingFact>,
    pub(super) todo_keywords: Vec<String>,
    pub(super) parser: ParserStrategy,
    pub(super) next_heading_id: u64,
}

impl OutlineModel {
    /// Creates an empty Org outline.
    #[must_use]
    pub fn empty() -> Self {
        Self::try_new(vec![String::new()], ParserStrategy::Org, None)
            .expect("the built-in parser accepts an empty bounded document")
    }

    /// Creates an accepted model and parses its index before returning.
    pub fn try_new(
        lines: Vec<String>,
        parser: ParserStrategy,
        custom: Option<CustomParserCapability<'_>>,
    ) -> Result<Self, OutlineDiagnostic> {
        validate_lines(&lines)?;
        let lines = normalize_lines(lines);
        let mut next_heading_id = 1;
        let todo_keywords = vec!["TODO".into(), "IN_PROGRESS".into(), "DONE".into()];
        let headings = build_index(
            &lines,
            &parser,
            custom,
            &todo_keywords,
            &[],
            &mut next_heading_id,
        )?;
        Ok(Self {
            revision: ContentRevision::default(),
            lines,
            cursor: CursorFacts::default(),
            headings,
            todo_keywords,
            parser,
            next_heading_id,
        })
    }

    /// Accepted content revision.
    #[must_use]
    pub const fn revision(&self) -> ContentRevision {
        self.revision
    }

    /// Accepted document lines.
    #[must_use]
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Accepted cursor facts.
    #[must_use]
    pub const fn cursor(&self) -> CursorFacts {
        self.cursor
    }

    /// Accepted heading index. It always matches [`Self::revision`].
    #[must_use]
    pub fn headings(&self) -> &[HeadingFact] {
        &self.headings
    }

    /// Accepted TODO cycle policy.
    #[must_use]
    pub fn todo_keywords(&self) -> &[String] {
        &self.todo_keywords
    }

    /// Accepted parser identity facts.
    #[must_use]
    pub const fn parser(&self) -> &ParserStrategy {
        &self.parser
    }
}

impl Default for OutlineModel {
    fn default() -> Self {
        Self::empty()
    }
}
