//! Iced desktop shell for the Rats Workbench.
//!
//! Iced owns platform events, window measurement, tasks, and painting. The
//! Workbench model, projections, bindings, and receipts are shared.

#![deny(missing_docs)]

pub mod app;
pub mod surface;
pub mod view;

pub use app::{Message, WorkbenchIced};
