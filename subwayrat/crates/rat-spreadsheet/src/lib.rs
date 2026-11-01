//! # rat-spreadsheet
//!
//! An editable spreadsheet widget for ratatui with formula support, cell navigation,
//! and inline editing.
//!
//! ## Quick start
//!
//! ```rust,no_run
//! use rat_spreadsheet::{Spreadsheet, SpreadsheetState};
//! use ratatui::Frame;
//! use ratatui::layout::Rect;
//!
//! let mut state = SpreadsheetState::from_zero_based_u64(10, 20).expect("test dimensions");
//! // ... set cell values, handle input ...
//! ```
//!
//! ## Architecture
//!
//! The crate separates the widget (`Spreadsheet`) from state (`SpreadsheetState`),
//! following ratatui's `StatefulWidget` pattern. The application owns the state and
//! passes the widget as a temporary for rendering.
//!
//! ## Modules
//!
//! - `cell` - Cell addressing, value types, and grid storage
//! - `formula` - Expression parsing, evaluation, and dependency tracking
//! - `nav` - Cursor movement, scrolling, and selection
//! - `render` - Widget and state definitions, rendering logic
//! - `event` - Unified action handling, copy/paste, edit lifecycle

#[path = "spreadsheet/coordinate.rs"]
pub mod address;
#[path = "spreadsheet/model.rs"]
mod spreadsheet_model;
pub mod cell {
    pub use crate::address::{CellAddr, CellRange};
    pub use crate::spreadsheet_model::{CellError, CellValue, Grid};
}
pub mod editor;
pub mod edit_state {
    pub use super::editor::EditState;
}
pub mod event;
pub mod formula;
pub mod interaction;
pub mod nav;
pub mod render;
pub mod semantics;

// Re-export primary types at crate root for convenience
pub use address::{A1ParseError, ColumnCount, ColumnIndex, CoordinateError, RowCount, RowIndex};
pub use cell::{CellAddr, CellError, CellRange, CellValue, Grid};
pub use editor::EditState;
pub use event::{Action, Clipboard, handle_action};
pub use formula::{DependencyGraph, Expr, FunctionRegistry, Op};
pub use formula::{evaluate, evaluate_with_registry};
pub use interaction::{
    ClipboardReadResult, DomainProposalKind, DomainProposalResult, DomainRejection, DomainRevision,
    DraftMessage, EditDraft, EditSource, PendingKind, PendingOperation, ProposalId,
    SpreadsheetDiagnostic, SpreadsheetDisposition, SpreadsheetDomainFacts,
    SpreadsheetDomainProposal, SpreadsheetEligibleAction, SpreadsheetIntent,
    SpreadsheetInteraction, SpreadsheetInteractionPolicy, SpreadsheetInteractionProjection,
    SpreadsheetInvalidation, SpreadsheetMessage, SpreadsheetMessageKind, SpreadsheetMove,
    SpreadsheetTransition, project_interaction, update_interaction,
};

/// Parse a formula expression.
pub fn parse_formula(input: &str) -> Result<formula::Expr, CellError> {
    formula::parse(input)
}
pub use nav::{CursorState, ScrollState, Selection};
pub use render::{
    Spreadsheet, SpreadsheetHitTarget, SpreadsheetRendererState, SpreadsheetState, SpreadsheetStyle,
};
pub use semantics::project_spreadsheet_semantics;

#[cfg(feature = "org-compat")]
pub mod org_table;

#[cfg(test)]
mod tests {
    #[test]
    fn legacy_module_alias_constructs_handle() {
        let edit = crate::edit_state::EditState::new();

        assert!(!edit.editing);
    }
}
