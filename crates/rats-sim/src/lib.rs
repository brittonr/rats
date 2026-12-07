//! Deterministic simulation, interaction replay, and trace shrinking for pure reducers.
//!
//! The crate owns scheduling, choice recording, effect lifecycle, invariant
//! evaluation, shrinking, and fixture replay. Applications supply their own
//! model, messages, effects, observations, and invariants as values; the crate
//! defines no application runtime trait.
//!
//! [`deterministic_simulation`] keeps the provider-neutral control and probe
//! contracts that predate the scheduler. [`interaction_replay`] executes
//! renderer-neutral logical scripts against model-specific replay targets.
//! [`harness`] adds the seeded scheduler, generation-tagged effect ledger,
//! per-transition invariants, shrinking, and versioned replay fixtures.
//!
//! The crate depends only on `ratcore` and `blake3`; it contains no renderer,
//! terminal, browser, Iced, Android, filesystem, thread, or ambient clock
//! integration.

#![deny(missing_docs)]
#![deny(clippy::all)]
#![deny(clippy::pedantic)]
#![deny(clippy::undocumented_unsafe_blocks)]
#![allow(clippy::module_name_repetitions)]

pub(crate) use ratcore::action_registry;
pub(crate) use ratcore::command_palette;
pub(crate) use ratcore::headless_components as shared_behavior;
pub(crate) use ratcore::leaderkey;
pub(crate) use ratcore::terminal_ide_kit;

#[path = "simulation/core.rs"]
mod simcore;
/// Provider-neutral deterministic-simulation controls, probes, state, and oracles.
pub mod deterministic_simulation {
    pub use crate::simcore::*;
}

#[path = "evidence/core.rs"]
pub mod interaction_replay;
/// Target-independent replay generated views.
pub mod generated_views;

pub mod harness;
