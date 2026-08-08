//! Bounded headless test support for typed Rats application transitions.
//!
//! Applications implement [`ApplicationAdapter`] and retain ownership of
//! state, effects, diagnostics, rendering, and private fields. The driver reads
//! no terminal, browser, clock, filesystem, process, network, environment, or
//! executor.

mod driver;
mod model;
mod snapshot;

pub use driver::{ApplicationAdapter, Driver, DriverError, FailureReport, WaitError};
pub use model::{DriverInput, Fact, FactClass, FactId, FactValue, LogicalInput, StepObservation};
pub use snapshot::{Snapshot, SnapshotError, SnapshotRole, SnapshotSet, diff_snapshot_lines};

#[cfg(test)]
mod tests;
