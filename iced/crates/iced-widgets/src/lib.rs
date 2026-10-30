//! Iced adapters for the shared Ratcore contracts.
//!
//! This is the reusable Iced library. It owns the checked theme projection,
//! the native-event normalization, and the headless offscreen renderer. Ratcore
//! remains the authority for shared models, reducers, projections, semantics,
//! theme source data, and pointer routes. Iced elements, tasks, subscriptions,
//! windows, and executors stay in the application that embeds this library.

pub mod headless;
pub mod input;
pub mod tabs;
pub mod theme;
