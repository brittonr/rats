use super::types::{ContentRevision, CursorFacts, OutlineModel, ParserStrategy};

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

/// Typed messages accepted by [`super::update`].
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
    pub(super) fn accepted(model: OutlineModel, invalidation: Vec<OutlineInvalidation>) -> Self {
        Self {
            model,
            disposition: TransitionDisposition::Accepted,
            diagnostics: Vec::new(),
            invalidation,
            intents: Vec::new(),
        }
    }

    pub(super) fn ignored(model: &OutlineModel, diagnostic: Option<OutlineDiagnostic>) -> Self {
        Self {
            model: model.clone(),
            disposition: TransitionDisposition::Ignored,
            diagnostics: diagnostic.into_iter().collect(),
            invalidation: Vec::new(),
            intents: Vec::new(),
        }
    }

    pub(super) fn rejected(model: &OutlineModel, diagnostic: OutlineDiagnostic) -> Self {
        Self {
            model: model.clone(),
            disposition: TransitionDisposition::Rejected,
            diagnostics: vec![diagnostic],
            invalidation: Vec::new(),
            intents: Vec::new(),
        }
    }
}
