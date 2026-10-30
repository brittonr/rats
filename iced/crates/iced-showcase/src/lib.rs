//! Iced application shell and evidence harness.
//!
//! The reusable theme projection and input normalization live in
//! `iced-widgets`. This package owns the native runtime, tasks, windows,
//! redraw scheduling, fixture coverage, replay artifacts, and checked evidence.
//! Ratcore remains the authority for shared fixtures, pointer routes, theme
//! source data, and workspace-shell replay transitions.

pub mod evidence;
pub mod fixtures;
pub mod replay;
pub mod runtime;
pub mod smoke;
pub mod views;
pub mod visual;

/// Iced release pinned by the dependency audit.
pub const ICED_VERSION: &str = "0.14.0";
/// Iced features the dependency audit enables, sorted. The workspace manifest, the boundary
/// rail, and the compile receipt must all list exactly these, and a test compares them.
pub const ICED_FEATURES: [&str; 5] = ["advanced", "fira-sans", "thread-pool", "tiny-skia", "x11"];
/// Selected renderer and window backend description.
pub const ICED_BACKEND: &str = "tiny-skia+x11+winit";
/// First evidenced native target platform.
pub const ICED_PLATFORM: &str = "linux";
/// Build target triple supplied by Cargo.
pub const TARGET_TRIPLE: &str = env!("ICED_SHOWCASE_TARGET_TRIPLE");
