//! Experimental Iced-native adapter and evidence pilot.
//!
//! Framework values, native events, tasks, windows, and rendering remain in
//! this package. Ratcore remains the authority for shared fixtures, pointer
//! routes, theme source data, and workspace-shell replay transitions.

pub mod evidence;
pub mod fixtures;
pub mod input;
pub mod replay;
pub mod runtime;
pub mod smoke;
pub mod theme;

/// Iced release pinned by the pilot dependency audit.
pub const ICED_VERSION: &str = "0.14.0";
/// Selected renderer and window backend description.
pub const ICED_BACKEND: &str = "tiny-skia+x11+winit";
/// First evidenced native target platform.
pub const ICED_PLATFORM: &str = "linux";
/// Build target triple supplied by Cargo.
pub const TARGET_TRIPLE: &str = env!("ICED_SHOWCASE_TARGET_TRIPLE");
