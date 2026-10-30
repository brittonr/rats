//! Pure local outline interaction model.
//!
//! The model owns accepted document and interaction facts. It does not own a
//! renderer, terminal geometry, a parser callback, persistence, or application
//! authority. Built-in parsing is selected by value. A custom parser is a
//! scoped caller capability whose identity must match the stored parser facts.

use crate::index::{FoldState, HeadingLevel, OutlineLine};
use crate::parse::{
    HeadingParser, HeadingSyntax, MarkdownParser, OrgParser, ParsedHeading, parse_builtin_line,
};
use crate::todo::replace_todo_in_line;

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

    fn next(self) -> Option<Self> {
        self.0.checked_add(1).map(Self)
    }
}

/// Stable identity assigned to one accepted heading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HeadingId(u64);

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
    revision: ContentRevision,
    lines: Vec<String>,
    cursor: CursorFacts,
    headings: Vec<HeadingFact>,
    todo_keywords: Vec<String>,
    parser: ParserStrategy,
    next_heading_id: u64,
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

/// Pure text edit request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextEdit {
    /// Insert one character at the cursor. A newline splits the line.
    Insert(char),
    /// Delete the previous character or join with the previous line.
    DeleteBackward,
    /// Delete the next character or join with the next line.
    DeleteForward,
    /// Delete the preceding whitespace or word.
    DeleteWordBackward,
}

/// Logical cursor movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorMove {
    /// Previous character, crossing a line boundary when needed.
    Left,
    /// Next character, crossing a line boundary when needed.
    Right,
    /// Previous line.
    Up,
    /// Next line.
    Down,
    /// Start of line.
    Home,
    /// End of line.
    End,
    /// Explicit bounded cursor target.
    To(CursorFacts),
}

/// Logical renderer facts supplied to projection.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ViewportFacts {
    /// Number of rows available for document lines.
    pub visible_rows: usize,
    /// Renderer-owned prior scroll request.
    pub requested_scroll: usize,
}

/// Typed messages accepted by [`update`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutlineMessage {
    /// Apply a text edit against an expected content revision.
    Edit {
        /// Revision observed by the caller.
        expected_revision: ContentRevision,
        /// Requested edit.
        edit: TextEdit,
    },
    /// Replace all content atomically.
    ReplaceContent {
        /// Revision observed by the caller.
        expected_revision: ContentRevision,
        /// Candidate lines.
        lines: Vec<String>,
    },
    /// Move the cursor without changing content revision.
    MoveCursor(CursorMove),
    /// Cycle the current heading visibility.
    CycleVisibility,
    /// Fold every heading.
    FoldAll,
    /// Unfold every heading.
    UnfoldAll,
    /// Cycle the current heading TODO keyword.
    CycleTodo {
        /// Revision observed by the caller.
        expected_revision: ContentRevision,
    },
    /// Promote the current heading and subtree.
    Promote {
        /// Revision observed by the caller.
        expected_revision: ContentRevision,
    },
    /// Demote the current heading and subtree.
    Demote {
        /// Revision observed by the caller.
        expected_revision: ContentRevision,
    },
    /// Move the current subtree above its previous sibling.
    MoveSubtreeUp {
        /// Revision observed by the caller.
        expected_revision: ContentRevision,
    },
    /// Move the current subtree below its next sibling.
    MoveSubtreeDown {
        /// Revision observed by the caller.
        expected_revision: ContentRevision,
    },
    /// Insert a heading after the current line.
    InsertHeading {
        /// Revision observed by the caller.
        expected_revision: ContentRevision,
        /// If true, use one level below the current heading.
        as_child: bool,
    },
    /// Replace parser facts and rebuild the index atomically.
    SetParser {
        /// Revision observed by the caller.
        expected_revision: ContentRevision,
        /// Candidate parser strategy.
        parser: ParserStrategy,
    },
    /// Replace the bounded TODO cycle policy; built-in parsers reindex and
    /// advance the accepted revision.
    SetTodoKeywords(Vec<String>),
    /// Validate logical viewport facts. The renderer still owns them.
    ViewportChanged(ViewportFacts),
    /// Ask the application to save the current accepted revision.
    RequestSave,
    /// Cancel the current interaction. This model has no hidden draft.
    Cancel,
}

/// Transition classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionDisposition {
    /// A new accepted model or caller intent was produced.
    Accepted,
    /// The request was valid but did not change accepted state.
    Ignored,
    /// The request was invalid and the complete previous model was preserved.
    Rejected,
}

/// Deterministic model diagnostics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutlineDiagnostic {
    /// The caller used an old content revision.
    StaleRevision {
        /// Revision supplied by the caller.
        expected: ContentRevision,
        /// Current accepted revision.
        actual: ContentRevision,
    },
    /// The content revision cannot advance.
    RevisionOverflow,
    /// A document bound was exceeded.
    ContentLimitExceeded,
    /// A cursor target was not a UTF-8 boundary or was out of range.
    InvalidCursor,
    /// The current line has no heading context.
    NoCurrentHeading,
    /// The structural request is not valid at the current heading.
    InvalidStructure,
    /// The TODO policy is invalid or exceeds bounds.
    InvalidTodoPolicy,
    /// A custom parser capability is absent or has different identity facts.
    CustomParserUnavailable,
    /// Parser output is malformed or exceeds bounds.
    MalformedParserOutput,
    /// Logical viewport facts exceed bounds.
    InvalidViewport,
}

/// Logical invalidation categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutlineInvalidation {
    /// Document text changed.
    Content,
    /// Heading facts changed.
    Index,
    /// Cursor facts changed.
    Cursor,
    /// Visible-line projection changed.
    Projection,
    /// Renderer facts should be recomputed.
    Renderer,
}

/// Application-owned intent. The receiver must attach current document
/// identity, revision, capability, and authorization before any effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OutlineIntent {
    /// Request persistence of accepted content facts.
    SaveRequested {
        /// Accepted local revision.
        revision: ContentRevision,
        /// Content snapshot. It is not an external document identity.
        lines: Vec<String>,
    },
}

/// Result of one pure update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineTransition {
    /// Complete accepted model after the request.
    pub model: OutlineModel,
    /// Transition classification.
    pub disposition: TransitionDisposition,
    /// Deterministic diagnostics.
    pub diagnostics: Vec<OutlineDiagnostic>,
    /// Logical invalidation facts.
    pub invalidation: Vec<OutlineInvalidation>,
    /// Caller-owned application intents.
    pub intents: Vec<OutlineIntent>,
}

impl OutlineTransition {
    fn accepted(model: OutlineModel, invalidation: Vec<OutlineInvalidation>) -> Self {
        Self {
            model,
            disposition: TransitionDisposition::Accepted,
            diagnostics: Vec::new(),
            invalidation,
            intents: Vec::new(),
        }
    }

    fn ignored(model: &OutlineModel, diagnostic: Option<OutlineDiagnostic>) -> Self {
        Self {
            model: model.clone(),
            disposition: TransitionDisposition::Ignored,
            diagnostics: diagnostic.into_iter().collect(),
            invalidation: Vec::new(),
            intents: Vec::new(),
        }
    }

    fn rejected(model: &OutlineModel, diagnostic: OutlineDiagnostic) -> Self {
        Self {
            model: model.clone(),
            disposition: TransitionDisposition::Rejected,
            diagnostics: vec![diagnostic],
            invalidation: Vec::new(),
            intents: Vec::new(),
        }
    }
}

/// Applies one typed message without renderer or application effects.
#[must_use]
pub fn update(
    model: &OutlineModel,
    message: OutlineMessage,
    custom: Option<CustomParserCapability<'_>>,
) -> OutlineTransition {
    match message {
        OutlineMessage::Edit {
            expected_revision,
            edit,
        } => update_content(model, expected_revision, custom, move |candidate| {
            apply_text_edit(candidate, edit)
        }),
        OutlineMessage::ReplaceContent {
            expected_revision,
            lines,
        } => update_content(model, expected_revision, custom, move |candidate| {
            validate_lines(&lines)?;
            candidate.lines = normalize_lines(lines);
            candidate.cursor = clamp_cursor(candidate.cursor, &candidate.lines);
            Ok(true)
        }),
        OutlineMessage::MoveCursor(movement) => move_cursor(model, movement),
        OutlineMessage::CycleVisibility => change_current_fold(model, |fold| fold.cycle()),
        OutlineMessage::FoldAll => set_all_folds(model, FoldState::Folded),
        OutlineMessage::UnfoldAll => set_all_folds(model, FoldState::All),
        OutlineMessage::CycleTodo { expected_revision } => {
            update_content(model, expected_revision, custom, cycle_current_todo)
        }
        OutlineMessage::Promote { expected_revision } => {
            update_content(model, expected_revision, custom, |candidate| {
                adjust_current_subtree(candidate, -1)
            })
        }
        OutlineMessage::Demote { expected_revision } => {
            update_content(model, expected_revision, custom, |candidate| {
                adjust_current_subtree(candidate, 1)
            })
        }
        OutlineMessage::MoveSubtreeUp { expected_revision } => {
            update_content(model, expected_revision, custom, |candidate| {
                move_current_subtree(candidate, false)
            })
        }
        OutlineMessage::MoveSubtreeDown { expected_revision } => {
            update_content(model, expected_revision, custom, |candidate| {
                move_current_subtree(candidate, true)
            })
        }
        OutlineMessage::InsertHeading {
            expected_revision,
            as_child,
        } => update_content(model, expected_revision, custom, |candidate| {
            insert_heading(candidate, as_child)
        }),
        OutlineMessage::SetParser {
            expected_revision,
            parser,
        } => {
            if let Err(diagnostic) = check_revision(model, expected_revision) {
                return OutlineTransition::rejected(model, diagnostic);
            }
            if parser == model.parser {
                return OutlineTransition::ignored(model, None);
            }
            let mut candidate = model.clone();
            candidate.parser = parser;
            finish_content_update(model, candidate, custom)
        }
        OutlineMessage::SetTodoKeywords(keywords) => {
            if !valid_todo_keywords(&keywords) {
                return OutlineTransition::rejected(model, OutlineDiagnostic::InvalidTodoPolicy);
            }
            if keywords == model.todo_keywords {
                return OutlineTransition::ignored(model, None);
            }
            let mut candidate = model.clone();
            candidate.todo_keywords = keywords;
            if matches!(model.parser, ParserStrategy::Custom(_)) {
                OutlineTransition::accepted(candidate, vec![OutlineInvalidation::Projection])
            } else {
                finish_content_update(model, candidate, None)
            }
        }
        OutlineMessage::ViewportChanged(viewport) => {
            if viewport.visible_rows > MAX_VISIBLE_ROWS {
                OutlineTransition::rejected(model, OutlineDiagnostic::InvalidViewport)
            } else {
                OutlineTransition::accepted(model.clone(), vec![OutlineInvalidation::Renderer])
            }
        }
        OutlineMessage::RequestSave => OutlineTransition {
            model: model.clone(),
            disposition: TransitionDisposition::Accepted,
            diagnostics: Vec::new(),
            invalidation: Vec::new(),
            intents: vec![OutlineIntent::SaveRequested {
                revision: model.revision,
                lines: model.lines.clone(),
            }],
        },
        OutlineMessage::Cancel => OutlineTransition::ignored(model, None),
    }
}

fn update_content<F>(
    model: &OutlineModel,
    expected_revision: ContentRevision,
    custom: Option<CustomParserCapability<'_>>,
    operation: F,
) -> OutlineTransition
where
    F: FnOnce(&mut OutlineModel) -> Result<bool, OutlineDiagnostic>,
{
    if let Err(diagnostic) = check_revision(model, expected_revision) {
        return OutlineTransition::rejected(model, diagnostic);
    }
    let mut candidate = model.clone();
    match operation(&mut candidate) {
        Ok(false) => OutlineTransition::ignored(model, None),
        Ok(true) => finish_content_update(model, candidate, custom),
        Err(diagnostic) => OutlineTransition::rejected(model, diagnostic),
    }
}

fn finish_content_update(
    previous: &OutlineModel,
    mut candidate: OutlineModel,
    custom: Option<CustomParserCapability<'_>>,
) -> OutlineTransition {
    if let Err(diagnostic) = validate_lines(&candidate.lines) {
        return OutlineTransition::rejected(previous, diagnostic);
    }
    let Some(next_revision) = previous.revision.next() else {
        return OutlineTransition::rejected(previous, OutlineDiagnostic::RevisionOverflow);
    };
    let headings = match build_index(
        &candidate.lines,
        &candidate.parser,
        custom,
        &candidate.todo_keywords,
        &previous.headings,
        &mut candidate.next_heading_id,
    ) {
        Ok(headings) => headings,
        Err(diagnostic) => return OutlineTransition::rejected(previous, diagnostic),
    };
    candidate.revision = next_revision;
    candidate.headings = headings;
    candidate.cursor = clamp_cursor(candidate.cursor, &candidate.lines);
    OutlineTransition::accepted(
        candidate,
        vec![
            OutlineInvalidation::Content,
            OutlineInvalidation::Index,
            OutlineInvalidation::Cursor,
            OutlineInvalidation::Projection,
        ],
    )
}

fn check_revision(
    model: &OutlineModel,
    expected: ContentRevision,
) -> Result<(), OutlineDiagnostic> {
    if expected == model.revision {
        Ok(())
    } else {
        Err(OutlineDiagnostic::StaleRevision {
            expected,
            actual: model.revision,
        })
    }
}

fn validate_lines(lines: &[String]) -> Result<(), OutlineDiagnostic> {
    if lines.len() > MAX_OUTLINE_LINES
        || lines.iter().any(|line| {
            line.len() > MAX_OUTLINE_LINE_BYTES || line.contains('\n') || line.contains('\r')
        })
    {
        Err(OutlineDiagnostic::ContentLimitExceeded)
    } else {
        Ok(())
    }
}

fn normalize_lines(mut lines: Vec<String>) -> Vec<String> {
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn valid_todo_keywords(keywords: &[String]) -> bool {
    keywords.len() <= MAX_TODO_KEYWORDS
        && keywords.iter().all(|keyword| {
            !keyword.is_empty()
                && keyword.len() <= MAX_TODO_KEYWORD_BYTES
                && !keyword.chars().any(char::is_whitespace)
        })
}

fn parser_for<'a>(
    strategy: &ParserStrategy,
    custom: Option<&'a CustomParserCapability<'a>>,
) -> Result<&'a dyn HeadingParser, OutlineDiagnostic> {
    static ORG: OrgParser = OrgParser;
    static MARKDOWN: MarkdownParser = MarkdownParser;
    match strategy {
        ParserStrategy::Org => Ok(&ORG),
        ParserStrategy::Markdown => Ok(&MARKDOWN),
        ParserStrategy::Custom(identity) => custom
            .filter(|capability| capability.identity == identity)
            .map(|capability| capability.parser)
            .ok_or(OutlineDiagnostic::CustomParserUnavailable),
    }
}

fn build_index(
    lines: &[String],
    strategy: &ParserStrategy,
    custom: Option<CustomParserCapability<'_>>,
    todo_keywords: &[String],
    previous: &[HeadingFact],
    next_heading_id: &mut u64,
) -> Result<Vec<HeadingFact>, OutlineDiagnostic> {
    let parser = parser_for(strategy, custom.as_ref())?;
    let mut parsed = Vec::new();
    for (line_number, line) in lines.iter().enumerate() {
        let heading = match strategy {
            ParserStrategy::Org => parse_builtin_line(HeadingSyntax::Org, line, todo_keywords),
            ParserStrategy::Markdown => {
                parse_builtin_line(HeadingSyntax::Markdown, line, todo_keywords)
            }
            ParserStrategy::Custom(_) => parser.parse_line(line),
        };
        if let Some(heading) = heading {
            if heading.level == 0 || heading.level > MAX_HEADING_LEVEL {
                return Err(OutlineDiagnostic::MalformedParserOutput);
            }
            if parsed.len() == MAX_OUTLINE_HEADINGS {
                return Err(OutlineDiagnostic::MalformedParserOutput);
            }
            parsed.push((line_number, heading));
        }
    }

    let mut used = vec![false; previous.len()];
    let mut result = Vec::with_capacity(parsed.len());
    for (line_number, heading) in parsed {
        let matching = previous
            .iter()
            .enumerate()
            .position(|(index, old)| {
                !used[index]
                    && old.level.get() == heading.level
                    && old.title == heading.title
                    && old.todo == heading.todo
                    && old.priority == heading.priority
                    && old.tags == heading.tags
            })
            .or_else(|| {
                previous.iter().enumerate().position(|(index, old)| {
                    !used[index]
                        && old.line.get() == line_number
                        && old.level.get() == heading.level
                })
            });
        let (id, fold) = if let Some(index) = matching {
            used[index] = true;
            (previous[index].id, previous[index].fold)
        } else {
            let id = HeadingId(*next_heading_id);
            *next_heading_id = next_heading_id
                .checked_add(1)
                .ok_or(OutlineDiagnostic::MalformedParserOutput)?;
            (id, FoldState::All)
        };
        result.push(heading_fact(id, fold, line_number, heading)?);
    }
    Ok(result)
}

fn heading_fact(
    id: HeadingId,
    fold: FoldState,
    line: usize,
    parsed: ParsedHeading,
) -> Result<HeadingFact, OutlineDiagnostic> {
    let level = HeadingLevel::try_from(parsed.level)
        .map_err(|_| OutlineDiagnostic::MalformedParserOutput)?;
    Ok(HeadingFact {
        id,
        line: OutlineLine::from_zero_based(line),
        level,
        fold,
        todo: parsed.todo,
        priority: parsed.priority,
        tags: parsed.tags,
        title: parsed.title,
    })
}

fn current_heading_index(model: &OutlineModel) -> Option<usize> {
    match model
        .headings
        .binary_search_by_key(&model.cursor.line, |heading| heading.line.get())
    {
        Ok(index) => Some(index),
        Err(0) => None,
        Err(index) => Some(index - 1),
    }
}

fn clamp_cursor(cursor: CursorFacts, lines: &[String]) -> CursorFacts {
    let line = cursor.line.min(lines.len().saturating_sub(1));
    let column = floor_char_boundary(&lines[line], cursor.column.min(lines[line].len()));
    CursorFacts { line, column }
}

fn floor_char_boundary(text: &str, mut index: usize) -> usize {
    while index > 0 && !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

fn previous_char_boundary(text: &str, index: usize) -> usize {
    text[..index]
        .char_indices()
        .next_back()
        .map_or(0, |(offset, _)| offset)
}

fn next_char_boundary(text: &str, index: usize) -> usize {
    text[index..]
        .char_indices()
        .nth(1)
        .map_or(text.len(), |(offset, _)| index + offset)
}

fn apply_text_edit(
    candidate: &mut OutlineModel,
    edit: TextEdit,
) -> Result<bool, OutlineDiagnostic> {
    let cursor = candidate.cursor;
    if cursor.line >= candidate.lines.len()
        || cursor.column > candidate.lines[cursor.line].len()
        || !candidate.lines[cursor.line].is_char_boundary(cursor.column)
    {
        return Err(OutlineDiagnostic::InvalidCursor);
    }
    match edit {
        TextEdit::Insert('\n') => {
            let suffix = candidate.lines[cursor.line].split_off(cursor.column);
            candidate.lines.insert(cursor.line + 1, suffix);
            candidate.cursor = CursorFacts {
                line: cursor.line + 1,
                column: 0,
            };
            Ok(true)
        }
        TextEdit::Insert(character) => {
            candidate.lines[cursor.line].insert(cursor.column, character);
            candidate.cursor.column += character.len_utf8();
            Ok(true)
        }
        TextEdit::DeleteBackward if cursor.column > 0 => {
            let previous = previous_char_boundary(&candidate.lines[cursor.line], cursor.column);
            candidate.lines[cursor.line].drain(previous..cursor.column);
            candidate.cursor.column = previous;
            Ok(true)
        }
        TextEdit::DeleteBackward if cursor.line > 0 => {
            let suffix = candidate.lines.remove(cursor.line);
            let previous_line = cursor.line - 1;
            let column = candidate.lines[previous_line].len();
            candidate.lines[previous_line].push_str(&suffix);
            candidate.cursor = CursorFacts {
                line: previous_line,
                column,
            };
            Ok(true)
        }
        TextEdit::DeleteBackward => Ok(false),
        TextEdit::DeleteForward if cursor.column < candidate.lines[cursor.line].len() => {
            let next = next_char_boundary(&candidate.lines[cursor.line], cursor.column);
            candidate.lines[cursor.line].drain(cursor.column..next);
            Ok(true)
        }
        TextEdit::DeleteForward if cursor.line + 1 < candidate.lines.len() => {
            let suffix = candidate.lines.remove(cursor.line + 1);
            candidate.lines[cursor.line].push_str(&suffix);
            Ok(true)
        }
        TextEdit::DeleteForward => Ok(false),
        TextEdit::DeleteWordBackward if cursor.column == 0 => {
            apply_text_edit(candidate, TextEdit::DeleteBackward)
        }
        TextEdit::DeleteWordBackward => {
            let prefix = &candidate.lines[cursor.line][..cursor.column];
            let mut start = cursor.column;
            let mut saw_non_whitespace = false;
            for (offset, character) in prefix.char_indices().rev() {
                if saw_non_whitespace && character.is_whitespace() {
                    break;
                }
                if !character.is_whitespace() {
                    saw_non_whitespace = true;
                }
                start = offset;
            }
            candidate.lines[cursor.line].drain(start..cursor.column);
            candidate.cursor.column = start;
            Ok(true)
        }
    }
}

fn move_cursor(model: &OutlineModel, movement: CursorMove) -> OutlineTransition {
    let mut candidate = model.clone();
    let old = candidate.cursor;
    candidate.cursor = match movement {
        CursorMove::Left if old.column > 0 => CursorFacts {
            line: old.line,
            column: previous_char_boundary(&candidate.lines[old.line], old.column),
        },
        CursorMove::Left if old.line > 0 => CursorFacts {
            line: old.line - 1,
            column: candidate.lines[old.line - 1].len(),
        },
        CursorMove::Left => old,
        CursorMove::Right if old.column < candidate.lines[old.line].len() => CursorFacts {
            line: old.line,
            column: next_char_boundary(&candidate.lines[old.line], old.column),
        },
        CursorMove::Right if old.line + 1 < candidate.lines.len() => CursorFacts {
            line: old.line + 1,
            column: 0,
        },
        CursorMove::Right => old,
        CursorMove::Up if old.line > 0 => CursorFacts {
            line: old.line - 1,
            column: floor_char_boundary(
                &candidate.lines[old.line - 1],
                old.column.min(candidate.lines[old.line - 1].len()),
            ),
        },
        CursorMove::Up => old,
        CursorMove::Down if old.line + 1 < candidate.lines.len() => CursorFacts {
            line: old.line + 1,
            column: floor_char_boundary(
                &candidate.lines[old.line + 1],
                old.column.min(candidate.lines[old.line + 1].len()),
            ),
        },
        CursorMove::Down => old,
        CursorMove::Home => CursorFacts {
            line: old.line,
            column: 0,
        },
        CursorMove::End => CursorFacts {
            line: old.line,
            column: candidate.lines[old.line].len(),
        },
        CursorMove::To(target) => {
            if target.line >= candidate.lines.len()
                || target.column > candidate.lines[target.line].len()
                || !candidate.lines[target.line].is_char_boundary(target.column)
            {
                return OutlineTransition::rejected(model, OutlineDiagnostic::InvalidCursor);
            }
            target
        }
    };
    if candidate.cursor == old {
        OutlineTransition::ignored(model, None)
    } else {
        OutlineTransition::accepted(
            candidate,
            vec![OutlineInvalidation::Cursor, OutlineInvalidation::Projection],
        )
    }
}

fn change_current_fold<F>(model: &OutlineModel, change: F) -> OutlineTransition
where
    F: FnOnce(FoldState) -> FoldState,
{
    let Some(index) = current_heading_index(model) else {
        return OutlineTransition::ignored(model, Some(OutlineDiagnostic::NoCurrentHeading));
    };
    let mut candidate = model.clone();
    candidate.headings[index].fold = change(candidate.headings[index].fold);
    OutlineTransition::accepted(candidate, vec![OutlineInvalidation::Projection])
}

fn set_all_folds(model: &OutlineModel, fold: FoldState) -> OutlineTransition {
    if model.headings.iter().all(|heading| heading.fold == fold) {
        return OutlineTransition::ignored(model, None);
    }
    let mut candidate = model.clone();
    for heading in &mut candidate.headings {
        heading.fold = fold;
    }
    OutlineTransition::accepted(candidate, vec![OutlineInvalidation::Projection])
}

fn cycle_current_todo(candidate: &mut OutlineModel) -> Result<bool, OutlineDiagnostic> {
    let Some(index) = current_heading_index(candidate) else {
        return Err(OutlineDiagnostic::NoCurrentHeading);
    };
    if matches!(candidate.parser, ParserStrategy::Custom(_)) {
        return Err(OutlineDiagnostic::InvalidStructure);
    }
    if candidate.todo_keywords.is_empty() {
        return Ok(false);
    }
    let heading = &candidate.headings[index];
    let current = heading.todo.as_deref();
    let current_index = current.and_then(|keyword| {
        candidate
            .todo_keywords
            .iter()
            .position(|candidate| candidate == keyword)
    });
    let next = match current_index {
        Some(index) if index + 1 < candidate.todo_keywords.len() => {
            Some(candidate.todo_keywords[index + 1].as_str())
        }
        Some(_) => None,
        None => Some(candidate.todo_keywords[0].as_str()),
    };
    let line_index = heading.line.get();
    candidate.lines[line_index] = replace_todo_in_line(&candidate.lines[line_index], current, next);
    Ok(true)
}

fn subtree_end(headings: &[HeadingFact], index: usize, total_lines: usize) -> usize {
    let level = headings[index].level;
    headings[index + 1..]
        .iter()
        .find(|heading| heading.level <= level)
        .map_or(total_lines, |heading| heading.line.get())
}

fn can_demote_subtree(model: &OutlineModel, index: usize) -> bool {
    let end = subtree_end(&model.headings, index, model.lines.len());
    model.headings[index..]
        .iter()
        .take_while(|heading| heading.line.get() < end)
        .all(|heading| heading.level.get() < MAX_HEADING_LEVEL)
}

fn adjust_current_subtree(
    candidate: &mut OutlineModel,
    delta: i8,
) -> Result<bool, OutlineDiagnostic> {
    let Some(index) = current_heading_index(candidate) else {
        return Err(OutlineDiagnostic::NoCurrentHeading);
    };
    if delta < 0 && candidate.headings[index].level.get() == 1 {
        return Ok(false);
    }
    if delta > 0 && !can_demote_subtree(candidate, index) {
        return Err(OutlineDiagnostic::InvalidStructure);
    }
    let start = candidate.headings[index].line.get();
    let end = subtree_end(&candidate.headings, index, candidate.lines.len());
    let syntax = match candidate.parser {
        ParserStrategy::Org => HeadingSyntax::Org,
        ParserStrategy::Markdown => HeadingSyntax::Markdown,
        ParserStrategy::Custom(_) => return Err(OutlineDiagnostic::InvalidStructure),
    };
    for heading in &candidate.headings[index..] {
        if heading.line.get() >= end {
            break;
        }
        adjust_marker(&mut candidate.lines[heading.line.get()], syntax, delta)?;
    }
    candidate.cursor.line = start;
    Ok(true)
}

fn adjust_marker(
    line: &mut String,
    syntax: HeadingSyntax,
    delta: i8,
) -> Result<(), OutlineDiagnostic> {
    let marker = match syntax {
        HeadingSyntax::Org => b'*',
        HeadingSyntax::Markdown => b'#',
    };
    let count = line.bytes().take_while(|byte| *byte == marker).count();
    let next = if delta < 0 {
        count.checked_sub(delta.unsigned_abs() as usize)
    } else {
        count.checked_add(delta as usize)
    }
    .filter(|level| (1..=MAX_HEADING_LEVEL).contains(level))
    .ok_or(OutlineDiagnostic::InvalidStructure)?;
    *line = format!(
        "{}{}",
        (marker as char).to_string().repeat(next),
        &line[count..]
    );
    Ok(())
}

fn sibling_index(headings: &[HeadingFact], index: usize, down: bool) -> Option<usize> {
    let level = headings[index].level;
    if down {
        for (next, heading) in headings.iter().enumerate().skip(index + 1) {
            if heading.level == level {
                return Some(next);
            }
            if heading.level < level {
                return None;
            }
        }
    } else {
        for previous in (0..index).rev() {
            if headings[previous].level == level {
                return Some(previous);
            }
            if headings[previous].level < level {
                return None;
            }
        }
    }
    None
}

fn move_current_subtree(
    candidate: &mut OutlineModel,
    down: bool,
) -> Result<bool, OutlineDiagnostic> {
    let Some(index) = current_heading_index(candidate) else {
        return Err(OutlineDiagnostic::NoCurrentHeading);
    };
    let Some(sibling) = sibling_index(&candidate.headings, index, down) else {
        return Ok(false);
    };
    let current_start = candidate.headings[index].line.get();
    let current_end = subtree_end(&candidate.headings, index, candidate.lines.len());
    let sibling_start = candidate.headings[sibling].line.get();
    if down {
        let sibling_end = subtree_end(&candidate.headings, sibling, candidate.lines.len());
        let next_len = sibling_end - sibling_start;
        candidate.lines[current_start..sibling_end].rotate_left(current_end - current_start);
        candidate.cursor = CursorFacts {
            line: current_start + next_len,
            column: 0,
        };
    } else {
        candidate.lines[sibling_start..current_end].rotate_right(current_end - current_start);
        candidate.cursor = CursorFacts {
            line: sibling_start,
            column: 0,
        };
    }
    Ok(true)
}

fn insert_heading(candidate: &mut OutlineModel, as_child: bool) -> Result<bool, OutlineDiagnostic> {
    let level = current_heading_index(candidate).map_or(1, |index| {
        candidate.headings[index].level.get() + usize::from(as_child)
    });
    if level > MAX_HEADING_LEVEL {
        return Err(OutlineDiagnostic::InvalidStructure);
    }
    let marker = match candidate.parser {
        ParserStrategy::Org => '*',
        ParserStrategy::Markdown => '#',
        ParserStrategy::Custom(_) => return Err(OutlineDiagnostic::InvalidStructure),
    };
    let insert_at = candidate.cursor.line + 1;
    candidate
        .lines
        .insert(insert_at, format!("{} ", marker.to_string().repeat(level)));
    candidate.cursor = CursorFacts {
        line: insert_at,
        column: level + 1,
    };
    Ok(true)
}

/// One immutable visible-line projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleLine {
    /// Source document line.
    pub line: OutlineLine,
    /// Accepted line text.
    pub text: String,
    /// Stable heading identity when this line is a heading.
    pub heading: Option<HeadingId>,
    /// Fold state when this line is a heading.
    pub fold: Option<FoldState>,
    /// True when the accepted cursor is on this line.
    pub cursor: bool,
}

/// Logical actions eligible at the current accepted state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EligibleAction {
    /// Fold operations are available.
    Fold,
    /// TODO cycling is available.
    CycleTodo,
    /// Promotion is available.
    Promote,
    /// Demotion is available without exceeding the accepted heading depth.
    Demote,
    /// Subtree movement is available.
    MoveSubtree,
    /// A save intent can be requested.
    RequestSave,
}

/// Pure renderer-facing projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutlineProjection {
    /// Accepted revision represented by this projection.
    pub revision: ContentRevision,
    /// Visible lines after fold policy.
    pub visible_lines: Vec<VisibleLine>,
    /// Accepted heading facts.
    pub headings: Vec<HeadingFact>,
    /// Accepted cursor facts.
    pub cursor: CursorFacts,
    /// Eligible logical actions.
    pub eligible_actions: Vec<EligibleAction>,
    /// Bounded renderer-owned scroll request.
    pub scroll_request: usize,
    /// Projection diagnostics.
    pub diagnostics: Vec<OutlineDiagnostic>,
    /// Logical invalidation represented by the projection.
    pub invalidation: Vec<OutlineInvalidation>,
}

/// Derives an immutable outline projection. Calling this function repeatedly
/// with equal inputs returns equal output and cannot repair model state.
#[must_use]
pub fn project(model: &OutlineModel, viewport: ViewportFacts) -> OutlineProjection {
    let all_visible = visible_line_numbers(model);
    let cursor_position = all_visible
        .iter()
        .position(|line| *line == model.cursor.line)
        .unwrap_or(0);
    let max_scroll = all_visible.len().saturating_sub(viewport.visible_rows);
    let mut scroll = viewport.requested_scroll.min(max_scroll);
    if viewport.visible_rows > 0 {
        if cursor_position < scroll {
            scroll = cursor_position;
        } else if cursor_position >= scroll.saturating_add(viewport.visible_rows) {
            scroll = cursor_position + 1 - viewport.visible_rows;
        }
    } else {
        scroll = cursor_position.min(max_scroll);
    }
    let visible_lines = all_visible
        .iter()
        .map(|line| {
            let heading = model
                .headings
                .iter()
                .find(|heading| heading.line.get() == *line);
            VisibleLine {
                line: OutlineLine::from_zero_based(*line),
                text: model.lines[*line].clone(),
                heading: heading.map(|heading| heading.id),
                fold: heading.map(|heading| heading.fold),
                cursor: *line == model.cursor.line,
            }
        })
        .collect();
    let mut eligible_actions = vec![EligibleAction::RequestSave];
    if let Some(index) = current_heading_index(model) {
        eligible_actions.push(EligibleAction::Fold);
        if !matches!(model.parser, ParserStrategy::Custom(_)) {
            eligible_actions.push(EligibleAction::CycleTodo);
            if can_demote_subtree(model, index) {
                eligible_actions.push(EligibleAction::Demote);
            }
        }
        eligible_actions.push(EligibleAction::MoveSubtree);
        if !matches!(model.parser, ParserStrategy::Custom(_))
            && model.headings[index].level.get() > 1
        {
            eligible_actions.push(EligibleAction::Promote);
        }
    }
    let diagnostics = if viewport.visible_rows > MAX_VISIBLE_ROWS {
        vec![OutlineDiagnostic::InvalidViewport]
    } else {
        Vec::new()
    };
    OutlineProjection {
        revision: model.revision,
        visible_lines,
        headings: model.headings.clone(),
        cursor: model.cursor,
        eligible_actions,
        scroll_request: scroll,
        diagnostics,
        invalidation: vec![OutlineInvalidation::Renderer],
    }
}

fn visible_line_numbers(model: &OutlineModel) -> Vec<usize> {
    let mut visible = Vec::with_capacity(model.lines.len());
    for line in 0..model.lines.len() {
        let hidden = model.headings.iter().enumerate().any(|(index, heading)| {
            if heading.line.get() >= line {
                return false;
            }
            let end = subtree_end(&model.headings, index, model.lines.len());
            if line >= end {
                return false;
            }
            match heading.fold {
                FoldState::All => false,
                FoldState::Folded => true,
                FoldState::Children => {
                    if let Some(line_heading) = model
                        .headings
                        .iter()
                        .find(|candidate| candidate.line.get() == line)
                    {
                        line_heading.level.get() != heading.level.get() + 1
                    } else {
                        let next_heading = model.headings.get(index + 1);
                        next_heading.is_some_and(|next| line >= next.line.get())
                    }
                }
            }
        });
        if !hidden {
            visible.push(line);
        }
    }
    visible
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(text: &str) -> OutlineModel {
        OutlineModel::try_new(
            text.lines().map(str::to_string).collect(),
            ParserStrategy::Org,
            None,
        )
        .unwrap()
    }

    fn accepted(model: &OutlineModel, message: OutlineMessage) -> OutlineModel {
        let transition = update(model, message, None);
        assert_eq!(transition.disposition, TransitionDisposition::Accepted);
        transition.model
    }

    #[test]
    fn initialization_binds_revision_content_and_index() {
        let model = model("* A\nbody\n** B");
        assert_eq!(model.revision(), ContentRevision::new(0));
        assert_eq!(model.headings().len(), 2);
        assert_eq!(model.headings()[1].line.get(), 2);
    }

    #[test]
    fn accepted_edit_advances_revision_and_rebuilds_index() {
        let model = model("body");
        let model = accepted(
            &model,
            OutlineMessage::ReplaceContent {
                expected_revision: model.revision(),
                lines: vec!["* Added".into()],
            },
        );
        assert_eq!(model.revision(), ContentRevision::new(1));
        assert_eq!(model.headings().len(), 1);
        assert_eq!(model.headings()[0].title, "Added");
    }

    #[test]
    fn stale_edit_preserves_complete_model() {
        let model = model("* A");
        let transition = update(
            &model,
            OutlineMessage::Edit {
                expected_revision: ContentRevision::new(7),
                edit: TextEdit::Insert('x'),
            },
            None,
        );
        assert_eq!(transition.disposition, TransitionDisposition::Rejected);
        assert_eq!(transition.model, model);
        assert!(matches!(
            transition.diagnostics.as_slice(),
            [OutlineDiagnostic::StaleRevision { .. }]
        ));
    }

    struct BangParser;

    impl HeadingParser for BangParser {
        fn parse_line(&self, line: &str) -> Option<ParsedHeading> {
            let level = line.bytes().take_while(|&byte| byte == b'!').count();
            if level == 0 {
                return None;
            }
            line.get(level..)?
                .strip_prefix(' ')
                .map(|title| ParsedHeading {
                    level,
                    todo: None,
                    priority: None,
                    tags: Vec::new(),
                    title: title.into(),
                })
        }
    }

    struct ZeroLevelParser;

    impl HeadingParser for ZeroLevelParser {
        fn parse_line(&self, _line: &str) -> Option<ParsedHeading> {
            Some(ParsedHeading {
                level: 0,
                todo: None,
                priority: None,
                tags: Vec::new(),
                title: "invalid".into(),
            })
        }
    }

    #[test]
    fn matching_custom_parser_is_scoped_and_accepted() {
        let model = model("! Custom");
        let identity = ParserIdentity::new("bang", 1);
        let transition = update(
            &model,
            OutlineMessage::SetParser {
                expected_revision: model.revision(),
                parser: ParserStrategy::Custom(identity.clone()),
            },
            Some(CustomParserCapability {
                identity: &identity,
                parser: &BangParser,
            }),
        );
        assert_eq!(transition.disposition, TransitionDisposition::Accepted);
        assert_eq!(transition.model.revision(), ContentRevision::new(1));
        assert_eq!(transition.model.headings()[0].title, "Custom");
        assert_eq!(transition.model.parser(), &ParserStrategy::Custom(identity));
    }

    #[test]
    fn custom_parser_rejects_todo_marker_edits_and_hides_unsupported_actions() {
        let identity = ParserIdentity::new("bang", 1);
        let model = OutlineModel::try_new(
            vec!["! Custom".into()],
            ParserStrategy::Custom(identity.clone()),
            Some(CustomParserCapability {
                identity: &identity,
                parser: &BangParser,
            }),
        )
        .unwrap();
        let transition = update(
            &model,
            OutlineMessage::CycleTodo {
                expected_revision: model.revision(),
            },
            Some(CustomParserCapability {
                identity: &identity,
                parser: &BangParser,
            }),
        );
        assert_eq!(transition.disposition, TransitionDisposition::Rejected);
        assert_eq!(
            transition.diagnostics,
            vec![OutlineDiagnostic::InvalidStructure]
        );
        assert_eq!(transition.model, model);

        let projection = project(
            &model,
            ViewportFacts {
                visible_rows: 5,
                ..ViewportFacts::default()
            },
        );
        assert!(
            !projection
                .eligible_actions
                .contains(&EligibleAction::CycleTodo)
        );
        assert!(
            !projection
                .eligible_actions
                .contains(&EligibleAction::Demote)
        );
        assert!(
            projection
                .eligible_actions
                .contains(&EligibleAction::MoveSubtree)
        );

        let nested = OutlineModel::try_new(
            vec!["! Parent".into(), "!! Child".into()],
            ParserStrategy::Custom(identity.clone()),
            Some(CustomParserCapability {
                identity: &identity,
                parser: &BangParser,
            }),
        )
        .unwrap();
        let nested = accepted(
            &nested,
            OutlineMessage::MoveCursor(CursorMove::To(CursorFacts { line: 1, column: 0 })),
        );
        let projection = project(&nested, ViewportFacts::default());
        assert!(
            !projection
                .eligible_actions
                .contains(&EligibleAction::Promote)
        );
    }

    #[test]
    fn malformed_custom_parser_fails_closed() {
        let model = model("* A");
        let identity = ParserIdentity::new("zero", 1);
        let transition = update(
            &model,
            OutlineMessage::SetParser {
                expected_revision: model.revision(),
                parser: ParserStrategy::Custom(identity.clone()),
            },
            Some(CustomParserCapability {
                identity: &identity,
                parser: &ZeroLevelParser,
            }),
        );
        assert_eq!(transition.disposition, TransitionDisposition::Rejected);
        assert_eq!(transition.model, model);
        assert_eq!(
            transition.diagnostics,
            vec![OutlineDiagnostic::MalformedParserOutput]
        );
    }

    #[test]
    fn custom_parser_identity_must_match() {
        let model = model("* A");
        let stored = ParserIdentity::new("custom", 2);
        let supplied = ParserIdentity::new("custom", 1);
        let transition = update(
            &model,
            OutlineMessage::SetParser {
                expected_revision: model.revision(),
                parser: ParserStrategy::Custom(stored),
            },
            Some(CustomParserCapability {
                identity: &supplied,
                parser: &ZeroLevelParser,
            }),
        );
        assert_eq!(transition.disposition, TransitionDisposition::Rejected);
        assert_eq!(transition.model, model);
        assert_eq!(
            transition.diagnostics,
            vec![OutlineDiagnostic::CustomParserUnavailable]
        );
    }

    #[test]
    fn fold_todo_promote_and_move_are_typed_updates() {
        let original = model("* A\n** TODO Child\n* B");
        let at_child = accepted(
            &original,
            OutlineMessage::MoveCursor(CursorMove::To(CursorFacts { line: 1, column: 0 })),
        );
        let folded = accepted(&at_child, OutlineMessage::CycleVisibility);
        assert_eq!(folded.headings()[1].fold, FoldState::Folded);
        let todo = accepted(
            &folded,
            OutlineMessage::CycleTodo {
                expected_revision: folded.revision(),
            },
        );
        assert!(todo.lines()[1].contains("IN_PROGRESS"));
        let promoted = accepted(
            &todo,
            OutlineMessage::Promote {
                expected_revision: todo.revision(),
            },
        );
        assert_eq!(promoted.lines()[1], "* IN_PROGRESS Child");
        let moved = accepted(
            &promoted,
            OutlineMessage::MoveSubtreeDown {
                expected_revision: promoted.revision(),
            },
        );
        assert_eq!(moved.lines()[2], "* IN_PROGRESS Child");
    }

    #[test]
    fn demote_eligibility_tracks_deepest_subtree_heading() {
        let parent = "*".repeat(MAX_HEADING_LEVEL - 2);
        let child = "*".repeat(MAX_HEADING_LEVEL - 1);
        let original = model(&format!("{parent} Parent\n{child} Child\n* Sibling"));

        assert!(
            project(&original, ViewportFacts::default())
                .eligible_actions
                .contains(&EligibleAction::Demote)
        );
        let demoted = accepted(
            &original,
            OutlineMessage::Demote {
                expected_revision: original.revision(),
            },
        );
        assert_eq!(demoted.headings()[0].level.get(), MAX_HEADING_LEVEL - 1);
        assert_eq!(demoted.headings()[1].level.get(), MAX_HEADING_LEVEL);

        let projection = project(&demoted, ViewportFacts::default());
        assert!(
            !projection
                .eligible_actions
                .contains(&EligibleAction::Demote)
        );
        assert!(
            projection
                .eligible_actions
                .contains(&EligibleAction::Promote)
        );
        let rejected = update(
            &demoted,
            OutlineMessage::Demote {
                expected_revision: demoted.revision(),
            },
            None,
        );
        assert_eq!(rejected.disposition, TransitionDisposition::Rejected);
        assert_eq!(
            rejected.diagnostics,
            vec![OutlineDiagnostic::InvalidStructure]
        );
        assert_eq!(rejected.model, demoted);

        let at_max_child = accepted(
            &demoted,
            OutlineMessage::MoveCursor(CursorMove::To(CursorFacts { line: 1, column: 0 })),
        );
        assert!(
            !project(&at_max_child, ViewportFacts::default())
                .eligible_actions
                .contains(&EligibleAction::Demote)
        );
    }

    #[test]
    fn custom_todo_keywords_reindex_and_cycle_without_duplicate_prefixes() {
        for (parser, marker) in [(ParserStrategy::Org, "*"), (ParserStrategy::Markdown, "#")] {
            let original =
                OutlineModel::try_new(vec![format!("{marker} Task")], parser.clone(), None)
                    .unwrap();
            let policy = vec!["NEXT".into(), "DONE".into()];
            let mut current = accepted(&original, OutlineMessage::SetTodoKeywords(policy.clone()));
            for (line, todo) in [
                (format!("{marker} NEXT Task"), Some("NEXT")),
                (format!("{marker} DONE Task"), Some("DONE")),
                (format!("{marker} Task"), None),
            ] {
                current = accepted(
                    &current,
                    OutlineMessage::CycleTodo {
                        expected_revision: current.revision(),
                    },
                );
                assert_eq!(current.lines()[0], line);
                assert_eq!(current.headings()[0].todo.as_deref(), todo);
                assert_eq!(current.headings()[0].title, "Task");
            }

            let existing =
                OutlineModel::try_new(vec![format!("{marker} NEXT Task")], parser.clone(), None)
                    .unwrap();
            let reparsed = accepted(&existing, OutlineMessage::SetTodoKeywords(policy));
            assert_eq!(reparsed.headings()[0].todo.as_deref(), Some("NEXT"));
            assert_eq!(reparsed.headings()[0].title, "Task");
            assert_eq!(reparsed.revision(), ContentRevision::new(1));
            let fallback =
                OutlineModel::try_new(vec![format!("{marker} WAIT Task")], parser, None).unwrap();
            assert_eq!(fallback.headings()[0].todo.as_deref(), Some("WAIT"));
        }
    }

    #[test]
    fn todo_cycle_preserves_heading_spacing_priority_and_tags() {
        for (parser, marker) in [(ParserStrategy::Org, "*"), (ParserStrategy::Markdown, "#")] {
            let original = OutlineModel::try_new(
                vec![format!("{marker}  TODO  [#A] Café :tag:")],
                parser.clone(),
                None,
            )
            .unwrap();
            let mut current = original;
            for (line, todo) in [
                (
                    format!("{marker}  IN_PROGRESS  [#A] Café :tag:"),
                    Some("IN_PROGRESS"),
                ),
                (format!("{marker}  DONE  [#A] Café :tag:"), Some("DONE")),
                (format!("{marker}   [#A] Café :tag:"), None),
            ] {
                current = accepted(
                    &current,
                    OutlineMessage::CycleTodo {
                        expected_revision: current.revision(),
                    },
                );
                assert_eq!(current.lines()[0], line);
                assert_eq!(current.headings()[0].todo.as_deref(), todo);
                assert_eq!(current.headings()[0].priority, Some('A'));
                assert_eq!(current.headings()[0].title, "Café");
                assert_eq!(current.headings()[0].tags, ["tag"]);
            }

            let unmarked =
                OutlineModel::try_new(vec![format!("{marker}   Draft")], parser, None).unwrap();
            let marked = accepted(
                &unmarked,
                OutlineMessage::CycleTodo {
                    expected_revision: unmarked.revision(),
                },
            );
            assert_eq!(marked.lines()[0], format!("{marker}   TODO Draft"));
        }
    }

    #[test]
    fn remaining_structure_and_global_fold_messages_are_covered() {
        let original = model("* A\n** Child\n* B");
        let folded = accepted(&original, OutlineMessage::FoldAll);
        assert!(
            folded
                .headings()
                .iter()
                .all(|heading| heading.fold == FoldState::Folded)
        );
        let unfolded = accepted(&folded, OutlineMessage::UnfoldAll);
        let at_child = accepted(
            &unfolded,
            OutlineMessage::MoveCursor(CursorMove::To(CursorFacts { line: 1, column: 0 })),
        );
        let demoted = accepted(
            &at_child,
            OutlineMessage::Demote {
                expected_revision: at_child.revision(),
            },
        );
        assert_eq!(demoted.lines()[1], "*** Child");
        let inserted = accepted(
            &demoted,
            OutlineMessage::InsertHeading {
                expected_revision: demoted.revision(),
                as_child: true,
            },
        );
        assert_eq!(inserted.lines()[2], "**** ");
        let at_last = accepted(
            &inserted,
            OutlineMessage::MoveCursor(CursorMove::To(CursorFacts { line: 3, column: 0 })),
        );
        let moved_up = accepted(
            &at_last,
            OutlineMessage::MoveSubtreeUp {
                expected_revision: at_last.revision(),
            },
        );
        assert_eq!(moved_up.lines()[0], "* B");
        let viewport = update(
            &moved_up,
            OutlineMessage::ViewportChanged(ViewportFacts {
                visible_rows: 3,
                requested_scroll: 0,
            }),
            None,
        );
        assert_eq!(viewport.disposition, TransitionDisposition::Accepted);
        assert_eq!(viewport.model, moved_up);
    }

    #[test]
    fn invalid_promotion_is_ignored_atomically() {
        let model = model("* A\n** B");
        let transition = update(
            &model,
            OutlineMessage::Promote {
                expected_revision: model.revision(),
            },
            None,
        );
        assert_eq!(transition.disposition, TransitionDisposition::Ignored);
        assert_eq!(transition.model, model);
    }

    #[test]
    fn stable_heading_identity_survives_subtree_move() {
        let original = model("* A\n* B");
        let first_id = original.headings()[0].id;
        let moved = accepted(
            &original,
            OutlineMessage::MoveSubtreeDown {
                expected_revision: original.revision(),
            },
        );
        assert_eq!(moved.headings()[1].title, "A");
        assert_eq!(moved.headings()[1].id, first_id);
    }

    #[test]
    fn uneven_subtree_move_round_trip_keeps_content_cursor_and_heading_identity() {
        let original_text = "* Alpha\nα\n** Child\nnested\n\n* Beta\nβ";
        let original = model(original_text);
        let ids: Vec<_> = original
            .headings()
            .iter()
            .map(|heading| heading.id)
            .collect();

        let moved = accepted(
            &original,
            OutlineMessage::MoveSubtreeDown {
                expected_revision: original.revision(),
            },
        );
        assert_eq!(
            moved.lines().join("\n"),
            "* Beta\nβ\n* Alpha\nα\n** Child\nnested\n"
        );
        assert_eq!(moved.cursor(), CursorFacts { line: 2, column: 0 });
        assert_eq!(moved.headings()[0].id, ids[2]);
        assert_eq!(moved.headings()[1].id, ids[0]);
        assert_eq!(moved.headings()[2].id, ids[1]);

        let restored = accepted(
            &moved,
            OutlineMessage::MoveSubtreeUp {
                expected_revision: moved.revision(),
            },
        );
        assert_eq!(restored.lines().join("\n"), original_text);
        assert_eq!(restored.cursor(), CursorFacts::default());
        assert_eq!(
            restored
                .headings()
                .iter()
                .map(|heading| heading.id)
                .collect::<Vec<_>>(),
            ids
        );
    }

    #[test]
    fn replacement_clamps_cursor_and_empty_content() {
        let model = accepted(
            &model("* A\nbody"),
            OutlineMessage::MoveCursor(CursorMove::To(CursorFacts { line: 1, column: 4 })),
        );
        let model = accepted(
            &model,
            OutlineMessage::ReplaceContent {
                expected_revision: model.revision(),
                lines: Vec::new(),
            },
        );
        assert_eq!(model.lines(), &[String::new()]);
        assert_eq!(model.cursor(), CursorFacts::default());
    }

    #[test]
    fn projection_is_deterministic_and_immutable() {
        let model = model("* A\nbody\n** B\nchild");
        let folded = accepted(&model, OutlineMessage::CycleVisibility);
        let before = folded.clone();
        let viewport = ViewportFacts {
            visible_rows: 2,
            requested_scroll: 99,
        };
        let first = project(&folded, viewport);
        let second = project(&folded, viewport);
        assert_eq!(first, second);
        assert_eq!(folded, before);
        assert_eq!(first.visible_lines.len(), 1);
        assert_eq!(first.visible_lines[0].text, "* A");
    }

    #[test]
    fn narrow_and_invalid_viewports_do_not_mutate_model() {
        let model = model("* A\nbody");
        let before = model.clone();
        let narrow = project(
            &model,
            ViewportFacts {
                visible_rows: 0,
                requested_scroll: usize::MAX,
            },
        );
        assert_eq!(model, before);
        assert_eq!(narrow.scroll_request, 0);
        let invalid = project(
            &model,
            ViewportFacts {
                visible_rows: MAX_VISIBLE_ROWS + 1,
                requested_scroll: 0,
            },
        );
        assert_eq!(
            invalid.diagnostics,
            vec![OutlineDiagnostic::InvalidViewport]
        );
    }

    #[test]
    fn save_is_only_a_revision_bound_intent_and_cancel_is_a_noop() {
        let model = model("* A");
        let transition = update(&model, OutlineMessage::RequestSave, None);
        assert_eq!(transition.disposition, TransitionDisposition::Accepted);
        assert_eq!(transition.model, model);
        assert_eq!(transition.intents.len(), 1);

        let cancelled = update(&model, OutlineMessage::Cancel, None);
        assert_eq!(cancelled.disposition, TransitionDisposition::Ignored);
        assert_eq!(cancelled.model, model);
        assert!(cancelled.intents.is_empty());
    }

    #[test]
    fn newline_forward_delete_and_word_delete_are_atomic() {
        let original = model("alpha beta");
        let split = accepted(
            &original,
            OutlineMessage::Edit {
                expected_revision: original.revision(),
                edit: TextEdit::Insert('\n'),
            },
        );
        assert_eq!(split.lines(), &[String::new(), "alpha beta".into()]);
        let at_first = accepted(&split, OutlineMessage::MoveCursor(CursorMove::Up));
        let joined = accepted(
            &at_first,
            OutlineMessage::Edit {
                expected_revision: at_first.revision(),
                edit: TextEdit::DeleteForward,
            },
        );
        let at_end = accepted(&joined, OutlineMessage::MoveCursor(CursorMove::End));
        let deleted = accepted(
            &at_end,
            OutlineMessage::Edit {
                expected_revision: at_end.revision(),
                edit: TextEdit::DeleteWordBackward,
            },
        );
        assert_eq!(deleted.lines()[0], "alpha ");
    }

    #[test]
    fn utf8_edits_keep_cursor_on_boundaries() {
        let model = accepted(
            &model(""),
            OutlineMessage::Edit {
                expected_revision: ContentRevision::new(0),
                edit: TextEdit::Insert('é'),
            },
        );
        assert_eq!(model.cursor().column, 2);
        let model = accepted(
            &model,
            OutlineMessage::Edit {
                expected_revision: model.revision(),
                edit: TextEdit::DeleteBackward,
            },
        );
        assert_eq!(model.lines()[0], "");
        assert_eq!(model.cursor().column, 0);
    }
}
