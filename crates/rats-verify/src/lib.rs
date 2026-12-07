//! Internal workspace-governance policy for the Rats repository.
//!
//! This crate owns repository inventories, renderer policies, generated-view
//! models, and boundary rules. It is never published and must not become a
//! dependency of a reusable public library.

#![deny(missing_docs)]
#![deny(clippy::all)]

pub mod hygiene;
/// Target-independent semantic and replay generated views.
pub mod generated_views;

/// Host-family, exact-target, capability, effect, ownership, and evidence policy.
pub mod host_portability;

pub(crate) use ratcore::action_registry;
pub(crate) use ratcore::command_palette;
pub(crate) use ratcore::headless_components as shared_behavior;
pub(crate) use ratcore::leaderkey;
pub(crate) use ratcore::terminal_ide_kit;

/// Renderer-neutral interaction replay scripts, targets, and evidence bundles.
pub mod interaction_replay;

pub mod ratatui_integration;

/// Snapshot manifest validation and generated component documentation helpers.
pub mod snapshot_docs;
