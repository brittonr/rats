//! Stable ownership records for bounded shell effects and subscriptions.

const MAX_WORK_ID_BYTES: usize = 96;
const MAX_ACTIVE_WORK: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct WorkId(String);

impl WorkId {
    pub(crate) fn try_new(value: impl Into<String>) -> Result<Self, WorkIdError> {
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

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WorkIdError {
    Empty,
    TooLong,
    Whitespace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WorkClass {
    Effect,
    Subscription,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WorkRequest {
    pub(crate) id: WorkId,
    pub(crate) class: WorkClass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FailureCode {
    Execution,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum WorkOutcome {
    Completed {
        id: WorkId,
    },
    Failed {
        id: WorkId,
        code: FailureCode,
    },
    Cancelled {
        id: WorkId,
    },
    Replaced {
        id: WorkId,
        previous_class: WorkClass,
    },
    SourceClosed {
        id: WorkId,
    },
}

impl WorkOutcome {
    pub(crate) fn id(&self) -> &WorkId {
        match self {
            Self::Completed { id }
            | Self::Failed { id, .. }
            | Self::Cancelled { id }
            | Self::Replaced { id, .. }
            | Self::SourceClosed { id } => id,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RegistryError {
    Capacity,
    UnknownWork,
    WrongClass,
}

#[derive(Debug, Default)]
pub(crate) struct WorkRegistry {
    active: std::collections::BTreeMap<WorkId, WorkClass>,
}

impl WorkRegistry {
    pub(crate) fn start(
        &mut self,
        request: WorkRequest,
    ) -> Result<Option<WorkOutcome>, RegistryError> {
        if let Some(previous_class) = self.active.get(&request.id).copied() {
            self.active.insert(request.id.clone(), request.class);
            return Ok(Some(WorkOutcome::Replaced {
                id: request.id,
                previous_class,
            }));
        }
        if self.active.len() >= MAX_ACTIVE_WORK {
            return Err(RegistryError::Capacity);
        }
        self.active.insert(request.id, request.class);
        Ok(None)
    }

    pub(crate) fn complete(&mut self, id: &WorkId) -> Result<WorkOutcome, RegistryError> {
        self.take(id)?;
        Ok(WorkOutcome::Completed { id: id.clone() })
    }

    pub(crate) fn fail(
        &mut self,
        id: &WorkId,
        code: FailureCode,
    ) -> Result<WorkOutcome, RegistryError> {
        self.take(id)?;
        Ok(WorkOutcome::Failed {
            id: id.clone(),
            code,
        })
    }

    pub(crate) fn cancel(&mut self, id: &WorkId) -> Result<WorkOutcome, RegistryError> {
        self.take(id)?;
        Ok(WorkOutcome::Cancelled { id: id.clone() })
    }

    pub(crate) fn source_closed(&mut self, id: &WorkId) -> Result<WorkOutcome, RegistryError> {
        let class = self.take(id)?;
        if class != WorkClass::Subscription {
            self.active.insert(id.clone(), class);
            return Err(RegistryError::WrongClass);
        }
        Ok(WorkOutcome::SourceClosed { id: id.clone() })
    }

    pub(crate) fn cancel_for_quit(&mut self) -> Vec<WorkOutcome> {
        let active = std::mem::take(&mut self.active);
        active
            .into_keys()
            .map(|id| WorkOutcome::Cancelled { id })
            .collect()
    }

    pub(crate) fn active_count(&self) -> usize {
        self.active.len()
    }

    pub(crate) fn is_active(&self, id: &WorkId) -> bool {
        self.active.contains_key(id)
    }

    pub(crate) fn active_subscriptions(&self) -> Vec<WorkId> {
        self.active
            .iter()
            .filter(|(_, class)| **class == WorkClass::Subscription)
            .map(|(id, _)| id.clone())
            .collect()
    }

    fn take(&mut self, id: &WorkId) -> Result<WorkClass, RegistryError> {
        self.active.remove(id).ok_or(RegistryError::UnknownWork)
    }
}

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
