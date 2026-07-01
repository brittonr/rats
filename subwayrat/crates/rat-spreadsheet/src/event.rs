//! Event handling: unified action dispatch, edit lifecycle, copy/paste.
//!
//! The [`Action`] enum represents all input actions the spreadsheet can handle.
//! Call [`handle_action`] to process an action and update the [`SpreadsheetState`].
//! The [`Clipboard`] holds copied cell data for paste operations.
//!
//! [`SpreadsheetState`]: crate::render::SpreadsheetState

#[path = "event/core.rs"]
mod core;
#[path = "event/formula/bar.rs"]
mod formula;
#[path = "event/graph.rs"]
mod graph;
#[path = "event/transfer.rs"]
mod transfer;
#[path = "event/types.rs"]
mod types;

pub use self::core::handle_action;
pub use self::types::{Action, Clipboard};

#[cfg(test)]
#[path = "event/tests/mod.rs"]
mod tests;
