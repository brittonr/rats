//! Tree view component for Dioxus with expand/collapse, keyboard navigation,
//! and guide lines.
//!
//! # Usage
//!
//! ```rust,ignore
//! use met_tree::{Tree, TreeItem};
//! use std::collections::BTreeSet;
//!
//! let items = vec![
//!     TreeItem::new("0", "Documents"),
//!     TreeItem::new("1", "Photos").parent("0"),
//!     TreeItem::new("2", "Vacation").parent("1"),
//!     TreeItem::new("3", "Work").parent("0"),
//!     TreeItem::new("4", "Music"),
//! ];
//! let mut expanded = use_signal(BTreeSet::<String>::new);
//!
//! rsx! {
//!     Tree {
//!         items,
//!         expanded: expanded(),
//!         on_toggle: move |next| expanded.set(next),
//!         on_select: move |id: String| log::info!("selected {id}"),
//!     }
//! }
//! ```

pub mod model;
pub mod mounted_tree;
pub mod tree;
pub mod virtualization;

pub use model::TreeItem;
pub use mounted_tree::BrowserMountedTreeFixture;
pub use tree::Tree;
