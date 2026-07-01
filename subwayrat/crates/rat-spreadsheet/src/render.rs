//! Rendering: widget, state, and StatefulWidget implementation.
//!
//! Contains the primary types for using the spreadsheet:
//! - [`Spreadsheet`] - the ratatui widget (implements `StatefulWidget`)
//! - [`SpreadsheetState`] - all mutable state (grid, cursor, edit, scroll, formulas)
//! - [`SpreadsheetStyle`] - visual styling configuration

mod chrome;
mod core;
mod grid;
mod headers;
mod model;
mod theme;
mod widget;

pub use chrome::{
    Diagnostic, DiagnosticCode, HeaderAffordance, HeaderAffordanceKind, HeaderGeometry, Mode,
    Projection, ProjectionRequest, SelectionStatusSummary,
};
pub use model::SpreadsheetState;
pub use theme::SpreadsheetStyle;
pub use widget::Spreadsheet;

/// Project renderer-neutral spreadsheet chrome state.
#[must_use]
pub fn project_chrome(state: &SpreadsheetState, request: ProjectionRequest) -> Projection {
    chrome::project(state, request)
}

#[cfg(test)]
#[path = "render/tests/chrome.rs"]
mod chrometests;
#[cfg(test)]
mod tests;
