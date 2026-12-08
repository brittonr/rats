//! Internal workspace-governance policy for the Rats repository.
//!
//! This crate owns repository inventories, renderer policies, generated-view
//! models, and boundary rules. It is never published and must not become a
//! dependency of a reusable public library.

#![deny(missing_docs)]
#![deny(clippy::all)]

/// Typed application-runtime and command-model dependency boundaries.
pub mod application_runtime;
/// Owner-relative downstream application-authority contract.
pub mod downstream_authority;
/// Target-independent semantic and replay generated views.
pub mod generated_views;
/// Package maturity and publication graduation policy.
pub mod graduation;
pub mod hygiene;
/// Ratcore crates.io readiness: package contents, semver baseline, targets,
/// and the owner publication decision.
pub mod publication;
/// README quickstart extraction and command-shape checks.
pub mod readme;

/// Host-family, exact-target, capability, effect, ownership, and evidence policy.
pub mod host_portability;

/// Registered evidence roles and fail-closed grade admission.
pub mod evidence;

/// Workbench per-surface runtime evidence admission.
pub mod workbench_evidence;

pub(crate) use ratcore::action_registry;
pub(crate) use ratcore::command_palette;
pub(crate) use ratcore::headless_components as shared_behavior;
pub(crate) use ratcore::leaderkey;
pub(crate) use ratcore::showcase_renderers as targeting_core;
pub(crate) use ratcore::terminal_ide_kit;

#[path = "showcase_fixtures/core.rs"]
mod showcase_fixture_core;

/// Workspace-governance validation, parity summaries, and edge-case policy for
/// the public showcase fixture catalog.
pub mod showcase_fixtures {
    pub use crate::showcase_fixture_core::*;
}

#[path = "renderer/capabilities.rs"]
mod capability_core;
#[path = "renderer/parity.rs"]
mod parity_core;

/// Cross-renderer feature parity matrix validation.
pub mod renderer_parity {
    pub use crate::capability_core::*;
    pub use crate::parity_core::*;
}

// Ratcore retains the renderer identity, registry, scope, and validation
// vocabulary because the public fixture schema exposes those values to
// `public-library` consumers. Governance code reads the same vocabulary
// through this private path; Rats Verify exposes no public alias.
pub(crate) use ratcore::showcase_renderers as renderer_target_policy;

/// Renderer-neutral interaction replay scripts, targets, and evidence bundles.
pub mod interaction_replay;

pub mod ratatui_integration;

/// Snapshot manifest validation and generated component documentation helpers.
pub mod snapshot_docs;
