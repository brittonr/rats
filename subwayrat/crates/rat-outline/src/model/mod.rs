//! Pure local outline interaction model.
//!
//! The model owns accepted document and interaction facts. It does not own a
//! renderer, terminal geometry, a parser callback, persistence, or application
//! authority. Built-in parsing is selected by value. A custom parser is a
//! scoped caller capability whose identity must match the stored parser facts.

mod editing;
mod index;
mod messages;
mod projection;
mod structure;
mod types;
mod update;

#[cfg(test)]
mod tests;

pub use messages::{
    CursorMove, OutlineDiagnostic, OutlineIntent, OutlineInvalidation, OutlineMessage,
    OutlineTransition, TextEdit, TransitionDisposition, ViewportFacts,
};
pub use projection::{EligibleAction, OutlineProjection, VisibleLine, project};
pub use types::{
    ContentRevision, CursorFacts, CustomParserCapability, HeadingFact, HeadingId,
    MAX_HEADING_LEVEL, MAX_OUTLINE_HEADINGS, MAX_OUTLINE_LINE_BYTES, MAX_OUTLINE_LINES,
    MAX_TODO_KEYWORD_BYTES, MAX_TODO_KEYWORDS, MAX_VISIBLE_ROWS, OutlineModel, ParserIdentity,
    ParserStrategy,
};
pub use update::update;
