use crate::{DriverInput, Fact, FactId, StepObservation};

const MAX_STEPS: usize = 256;

/// Application-owned bridge from explicit driver input to bounded projections.
pub trait ApplicationAdapter {
    type Message;

    /// Deliver one explicit input. Implementations must preserve accepted state
    /// when they return an error code.
    fn deliver(&mut self, input: DriverInput<Self::Message>) -> Result<StepObservation, FactId>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct StepRecord {
    input_class: &'static str,
    observation: StepObservation,
}

/// Bounded deterministic driver.
pub struct Driver<A: ApplicationAdapter> {
    script: FactId,
    adapter: A,
    step_limit: usize,
    history: Vec<StepRecord>,
}

impl<A: ApplicationAdapter> Driver<A> {
    /// Create a driver with an explicit nonzero step budget.
    pub fn try_new(
        script: impl Into<String>,
        adapter: A,
        step_limit: usize,
    ) -> Result<Self, DriverError> {
        if step_limit == 0 || step_limit > MAX_STEPS {
            return Err(DriverError::InvalidStepLimit);
        }
        Ok(Self {
            script: FactId::try_new(script).map_err(|_| DriverError::InvalidScriptId)?,
            adapter,
            step_limit,
            history: Vec::with_capacity(step_limit),
        })
    }

    /// Deliver one message or controlled source item.
    pub fn step(
        &mut self,
        input: DriverInput<A::Message>,
    ) -> Result<&StepObservation, DriverError> {
        if self.history.len() >= self.step_limit {
            return Err(DriverError::StepLimitExceeded);
        }
        let input_class = input.class_name();
        let observation = self
            .adapter
            .deliver(input)
            .map_err(DriverError::AdapterRejected)?;
        self.history.push(StepRecord {
            input_class,
            observation,
        });
        self.history
            .last()
            .map(|record| &record.observation)
            .ok_or(DriverError::HistoryUnavailable)
    }

    /// Evaluate a fact over already supplied transition history.
    pub fn wait_for(
        &self,
        start_step: usize,
        budget: usize,
        expected: &Fact,
    ) -> Result<usize, WaitError> {
        if budget == 0 {
            return Err(WaitError::InvalidBudget);
        }
        let end = start_step
            .checked_add(budget)
            .ok_or(WaitError::InvalidBudget)?
            .min(self.history.len());
        self.history
            .get(start_step..end)
            .ok_or(WaitError::StartOutOfBounds)?
            .iter()
            .position(|record| record.observation.contains(expected))
            .map(|offset| start_step + offset)
            .ok_or(WaitError::Unmet {
                checked_steps: end.saturating_sub(start_step),
            })
    }

    /// Assert one typed fact at an exact accepted history step.
    pub fn assert_fact(&self, step: usize, expected: &Fact) -> Result<(), FailureReport> {
        let Some(record) = self.history.get(step) else {
            return Err(FailureReport {
                script: self.script.clone(),
                step,
                input_class: "missing-step",
                expected: expected.summary(),
                observed: "none".to_string(),
            });
        };
        if record.observation.contains(expected) {
            return Ok(());
        }
        Err(FailureReport {
            script: self.script.clone(),
            step,
            input_class: record.input_class,
            expected: expected.summary(),
            observed: record.observation.bounded_summary(),
        })
    }

    /// Number of accepted observations in bounded history.
    #[must_use]
    pub fn history_len(&self) -> usize {
        self.history.len()
    }

    /// Read the application adapter after a scenario.
    #[must_use]
    pub fn adapter(&self) -> &A {
        &self.adapter
    }

    /// Consume the driver and return the application-owned adapter for a
    /// renderer-owned snapshot adapter.
    #[must_use]
    pub fn into_adapter(self) -> A {
        self.adapter
    }
}

/// Stable driver failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DriverError {
    InvalidScriptId,
    InvalidStepLimit,
    StepLimitExceeded,
    AdapterRejected(FactId),
    HistoryUnavailable,
}

/// Stable wait failure; no elapsed time or sleeping is involved.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WaitError {
    InvalidBudget,
    StartOutOfBounds,
    Unmet { checked_steps: usize },
}

/// Privacy-bounded assertion report.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FailureReport {
    pub script: FactId,
    pub step: usize,
    pub input_class: &'static str,
    pub expected: String,
    pub observed: String,
}
