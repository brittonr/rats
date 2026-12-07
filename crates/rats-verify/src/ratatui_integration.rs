//! `Ratatui` API-family coverage inventory and feature-policy validation.

#[path = "ratatui/coverage.rs"]
mod coverage;
#[path = "ratatui/rules/core.rs"]
mod rules;

pub use coverage::*;
pub use rules::*;
