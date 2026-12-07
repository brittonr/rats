//! Subwayrat terminal shell for the Rats Workbench.
//!
//! The shell owns Crossterm normalization, the terminal lifecycle, effect
//! execution, and Ratatui painting. The Workbench model, projections,
//! bindings, and receipts come from `rats-workbench`.

#![deny(missing_docs)]

pub mod app;
pub mod view;

#[cfg(not(target_arch = "wasm32"))]
pub mod smoke;
#[cfg(not(target_arch = "wasm32"))]
pub mod surface;

#[cfg(target_arch = "wasm32")]
pub mod web;

pub use app::{Shell, ShellMessage, ShellUpdate};
