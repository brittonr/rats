//! Helix-style leader key popup menu for ratatui applications.
//!
//! The state machine, builder, and types live in `ratcore::leaderkey`
//! (shared with the Dioxus web frontend). This crate provides:
//! - logical `MenuInput`/`LogicalKeystroke` reduction
//! - ratatui rendering
//!
//! Physical terminal or browser events are converted by their owning adapters;
//! this reusable crate has no Crossterm input dependency.
//!
//! # Example
//!
//! ```rust
//! use rat_leaderkey::*;
//!
//! #[derive(Debug, Clone, PartialEq, Eq)]
//! enum MyAction { Save, Quit }
//!
//! struct Builtins;
//! impl MenuContributor<MyAction> for Builtins {
//!     fn menu_items(&self) -> Vec<MenuContribution<MyAction>> {
//!         vec![
//!             MenuContribution {
//!                 key: 's',
//!                 label: "save".into(),
//!                 action: LeaderAction::Action(MyAction::Save),
//!                 placement: MenuPlacement::Root,
//!                 priority: PRIORITY_BUILTIN,
//!                 source: "builtin".into(),
//!             },
//!             MenuContribution {
//!                 key: 'q',
//!                 label: "quit".into(),
//!                 action: LeaderAction::Action(MyAction::Quit),
//!                 placement: MenuPlacement::Root,
//!                 priority: PRIORITY_BUILTIN,
//!                 source: "builtin".into(),
//!             },
//!         ]
//!     }
//! }
//!
//! let hidden = std::collections::HashSet::new();
//! let (mut menu, conflicts) = build(&[&Builtins], &hidden);
//! assert!(conflicts.is_empty());
//! menu.open();
//! ```

mod builder;
mod catalog;
mod registry;
mod render;
mod state;
mod types;

pub use builder::{BuildResult, build, build_from_items};
pub use catalog::{CatalogLeader, CatalogLeaderError, CatalogLeaderMenu, CatalogLeaderOutcome};
pub use registry::*;
pub use render::render_core_menu;
pub use state::{LeaderMenu, menu_input_from_stroke};
pub use types::*;
