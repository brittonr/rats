//! Pure logic building blocks shared across Rat frontends.

#![deny(missing_docs)]
#![deny(clippy::all)]
#![deny(clippy::pedantic)]
#![deny(clippy::undocumented_unsafe_blocks)]
#![allow(clippy::module_name_repetitions)]

#[path = "action/registry.rs"]
mod nexus_core;
/// Renderer-neutral action registry and projection helpers.
pub mod action_registry {
    pub use crate::nexus_core::*;
}
#[path = "adapter/core.rs"]
mod adapter_core;
#[path = "arrange/core.rs"]
mod arrange_core;
#[path = "attention/core.rs"]
mod attention_core;
#[path = "calendar/date.rs"]
pub mod caldate;
/// Renderer-neutral docking and panel layout core.
pub mod docking {
    pub use crate::arrange_core::*;
}
/// Renderer-neutral focus graph and accessibility metadata.
pub mod focus {
    pub use crate::attention_core::*;
}
#[path = "search/core.rs"]
mod search_core;
/// Framework-neutral fuzzy scoring helpers.
pub mod fuzzy {
    pub use crate::search_core::*;
}
#[path = "evidence/core.rs"]
mod evidence_core;
#[path = "generated/theme/tokens.rs"]
pub mod generated_theme_tokens;
pub mod inline;
/// Renderer-neutral interaction replay scripts and deterministic runner.
pub mod interaction_replay {
    pub use crate::evidence_core::*;
}
/// Renderer-neutral knowledge workflow adapter core.
pub mod knowledge_kit {
    pub use crate::adapter_core::*;
}
#[path = "filter/core.rs"]
mod filter_core;
pub mod leaderkey;
/// Query schemas, predicates, facets, and evaluation helpers.
pub mod query {
    pub use crate::filter_core::*;
}
#[path = "catalog/core.rs"]
mod catalog_core;
#[path = "surface/core.rs"]
mod surface_core;
#[path = "workspace_shell/core.rs"]
mod workspace_shell_core;
/// Showcase fixture validation and renderer coverage models.
pub mod showcase_fixtures {
    pub use crate::catalog_core::*;
}
#[path = "manual/core.rs"]
mod manual_core;
/// Snapshot manifest validation and generated component documentation helpers.
pub mod snapshot_docs {
    pub use crate::manual_core::*;
}
/// Renderer-neutral terminal IDE and workspace shell models.
pub mod terminal_ide_kit {
    pub use crate::surface_core::*;
    pub use crate::workspace_shell_core::*;
}
#[path = "renderer/parity.rs"]
mod parity_core;
/// Cross-renderer feature parity matrix validation.
pub mod renderer_parity {
    pub use crate::parity_core::*;
}
#[path = "palette/core.rs"]
mod palette_core;
/// Theme token validation and CSS export helpers.
pub mod theme_tokens {
    pub use crate::palette_core::*;
}
#[path = "hierarchy/core.rs"]
mod hierarchy_core;
/// Tree flattening and visibility helpers.
pub mod tree {
    pub use crate::hierarchy_core::*;
}
#[path = "window/core.rs"]
mod window_core;
/// Renderer-neutral viewport, cursor, and selection logic.
pub mod viewport {
    pub use crate::window_core::*;
}
#[cfg(test)]
mod invariant {
    mod tests;
}
