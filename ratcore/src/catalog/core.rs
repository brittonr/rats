//! Renderer-neutral showcase fixture schema and built-in fixture data.
//!
//! Fixtures describe component examples without embedding ratatui or web code.
//! Renderer-specific showcases can project the same fixture data into their own
//! presentation shells and report unsupported capabilities explicitly.

mod web;
pub use web::*;
mod showcase;
pub use showcase::{
    built_in_arlan_vault_fixtures, built_in_arlan_vault_parity_rows, built_in_fixture_parity_rows,
    built_in_fixtures, built_in_knowledge_workspace,
};

mod model;
pub use model::*;
