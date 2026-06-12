//! Pure logic building blocks shared across Rat frontends.

#![deny(missing_docs)]
#![deny(clippy::all)]
#![deny(clippy::pedantic)]
#![deny(clippy::undocumented_unsafe_blocks)]
#![allow(clippy::module_name_repetitions)]

#[path = "action/registry.rs"]
pub mod action_registry;
#[path = "adapter/core.rs"]
mod adapter_core;
#[path = "calendar/date.rs"]
pub mod caldate;
pub mod docking;
pub mod focus;
#[path = "search/fuzzy.rs"]
pub mod fuzzy;
#[path = "generated/theme/tokens.rs"]
pub mod generated_theme_tokens;
pub mod inline;
#[path = "interaction/replay.rs"]
pub mod interaction_replay;
/// Renderer-neutral knowledge workflow adapter core.
pub mod knowledge_kit {
    pub use crate::adapter_core::*;
}
pub mod leaderkey;
pub mod query;
#[path = "shell/model.rs"]
mod shell_model;
#[path = "showcase/fixtures.rs"]
pub mod showcase_fixtures;
#[path = "snapshot/docs.rs"]
pub mod snapshot_docs;
/// Renderer-neutral terminal IDE shell model.
pub mod terminal_ide_kit {
    pub use crate::shell_model::*;
}
#[path = "theme/tokens.rs"]
pub mod theme_tokens;
#[path = "hierarchy/tree.rs"]
pub mod tree;
pub mod viewport;
