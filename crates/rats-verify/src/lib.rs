//! Internal workspace-governance policy for the Rats repository.
//!
//! This crate owns repository inventories, renderer policies, generated-view
//! models, and boundary rules. It is never published and must not become a
//! dependency of a reusable public library.

#![deny(missing_docs)]
#![deny(clippy::all)]

pub mod hygiene;
/// Target-independent semantic generated views.
pub mod generated_views;

pub mod ratatui_integration;

/// Snapshot manifest validation and generated component documentation helpers.
pub mod snapshot_docs;
