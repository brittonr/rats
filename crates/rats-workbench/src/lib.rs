//! Renderer-free Workbench application model for the Rats multi-surface demo.
//!
//! One [`AppModel`] drives the terminal, native Iced, Meteorite DOM, and portal
//! surfaces. The crate depends on `ratcore` only: no renderer, async runtime,
//! filesystem, network, clock, or platform crate is allowed here.
//!
//! ```
//! use rats_workbench::model::{apply_input, AppModel};
//! use rats_workbench::message::{SurfaceInput, SurfaceKey, SurfaceKeyCode};
//!
//! let mut model = AppModel::new();
//! let transition = apply_input(
//!     &mut model,
//!     SurfaceInput::Key(SurfaceKey::plain(SurfaceKeyCode::Down)),
//! );
//! assert!(transition.accepted);
//! assert_eq!(model.table().viewport.cursor(), 1);
//! ```

#![deny(missing_docs)]

pub mod bindings;
pub mod dataset;
pub mod fixture;
pub mod history;
pub mod message;
pub mod model;
pub mod projection;
pub mod receipt;

pub use dataset::{Record, RecordId, RecordStatus, WorkbenchDataset};
pub use fixture::{
    encoded_fixture_inputs, fixture_inputs, observation, reference_observation, reference_receipt,
    reference_trace, rendered_row_ids, run_fixture, run_trace, step_observation, TRACE_SUBJECT,
    TRACE_VERSION,
};
pub use history::{HistoryError, Session, SessionMode};
pub use message::{
    Diagnostic, DiagnosticCode, Effect, EffectOutcome, SurfaceInput, SurfaceKey, SurfaceKeyCode,
    Transition,
};
pub use model::{
    AppMessage, AppModel, DockOrientation, PanelFocus, Subscription, ThemeId, apply_input,
    subscriptions, update,
};
pub use projection::{WorkbenchView, project};
pub use receipt::{SurfaceReceipt, compare_receipts};

/// Crate identity used by receipts and docs.
pub const WORKBENCH_CRATE: &str = "rats-workbench";

#[cfg(test)]
mod tests;
