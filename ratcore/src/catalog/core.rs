//! Renderer-neutral showcase fixture schema and validation.
//!
//! Fixtures describe component examples without embedding ratatui or web code.
//! Renderer-specific showcases can project the same fixture data into their own
//! presentation shells and report unsupported capabilities explicitly.

const SUPPORTED_FAMILIES: &[&str] = &[
    "action-registry",
    "chrome",
    "dialog",
    "fixture",
    "knowledge",
    "theme",
    "tree",
    "vault",
];

mod web;
pub use web::*;
mod metrics;
mod showcase;
pub use showcase::{
    FixtureParitySummary, FixtureParitySummaryCell, FixtureParitySummaryRow,
    build_fixture_parity_summary, build_fixture_parity_summary_with_policy,
    built_in_arlan_vault_fixtures, built_in_arlan_vault_parity_rows, built_in_fixture_parity_rows,
    built_in_fixture_parity_summary, built_in_fixtures, built_in_knowledge_workspace,
};
mod validation;
pub use validation::{
    fixtures_for_renderer, validate_fixture_parity_baseline,
    validate_fixture_parity_baseline_with_policy, validate_showcase_fixtures,
    validate_showcase_fixtures_with_policy,
};

mod model;
pub use model::*;
mod cases;
pub use cases::*;

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
