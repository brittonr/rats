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
    Diagnostic, DiagnosticCode, HeaderAffordance, HeaderAffordanceKind, HeaderCommand,
    HeaderCommandIntent, HeaderCommandProjection, HeaderCommandRequest, HeaderGeometry,
    HeaderTarget, Mode, Projection, ProjectionRequest, SelectionStatusSummary,
};
pub use model::{SpreadsheetHitTarget, SpreadsheetRendererState, SpreadsheetState};
pub use theme::SpreadsheetStyle;
pub use widget::Spreadsheet;

/// Project renderer-neutral spreadsheet chrome state.
#[must_use]
pub fn project_chrome(state: &SpreadsheetState, request: ProjectionRequest) -> Projection {
    chrome::project(state, request)
}

/// Project a row/column header command intent without mutating spreadsheet data.
#[must_use]
pub fn project_header_command(
    state: &SpreadsheetState,
    request: HeaderCommandRequest,
) -> HeaderCommandProjection {
    chrome::project_header_command(state, request)
}

#[cfg(test)]
#[path = "render/tests/chrome.rs"]
mod chrometests;
#[cfg(test)]
#[path = "render/tests/header/commands.rs"]
mod commandtests;
#[cfg(test)]
mod tests;
