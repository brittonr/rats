//! Generation-guarded asynchronous task slots.
//!
//! A shell starts bounded work by key, receives a generation-carrying ticket,
//! and presents that ticket when the executor reports a completion. A ticket
//! from a superseded or cancelled generation is a typed stale outcome: it never
//! completes the current work and never removes the current owner. Executors,
//! scheduling, persistence, and effects stay in the application shell.

use std::collections::BTreeMap;
use std::fmt;

/// Longest accepted work identity.
pub const MAX_WORK_ID_BYTES: usize = 96;
/// Greatest number of simultaneously active work identities.
pub const MAX_ACTIVE_WORK: usize = 64;

/// Stable work identity.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WorkId(String);

impl WorkId {
    /// Validates and creates a work identity.
    ///
    /// # Errors
    ///
    /// Returns [`WorkIdError::Empty`], [`WorkIdError::TooLong`], or
    /// [`WorkIdError::Whitespace`] for an unusable identity.
    pub fn try_new(value: impl Into<String>) -> Result<Self, WorkIdError> {
        let value = value.into();
        if value.trim().is_empty() {
            return Err(WorkIdError::Empty);
        }
        if value.len() > MAX_WORK_ID_BYTES {
            return Err(WorkIdError::TooLong);
        }
        if value.trim() != value || value.chars().any(char::is_whitespace) {
            return Err(WorkIdError::Whitespace);
        }
        Ok(Self(value))
    }

    /// Returns the stable textual representation.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Work identity validation failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkIdError {
    /// The identity is empty or only whitespace.
    Empty,
    /// The identity exceeds [`MAX_WORK_ID_BYTES`].
    TooLong,
    /// The identity contains whitespace or surrounding spaces.
    Whitespace,
}

impl fmt::Display for WorkIdError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Empty => "work identity is empty",
            Self::TooLong => "work identity is too long",
            Self::Whitespace => "work identity contains whitespace",
        })
    }
}

impl std::error::Error for WorkIdError {}

/// Kind of bounded work a slot owns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkClass {
    /// One-shot application effect.
    Effect,
    /// Long-lived subscription source.
    Subscription,
}

/// Request to start one work identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkRequest {
    /// Stable work identity.
    pub id: WorkId,
    /// Kind of work.
    pub class: WorkClass,
}

/// Failure reported by an executor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureCode {
    /// The effect or subscription failed while executing.
    Execution,
}

/// Monotonic generation attached to one issued slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaskGeneration(u64);

impl TaskGeneration {
    /// The first generation issued by a fresh registry or slot.
    pub const FIRST: Self = Self(1);

    /// Returns the wire-visible numeric value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    /// Rebuilds a generation from a positive wire value.
    #[must_use]
    pub const fn from_wire(value: u64) -> Option<Self> {
        if value == 0 { None } else { Some(Self(value)) }
    }
}

/// Ticket proving one caller owns one issued generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkTicket {
    /// Stable work identity.
    pub id: WorkId,
    /// Kind observed when the slot was issued.
    pub class: WorkClass,
    /// Generation of this issue.
    pub generation: TaskGeneration,
}

impl WorkTicket {
    /// Returns the ticket identity.
    #[must_use]
    pub fn id(&self) -> &WorkId {
        &self.id
    }
}

/// Typed outcome delivered to the application for one accepted completion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkOutcome {
    /// The current generation completed.
    Completed {
        /// Work identity.
        id: WorkId,
    },
    /// The current generation failed.
    Failed {
        /// Work identity.
        id: WorkId,
        /// Failure code.
        code: FailureCode,
    },
    /// The current generation was cancelled.
    Cancelled {
        /// Work identity.
        id: WorkId,
    },
    /// A new generation replaced the previous one for the same identity.
    Replaced {
        /// Work identity.
        id: WorkId,
        /// Class that was replaced.
        previous_class: WorkClass,
    },
    /// A subscription source closed.
    SourceClosed {
        /// Work identity.
        id: WorkId,
    },
}

impl WorkOutcome {
    /// Returns the identity this outcome belongs to.
    #[must_use]
    pub fn id(&self) -> &WorkId {
        match self {
            Self::Completed { id }
            | Self::Failed { id, .. }
            | Self::Cancelled { id }
            | Self::Replaced { id, .. }
            | Self::SourceClosed { id } => id,
        }
    }
}

/// Result of one start request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartOutcome {
    /// Ticket for the newly issued generation.
    pub ticket: WorkTicket,
    /// Replacement outcome for the superseded generation, when present.
    pub replaced: Option<WorkOutcome>,
}

/// Result of presenting a ticket for completion, failure, cancellation, or
/// source closure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Completion {
    /// The presented generation was current and produced this outcome.
    Accepted(WorkOutcome),
    /// The presented generation was superseded or cancelled; the current owner
    /// is untouched.
    Stale {
        /// Identity presented by the stale ticket.
        id: WorkId,
        /// Superseded generation.
        generation: TaskGeneration,
        /// Current generation for the identity.
        current: TaskGeneration,
    },
}

impl Completion {
    /// Returns true when the completion was stale.
    #[must_use]
    pub const fn is_stale(&self) -> bool {
        matches!(self, Self::Stale { .. })
    }

    /// Returns the accepted outcome, if any.
    #[must_use]
    pub fn accepted(&self) -> Option<&WorkOutcome> {
        match self {
            Self::Accepted(outcome) => Some(outcome),
            Self::Stale { .. } => None,
        }
    }
}

/// Registry failure that is not a stale generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegistryError {
    /// [`MAX_ACTIVE_WORK`] distinct identities are already active.
    Capacity,
    /// The identity has no active generation.
    UnknownWork,
    /// Source closure was reported for a non-subscription identity.
    WrongClass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ActiveWork {
    class: WorkClass,
    generation: TaskGeneration,
}

/// Generation-guarded registry of bounded work identities.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct WorkRegistry {
    active: BTreeMap<WorkId, ActiveWork>,
    next_generation: u64,
}

impl WorkRegistry {
    /// Starts a new generation for `request`.
    ///
    /// Reissuing an active identity supersedes its generation and reports the
    /// previous class. Issuing a new identity at [`MAX_ACTIVE_WORK`] fails with
    /// [`RegistryError::Capacity`].
    ///
    /// # Errors
    ///
    /// Returns [`RegistryError::Capacity`] when a new identity would exceed the
    /// active bound.
    pub fn start(&mut self, request: WorkRequest) -> Result<StartOutcome, RegistryError> {
        let previous = self.active.get(&request.id).copied();
        if previous.is_none() && self.active.len() >= MAX_ACTIVE_WORK {
            return Err(RegistryError::Capacity);
        }
        self.next_generation = self.next_generation.saturating_add(1).max(1);
        let generation = TaskGeneration(self.next_generation);
        self.active.insert(
            request.id.clone(),
            ActiveWork {
                class: request.class,
                generation,
            },
        );
        let ticket = WorkTicket {
            id: request.id.clone(),
            class: request.class,
            generation,
        };
        Ok(StartOutcome {
            ticket,
            replaced: previous.map(|previous| WorkOutcome::Replaced {
                id: request.id,
                previous_class: previous.class,
            }),
        })
    }

    /// Completes the generation named by `ticket`.
    ///
    /// # Errors
    ///
    /// Returns [`RegistryError::UnknownWork`] when the identity has no active
    /// generation.
    pub fn complete(&mut self, ticket: &WorkTicket) -> Result<Completion, RegistryError> {
        self.finish(ticket, |id| WorkOutcome::Completed { id })
    }

    /// Fails the generation named by `ticket`.
    ///
    /// # Errors
    ///
    /// Returns [`RegistryError::UnknownWork`] when the identity has no active
    /// generation.
    pub fn fail(
        &mut self,
        ticket: &WorkTicket,
        code: FailureCode,
    ) -> Result<Completion, RegistryError> {
        self.finish(ticket, |id| WorkOutcome::Failed { id, code })
    }

    /// Cancels the generation named by `ticket`.
    ///
    /// # Errors
    ///
    /// Returns [`RegistryError::UnknownWork`] when the identity has no active
    /// generation.
    pub fn cancel(&mut self, ticket: &WorkTicket) -> Result<Completion, RegistryError> {
        self.finish(ticket, |id| WorkOutcome::Cancelled { id })
    }

    /// Reports that the subscription source named by `ticket` closed.
    ///
    /// # Errors
    ///
    /// Returns [`RegistryError::UnknownWork`] when the identity has no active
    /// generation, or [`RegistryError::WrongClass`] when it is not a
    /// subscription. A wrongly classed current generation stays active.
    pub fn source_closed(&mut self, ticket: &WorkTicket) -> Result<Completion, RegistryError> {
        let Some(active) = self.active.get(&ticket.id).copied() else {
            return Err(RegistryError::UnknownWork);
        };
        if active.generation != ticket.generation {
            return Ok(Completion::Stale {
                id: ticket.id.clone(),
                generation: ticket.generation,
                current: active.generation,
            });
        }
        if active.class != WorkClass::Subscription {
            return Err(RegistryError::WrongClass);
        }
        self.active.remove(&ticket.id);
        Ok(Completion::Accepted(WorkOutcome::SourceClosed {
            id: ticket.id.clone(),
        }))
    }

    /// Cancels every active generation in stable identity order.
    #[must_use]
    pub fn cancel_for_quit(&mut self) -> Vec<WorkOutcome> {
        let active = std::mem::take(&mut self.active);
        active
            .into_keys()
            .map(|id| WorkOutcome::Cancelled { id })
            .collect()
    }

    /// Returns the number of active identities.
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.active.len()
    }

    /// Returns true when `id` has an active generation.
    #[must_use]
    pub fn is_active(&self, id: &WorkId) -> bool {
        self.active.contains_key(id)
    }

    /// Returns the current ticket for `id`, if any.
    #[must_use]
    pub fn ticket(&self, id: &WorkId) -> Option<WorkTicket> {
        self.active.get(id).map(|active| WorkTicket {
            id: id.clone(),
            class: active.class,
            generation: active.generation,
        })
    }

    /// Returns the current generation for `id`, if any.
    #[must_use]
    pub fn current_generation(&self, id: &WorkId) -> Option<TaskGeneration> {
        self.active.get(id).map(|active| active.generation)
    }

    /// Returns every active subscription ticket in stable identity order.
    #[must_use]
    pub fn active_subscriptions(&self) -> Vec<WorkTicket> {
        self.active
            .iter()
            .filter(|(_, active)| active.class == WorkClass::Subscription)
            .map(|(id, active)| WorkTicket {
                id: id.clone(),
                class: active.class,
                generation: active.generation,
            })
            .collect()
    }

    fn finish(
        &mut self,
        ticket: &WorkTicket,
        outcome: impl FnOnce(WorkId) -> WorkOutcome,
    ) -> Result<Completion, RegistryError> {
        let Some(active) = self.active.get(&ticket.id).copied() else {
            return Err(RegistryError::UnknownWork);
        };
        if active.generation != ticket.generation {
            return Ok(Completion::Stale {
                id: ticket.id.clone(),
                generation: ticket.generation,
                current: active.generation,
            });
        }
        self.active.remove(&ticket.id);
        Ok(Completion::Accepted(outcome(ticket.id.clone())))
    }
}

/// Result of completing one single-key generation slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotCompletion {
    /// The presented generation was current.
    Accepted {
        /// Accepted generation.
        generation: TaskGeneration,
    },
    /// The presented generation was superseded, cancelled, or never issued.
    Stale {
        /// Presented generation.
        generation: TaskGeneration,
        /// Current generation, if the slot is still active.
        current: Option<TaskGeneration>,
    },
}

impl SlotCompletion {
    /// Returns true when the presented generation was stale.
    #[must_use]
    pub const fn is_stale(self) -> bool {
        matches!(self, Self::Stale { .. })
    }
}

/// One generation-guarded slot for applications that own a single request at a
/// time, such as a seek or a catalog refresh.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GenerationSlot {
    current: Option<TaskGeneration>,
    next: u64,
}

impl GenerationSlot {
    /// Issues a new generation and supersedes the previous one.
    pub fn issue(&mut self) -> TaskGeneration {
        self.next = self.next.saturating_add(1).max(1);
        let generation = TaskGeneration(self.next);
        self.current = Some(generation);
        generation
    }

    /// Returns the current generation, if the slot is active.
    #[must_use]
    pub const fn current(&self) -> Option<TaskGeneration> {
        self.current
    }

    /// Returns true when `generation` is current.
    #[must_use]
    pub fn is_current(&self, generation: TaskGeneration) -> bool {
        self.current == Some(generation)
    }

    /// Completes the slot when `generation` is current.
    pub fn complete(&mut self, generation: TaskGeneration) -> SlotCompletion {
        match self.current {
            Some(current) if current == generation => {
                self.current = None;
                SlotCompletion::Accepted { generation }
            }
            current => SlotCompletion::Stale {
                generation,
                current,
            },
        }
    }

    /// Cancels the current generation and returns it.
    pub fn cancel(&mut self) -> Option<TaskGeneration> {
        self.current.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(value: &str) -> WorkId {
        WorkId::try_new(value).expect("valid work id")
    }

    fn request(value: &str, class: WorkClass) -> WorkRequest {
        WorkRequest {
            id: id(value),
            class,
        }
    }

    #[test]
    fn identifiers_reject_empty_whitespace_and_excessive_values() {
        assert_eq!(WorkId::try_new(""), Err(WorkIdError::Empty));
        assert_eq!(WorkId::try_new("effect bad"), Err(WorkIdError::Whitespace));
        assert_eq!(WorkId::try_new(" effect.bad"), Err(WorkIdError::Whitespace));
        assert_eq!(
            WorkId::try_new("x".repeat(MAX_WORK_ID_BYTES.saturating_add(1))),
            Err(WorkIdError::TooLong)
        );
        assert_eq!(id("effect.export").as_str(), "effect.export");
    }

    #[test]
    fn a_superseded_generation_completes_stale_and_leaves_the_successor() {
        let mut registry = WorkRegistry::default();
        let first = registry
            .start(request("catalog.fetch", WorkClass::Effect))
            .expect("first generation");
        assert_eq!(first.replaced, None);
        let second = registry
            .start(request("catalog.fetch", WorkClass::Effect))
            .expect("second generation");
        assert_eq!(
            second.replaced,
            Some(WorkOutcome::Replaced {
                id: id("catalog.fetch"),
                previous_class: WorkClass::Effect,
            })
        );
        assert!(second.ticket.generation > first.ticket.generation);
        assert_eq!(
            registry.complete(&first.ticket),
            Ok(Completion::Stale {
                id: id("catalog.fetch"),
                generation: first.ticket.generation,
                current: second.ticket.generation,
            })
        );
        assert_eq!(registry.active_count(), 1);
        assert_eq!(
            registry.current_generation(&id("catalog.fetch")),
            Some(second.ticket.generation)
        );
        assert_eq!(
            registry.complete(&second.ticket),
            Ok(Completion::Accepted(WorkOutcome::Completed {
                id: id("catalog.fetch"),
            }))
        );
        assert_eq!(registry.active_count(), 0);
    }

    #[test]
    fn failure_cancellation_and_source_closure_preserve_unrelated_work() {
        let mut registry = WorkRegistry::default();
        let failed = registry
            .start(request("effect.failed", WorkClass::Effect))
            .expect("start failed work");
        let cancelled = registry
            .start(request("effect.cancelled", WorkClass::Effect))
            .expect("start cancelled work");
        let closed = registry
            .start(request("subscription.closed", WorkClass::Subscription))
            .expect("start subscription");

        assert_eq!(
            registry.fail(&failed.ticket, FailureCode::Execution),
            Ok(Completion::Accepted(WorkOutcome::Failed {
                id: failed.ticket.id,
                code: FailureCode::Execution,
            }))
        );
        assert_eq!(
            registry.cancel(&cancelled.ticket),
            Ok(Completion::Accepted(WorkOutcome::Cancelled {
                id: cancelled.ticket.id,
            }))
        );
        assert_eq!(
            registry.source_closed(&closed.ticket),
            Ok(Completion::Accepted(WorkOutcome::SourceClosed {
                id: closed.ticket.id,
            }))
        );
        assert_eq!(registry.active_count(), 0);
    }

    #[test]
    fn a_stale_cancel_does_not_remove_the_current_generation() {
        let mut registry = WorkRegistry::default();
        let first = registry
            .start(request("effect.export", WorkClass::Effect))
            .expect("first");
        let second = registry
            .start(request("effect.export", WorkClass::Effect))
            .expect("second");
        assert!(
            registry
                .cancel(&first.ticket)
                .expect("stale cancel")
                .is_stale()
        );
        assert!(registry.is_active(&second.ticket.id));
        assert_eq!(
            registry.cancel(&registry.ticket(&second.ticket.id).expect("current")),
            Ok(Completion::Accepted(WorkOutcome::Cancelled {
                id: id("effect.export"),
            }))
        );
    }

    #[test]
    fn source_closure_rejects_effect_without_losing_ownership() {
        let mut registry = WorkRegistry::default();
        let effect = registry
            .start(request("effect.not-source", WorkClass::Effect))
            .expect("start effect");
        assert_eq!(
            registry.source_closed(&effect.ticket),
            Err(RegistryError::WrongClass)
        );
        assert_eq!(registry.active_count(), 1);
        assert_eq!(
            registry.cancel(&effect.ticket),
            Ok(Completion::Accepted(WorkOutcome::Cancelled {
                id: effect.ticket.id,
            }))
        );
    }

    #[test]
    fn registry_rejects_growth_past_the_explicit_bound() {
        let mut registry = WorkRegistry::default();
        for index in 0..MAX_ACTIVE_WORK {
            registry
                .start(request(&format!("effect.{index}"), WorkClass::Effect))
                .expect("bounded work starts");
        }
        assert_eq!(registry.active_count(), MAX_ACTIVE_WORK);
        assert_eq!(
            registry.start(request("effect.overflow", WorkClass::Effect)),
            Err(RegistryError::Capacity)
        );
        assert!(
            registry
                .start(request("effect.0", WorkClass::Subscription))
                .expect("replacement remains available")
                .replaced
                .is_some()
        );
    }

    #[test]
    fn quit_cancels_active_work_in_stable_identity_order() {
        let mut registry = WorkRegistry::default();
        registry
            .start(request("subscription.zeta", WorkClass::Subscription))
            .expect("start subscription");
        registry
            .start(request("effect.alpha", WorkClass::Effect))
            .expect("start effect");
        let outcomes = registry.cancel_for_quit();
        let ids: Vec<_> = outcomes
            .iter()
            .map(|outcome| outcome.id().as_str())
            .collect();
        assert_eq!(ids, vec!["effect.alpha", "subscription.zeta"]);
        assert_eq!(registry.active_count(), 0);
        assert!(registry.cancel_for_quit().is_empty());
    }

    #[test]
    fn a_generation_slot_rejects_a_superseded_completion_and_cancel_is_typed() {
        let mut slot = GenerationSlot::default();
        let first = slot.issue();
        let second = slot.issue();
        assert!(second > first);
        assert_eq!(
            slot.complete(first),
            SlotCompletion::Stale {
                generation: first,
                current: Some(second),
            }
        );
        assert!(slot.is_current(second));
        assert_eq!(
            slot.complete(second),
            SlotCompletion::Accepted { generation: second }
        );
        assert_eq!(slot.current(), None);
        assert!(slot.complete(second).is_stale());

        let third = slot.issue();
        assert_eq!(slot.cancel(), Some(third));
        assert_eq!(slot.cancel(), None);
        assert_eq!(
            slot.complete(third),
            SlotCompletion::Stale {
                generation: third,
                current: None,
            }
        );
    }

    #[test]
    fn generations_round_trip_through_wire_values() {
        let generation = TaskGeneration::FIRST;
        assert_eq!(generation.get(), 1);
        assert_eq!(TaskGeneration::from_wire(1), Some(generation));
        assert_eq!(TaskGeneration::from_wire(0), None);
    }
}
