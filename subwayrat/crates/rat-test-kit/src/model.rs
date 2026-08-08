const MAX_ID_BYTES: usize = 64;
const MAX_VALUE_BYTES: usize = 160;
const MAX_FACTS_PER_STEP: usize = 32;

/// Validated stable identity used in scripts and facts.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct FactId(String);

impl FactId {
    /// Construct a bounded ASCII identity.
    pub fn try_new(value: impl Into<String>) -> Result<Self, &'static str> {
        let value = value.into();
        if value.is_empty()
            || value.len() > MAX_ID_BYTES
            || !value
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
        {
            return Err("fact-id-invalid");
        }
        Ok(Self(value))
    }

    /// Return the validated identity.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Bounded, display-safe projected value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FactValue(String);

impl FactValue {
    /// Construct a bounded value. Private-content vocabulary is rejected.
    pub fn try_new(value: impl Into<String>) -> Result<Self, &'static str> {
        let value = value.into();
        let lower = value.to_ascii_lowercase();
        let forbidden = [
            "clipboard-content",
            "raw-prompt",
            "credential",
            "environment-value",
            "process-output",
            "absolute-path",
        ];
        if value.len() > MAX_VALUE_BYTES
            || value.chars().any(char::is_control)
            || forbidden.iter().any(|token| lower.contains(token))
        {
            return Err("fact-value-private-or-unbounded");
        }
        Ok(Self(value))
    }

    /// Return the bounded projected value.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Closed assertion vocabulary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FactClass {
    State,
    AcceptedAction,
    Effect,
    Diagnostic,
    Invalidation,
    Focus,
    Semantic,
}

/// One typed application projection fact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fact {
    pub class: FactClass,
    pub id: FactId,
    pub value: FactValue,
}

impl Fact {
    /// Build one validated fact.
    pub fn try_new(
        class: FactClass,
        id: impl Into<String>,
        value: impl Into<String>,
    ) -> Result<Self, &'static str> {
        Ok(Self {
            class,
            id: FactId::try_new(id)?,
            value: FactValue::try_new(value)?,
        })
    }

    pub(crate) fn summary(&self) -> String {
        format!(
            "{:?}:{}={}",
            self.class,
            self.id.as_str(),
            self.value.as_str()
        )
    }
}

/// Renderer-neutral logical input supplied by a test.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LogicalInput {
    pub action: FactId,
}

impl LogicalInput {
    /// Construct one logical action.
    pub fn try_new(action: impl Into<String>) -> Result<Self, &'static str> {
        Ok(Self {
            action: FactId::try_new(action)?,
        })
    }
}

/// Explicit sources that a headless application adapter can receive.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DriverInput<M> {
    Message(M),
    LogicalInput(LogicalInput),
    Resize { columns: u16, rows: u16 },
    Tick { sequence: u64 },
    EffectOutcome { effect: FactId, accepted: bool },
    SourceClosed { source: FactId },
    Quit,
}

impl<M> DriverInput<M> {
    pub(crate) fn class_name(&self) -> &'static str {
        match self {
            Self::Message(_) => "message",
            Self::LogicalInput(_) => "logical-input",
            Self::Resize { .. } => "resize",
            Self::Tick { .. } => "tick",
            Self::EffectOutcome { .. } => "effect-outcome",
            Self::SourceClosed { .. } => "source-closed",
            Self::Quit => "quit",
        }
    }
}

/// Bounded facts returned by an application-owned adapter.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StepObservation {
    facts: Vec<Fact>,
}

impl StepObservation {
    /// Validate an observation before it enters driver history.
    pub fn try_new(facts: Vec<Fact>) -> Result<Self, &'static str> {
        if facts.len() > MAX_FACTS_PER_STEP {
            return Err("step-fact-capacity-exceeded");
        }
        Ok(Self { facts })
    }

    /// Return immutable typed facts.
    #[must_use]
    pub fn facts(&self) -> &[Fact] {
        &self.facts
    }

    pub(crate) fn contains(&self, expected: &Fact) -> bool {
        self.facts.contains(expected)
    }

    pub(crate) fn bounded_summary(&self) -> String {
        if self.facts.is_empty() {
            return "none".to_string();
        }
        self.facts
            .iter()
            .take(4)
            .map(Fact::summary)
            .collect::<Vec<_>>()
            .join(", ")
    }
}
