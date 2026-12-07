//! Workspace-governance policy for shared showcase fixtures.
//!
//! The public fixture schema and built-in fixture data live in
//! `ratcore::showcase_fixtures`. This module owns fixture validation, parity
//! summaries, and the showcase edge-case catalog.

pub use ratcore::showcase_fixtures::*;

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

mod metrics;
mod validation;
pub use validation::{
    fixtures_for_renderer, validate_fixture_parity_baseline,
    validate_fixture_parity_baseline_with_policy, validate_showcase_fixtures,
    validate_showcase_fixtures_with_policy,
};

mod summary;
pub use summary::{
    FixtureParitySummary, FixtureParitySummaryCell, FixtureParitySummaryRow,
    build_fixture_parity_summary, build_fixture_parity_summary_with_policy,
    built_in_fixture_parity_summary,
};

mod cases;
pub use cases::*;

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

#[cfg(test)]
#[path = "invariant_tests.rs"]
mod invariant_tests;
