//! Iced adapters for the shared Ratcore contracts.
//!
//! This is the reusable Iced library. It owns the checked theme projection,
//! the native-event normalization, and the headless offscreen renderer. Ratcore
//! remains the authority for shared models, reducers, projections, semantics,
//! theme source data, and pointer routes. Iced elements, tasks, subscriptions,
//! windows, and executors stay in the application that embeds this library.

pub mod badge;
pub mod breadcrumb_ribbon;
pub mod command_palette;
pub mod date_picker;
pub mod dialog;
pub mod headless;
pub mod input;
pub mod listbox;
mod look;
pub mod menu;
pub mod mounted_family;
pub mod popover;
pub mod posture;
pub mod reading_theme;
pub mod scrubber;
pub mod semantics;
pub mod snapshot;
pub mod tabs;
pub mod theme;
pub mod time_input;
pub mod timeline_strip;
pub mod tree;
pub mod virtualized_table;
