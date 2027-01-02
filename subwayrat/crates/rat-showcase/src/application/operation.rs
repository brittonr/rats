//! Stable ownership records for bounded shell effects and subscriptions.

pub(crate) use ratcore::task_slots::{
    Completion, FailureCode, WorkClass, WorkId, WorkOutcome, WorkRegistry, WorkRequest, WorkTicket,
};
#[cfg(test)]
pub(crate) use ratcore::task_slots::{
    MAX_ACTIVE_WORK, MAX_WORK_ID_BYTES, RegistryError, WorkIdError,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct QueuePressure {
    pub(crate) capacity: usize,
}

#[derive(Debug)]
pub(crate) struct DeliveryQueue {
    capacity: std::num::NonZeroUsize,
    pending: std::collections::VecDeque<WorkOutcome>,
}

impl DeliveryQueue {
    pub(crate) fn new(capacity: std::num::NonZeroUsize) -> Self {
        Self {
            capacity,
            pending: std::collections::VecDeque::with_capacity(capacity.get()),
        }
    }

    pub(crate) fn push(&mut self, outcome: WorkOutcome) -> Result<(), QueuePressure> {
        if self.pending.len() >= self.capacity.get() {
            return Err(QueuePressure {
                capacity: self.capacity.get(),
            });
        }
        self.pending.push_back(outcome);
        Ok(())
    }

    pub(crate) fn pop(&mut self) -> Option<WorkOutcome> {
        self.pending.pop_front()
    }

    pub(crate) fn len(&self) -> usize {
        self.pending.len()
    }
}

#[cfg(test)]
#[path = "operation/tests.rs"]
mod tests;
