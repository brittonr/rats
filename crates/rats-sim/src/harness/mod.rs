//! Seeded deterministic simulation, effect lifecycle, invariants, and shrinking.
//!
//! A consumer builds a [`SimSubject`] value holding its model, update function,
//! effect and lifecycle-fact adapters, observation function, and named
//! invariants. [`Harness`] schedules everything else from a seed and records the
//! decisions as a [`Choice`] sequence. Replaying that sequence without a seed
//! reproduces the trace byte for byte; [`shrink`] reduces a failing sequence
//! under an explicit budget and emits a versioned [`Fixture`].

mod fixture;
mod ledger;
mod model;
mod scheduler;

#[cfg(test)]
mod tests;

pub use fixture::{
    FIXTURE_SCHEMA_VERSION, Fixture, FixtureError, ShrinkBudget, ShrinkError, ShrinkOutcome, shrink,
};
pub use ledger::Supersession;
pub use model::{
    Choice, EffectDelivery, EffectOutcome, Invariant, InvariantId, Observation, Resolution,
    Scenario, Scheduled, SimSubject, SubjectError, SubjectIdentity, Transition,
    TransitionDisposition,
};
pub use scheduler::{
    ChoiceRejection, Harness, InvariantViolation, Perturbation, PerturbationOutcome, RunReport,
    StepRecord, StopReason,
};
