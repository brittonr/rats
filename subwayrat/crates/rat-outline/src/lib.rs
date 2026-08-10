//! Folding structured editor for ratatui.
//!
//! Wraps `rat_editor::Editor` with heading-aware features: fold/unfold,
//! visibility cycling, structural editing (promote/demote/move subtree),
//! and TODO state management.
//!
//! # Architecture
//!
//! [`OutlineModel`] is the pure local update boundary. It owns accepted
//! content, cursor, stable heading, fold, TODO, and parser identity facts.
//! Rendering consumes immutable projections. [`OutlineState`] remains as a
//! compatibility shell for existing `rat_editor` callers.
//!
//! # Example
//!
//! ```rust,ignore
//! use rat_outline::{OutlineState, Action, handle_action, Outline, OutlineStyle};
//!
//! let mut state = OutlineState::new();
//! state.load_text("* TODO Top heading\nbody\n** Child heading\n");
//! handle_action(&mut state, Action::CycleVisibility);
//! ```

pub mod action;
pub mod fold;
pub mod index;
pub mod model;
pub mod parse;
pub mod render;
pub mod state;
pub mod structure;
pub mod todo;

pub use action::{Action, ActionResult, handle_action};
pub use fold::{cycle_visibility, cycle_visibility_global, visible_lines};
pub use index::{
    FoldState, HeadingIndex, HeadingInfo, HeadingLevel, OutlineLine, build_heading_index,
};
pub use model::{
    ContentRevision, CursorFacts, CursorMove, CustomParserCapability, EligibleAction, HeadingFact,
    HeadingId, OutlineDiagnostic, OutlineIntent, OutlineInvalidation, OutlineMessage, OutlineModel,
    OutlineProjection, OutlineTransition, ParserIdentity, ParserStrategy, TextEdit,
    TransitionDisposition, ViewportFacts, VisibleLine, project, update,
};
pub use parse::{HeadingParser, HeadingSyntax, MarkdownParser, OrgParser, ParsedHeading};
pub use render::{Outline, OutlineHit, OutlineRendererState, OutlineStyle};
pub use state::OutlineState;
pub use structure::{demote, move_subtree_down, move_subtree_up, promote};
pub use todo::cycle_todo;
