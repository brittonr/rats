//! Pure logic building blocks shared across Rat frontends.

#![deny(missing_docs)]
#![deny(clippy::all)]
#![deny(clippy::pedantic)]
#![deny(clippy::undocumented_unsafe_blocks)]
#![allow(clippy::module_name_repetitions)]

pub mod action_registry;
pub mod caldate;
pub mod docking;
pub mod focus;
pub mod fuzzy;
pub mod generated_theme_tokens;
pub mod inline;
pub mod interaction_replay;
pub mod knowledge_kit;
pub mod leaderkey;
pub mod query;
pub mod showcase_fixtures;
pub mod snapshot_docs;
pub mod terminal_ide_kit;
pub mod theme_tokens;
pub mod tree;
pub mod viewport;
