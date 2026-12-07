use std::fmt::Write as _;

use ratcore::hash::blake3_hex;

pub(crate) const TRACE_SCHEMA: &str = "rats-sim-trace.v1";

/// Stable identity and version of a simulated subject.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SubjectIdentity {
    id: String,
    version: String,
}

impl SubjectIdentity {
    /// Creates a subject identity from non-empty, whitespace-free tokens.
    ///
    /// # Errors
    ///
    /// Returns [`SubjectError::EmptyToken`] for an empty field and
    /// [`SubjectError::InvalidToken`] for whitespace or control characters.
    pub fn new(id: impl Into<String>, version: impl Into<String>) -> Result<Self, SubjectError> {
        let id = id.into();
        let version = version.into();
        validate_token("subject.id", &id)?;
        validate_token("subject.version", &version)?;
        Ok(Self { id, version })
    }

    /// Returns the stable subject ID.
    #[must_use]
    pub fn id(&self) -> &str {
        self.id.as_str()
    }

    /// Returns the subject model version.
    #[must_use]
    pub fn version(&self) -> &str {
        self.version.as_str()
    }
}

/// Subject construction or identity validation failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SubjectError {
    /// A required identity token was empty.
    EmptyToken {
        /// Offending field path.
        field: &'static str,
    },
    /// An identity token contained whitespace or control characters.
    InvalidToken {
        /// Offending field path.
        field: &'static str,
    },
    /// Two invariants declared the same stable ID.
    DuplicateInvariant {
        /// Duplicated invariant ID.
        id: String,
    },
}

impl std::fmt::Display for SubjectError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyToken { field } => write!(formatter, "{field} must not be empty"),
            Self::InvalidToken { field } => {
                write!(formatter, "{field} must not contain whitespace or controls")
            }
            Self::DuplicateInvariant { id } => {
                write!(formatter, "duplicate invariant ID `{id}`")
            }
        }
    }
}

impl std::error::Error for SubjectError {}

pub(crate) fn validate_token(field: &'static str, value: &str) -> Result<(), SubjectError> {
    if value.is_empty() {
        return Err(SubjectError::EmptyToken { field });
    }
    if value
        .chars()
        .any(|character| character.is_whitespace() || character.is_control())
    {
        return Err(SubjectError::InvalidToken { field });
    }
    Ok(())
}

/// Canonical model observation emitted after every transition.
///
/// Entries are sorted before hashing so equal observation sets produce equal
/// bytes regardless of consumer iteration order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Observation {
    entries: Vec<(String, String)>,
}

impl Observation {
    /// Creates an observation from owned key/value pairs.
    #[must_use]
    pub fn new(entries: impl IntoIterator<Item = (String, String)>) -> Self {
        let mut entries: Vec<_> = entries.into_iter().collect();
        entries.sort();
        entries.dedup();
        Self { entries }
    }

    /// Returns the sorted observation entries.
    #[must_use]
    pub fn entries(&self) -> &[(String, String)] {
        self.entries.as_slice()
    }

    /// Returns the first value for `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(entry_key, _)| entry_key == key)
            .map(|(_, value)| value.as_str())
    }

    /// Returns unambiguous, byte-stable canonical observation bytes.
    #[must_use]
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut text = String::new();
        for (key, value) in &self.entries {
            let write_result = writeln!(text, "{}:{key}={}:{value}", key.len(), value.len());
            debug_assert!(write_result.is_ok());
        }
        text.into_bytes()
    }

    /// Returns the BLAKE3 hash of the canonical bytes.
    #[must_use]
    pub fn hash(&self) -> String {
        blake3_hex(&self.canonical_bytes())
    }
}

/// Whether a transition accepted or rejected the delivered message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransitionDisposition {
    /// The model accepted the message.
    Accepted,
    /// The model rejected the message without changing accepted state.
    Rejected,
}

impl TransitionDisposition {
    /// Returns the stable trace label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Accepted => "accepted",
            Self::Rejected => "rejected",
        }
    }
}

/// Pure transition output: a disposition plus the effects it issued.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition<Effect> {
    /// Whether the model accepted the message.
    pub disposition: TransitionDisposition,
    /// Effects issued by the transition, in issue order.
    pub effects: Vec<Effect>,
}

impl<Effect> Transition<Effect> {
    /// Creates an accepted transition with the supplied effects.
    #[must_use]
    pub fn accepted(effects: Vec<Effect>) -> Self {
        Self {
            disposition: TransitionDisposition::Accepted,
            effects,
        }
    }

    /// Creates a rejected transition that issued no effects.
    #[must_use]
    pub fn rejected() -> Self {
        Self {
            disposition: TransitionDisposition::Rejected,
            effects: Vec::new(),
        }
    }
}

/// Typed effect outcome delivered back to the subject as a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EffectOutcome {
    /// The effect completed successfully.
    Completed,
    /// The effect failed with a redacted semantic code.
    Failed {
        /// Non-empty failure code used to build the message.
        code: String,
    },
    /// The effect was cancelled.
    Cancelled,
    /// A newer request superseded the effect.
    Superseded {
        /// Generation of the superseding effect.
        by_generation: u64,
    },
}

impl EffectOutcome {
    /// Returns the stable outcome label.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Completed => "completed",
            Self::Failed { code } => code.as_str(),
            Self::Cancelled => "cancelled",
            Self::Superseded { .. } => "superseded",
        }
    }
}

/// Immutable effect result supplied to the subject's message adapter.
#[derive(Debug)]
pub struct EffectDelivery<'a, Effect> {
    /// The issued effect value.
    pub effect: &'a Effect,
    /// Scheduler-assigned stable effect identity.
    pub effect_id: u64,
    /// Generation of the transition that issued the effect.
    pub generation: u64,
    /// Typed outcome selected by the scheduler.
    pub outcome: EffectOutcome,
    /// Generation of the effect that superseded this one, when applicable.
    pub superseded_by: Option<u64>,
}

impl<Effect> EffectDelivery<'_, Effect> {
    /// Returns true when the delivery is a late result for a superseded effect.
    #[must_use]
    pub fn stale(&self) -> bool {
        self.superseded_by.is_some() || matches!(self.outcome, EffectOutcome::Superseded { .. })
    }
}

/// Stable invariant identity.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InvariantId(String);

impl InvariantId {
    /// Creates an invariant ID from a non-empty, whitespace-free token.
    ///
    /// # Errors
    ///
    /// Returns the same token diagnostics as [`SubjectIdentity::new`].
    pub fn new(value: impl Into<String>) -> Result<Self, SubjectError> {
        let value = value.into();
        validate_token("invariant.id", &value)?;
        Ok(Self(value))
    }

    /// Returns the stable invariant ID.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl std::fmt::Display for InvariantId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Named invariant evaluated against the model and its observation.
pub struct Invariant<Model> {
    id: InvariantId,
    check: Box<dyn Fn(&Model, &Observation) -> bool>,
}

impl<Model> Invariant<Model> {
    /// Creates an invariant with a stable ID.
    ///
    /// # Errors
    ///
    /// Returns a token validation error for an invalid ID.
    pub fn new(
        id: impl Into<String>,
        check: impl Fn(&Model, &Observation) -> bool + 'static,
    ) -> Result<Self, SubjectError> {
        Ok(Self {
            id: InvariantId::new(id)?,
            check: Box::new(check),
        })
    }

    /// Returns the stable invariant ID.
    #[must_use]
    pub fn id(&self) -> &InvariantId {
        &self.id
    }

    pub(crate) fn holds(&self, model: &Model, observation: &Observation) -> bool {
        (self.check)(model, observation)
    }
}

/// Consumer-built simulation subject.
///
/// The subject is a value, not a runtime trait: it carries the consumer's
/// initial model, update function, effect-message adapter, fact-message
/// adapter, observation function, and named invariants.
pub struct SimSubject<Model, Message, Effect, Fact> {
    identity: SubjectIdentity,
    initial: Model,
    update: Box<dyn Fn(&mut Model, &Message) -> Transition<Effect>>,
    effect_message: Option<Box<dyn for<'a> Fn(EffectDelivery<'a, Effect>) -> Message>>,
    effect_slot: Option<Box<dyn Fn(&Effect) -> Option<String>>>,
    effect_label: Option<Box<dyn Fn(&Effect) -> String>>,
    fact_message: Option<Box<dyn Fn(&Fact) -> Message>>,
    observe: Box<dyn Fn(&Model) -> Observation>,
    invariants: Vec<Invariant<Model>>,
}

impl<Model, Message, Effect, Fact> SimSubject<Model, Message, Effect, Fact> {
    /// Creates a subject with no effect or lifecycle-fact adapters.
    #[must_use]
    pub fn new(
        identity: SubjectIdentity,
        initial: Model,
        update: impl Fn(&mut Model, &Message) -> Transition<Effect> + 'static,
        observe: impl Fn(&Model) -> Observation + 'static,
    ) -> Self {
        Self {
            identity,
            initial,
            update: Box::new(update),
            effect_message: None,
            effect_slot: None,
            effect_label: None,
            fact_message: None,
            observe: Box::new(observe),
            invariants: Vec::new(),
        }
    }

    /// Adds the effect delivery adapter, slot classifier, and trace label.
    #[must_use]
    pub fn with_effects(
        mut self,
        message: impl for<'a> Fn(EffectDelivery<'a, Effect>) -> Message + 'static,
        slot: impl Fn(&Effect) -> Option<String> + 'static,
        label: impl Fn(&Effect) -> String + 'static,
    ) -> Self {
        self.effect_message = Some(Box::new(message));
        self.effect_slot = Some(Box::new(slot));
        self.effect_label = Some(Box::new(label));
        self
    }

    /// Adds the lifecycle-fact message adapter.
    #[must_use]
    pub fn with_facts(mut self, message: impl Fn(&Fact) -> Message + 'static) -> Self {
        self.fact_message = Some(Box::new(message));
        self
    }

    /// Adds the named invariants evaluated after every transition.
    ///
    /// # Errors
    ///
    /// Returns [`SubjectError::DuplicateInvariant`] when two invariants share
    /// an ID.
    pub fn with_invariants(
        mut self,
        invariants: Vec<Invariant<Model>>,
    ) -> Result<Self, SubjectError> {
        let mut seen = std::collections::BTreeSet::new();
        for invariant in &invariants {
            if !seen.insert(invariant.id().as_str().to_string()) {
                return Err(SubjectError::DuplicateInvariant {
                    id: invariant.id().as_str().to_string(),
                });
            }
        }
        self.invariants = invariants;
        Ok(self)
    }

    /// Returns the subject identity.
    #[must_use]
    pub fn identity(&self) -> &SubjectIdentity {
        &self.identity
    }

    pub(crate) fn initial(&self) -> &Model {
        &self.initial
    }

    pub(crate) fn update(&self, model: &mut Model, message: &Message) -> Transition<Effect> {
        (self.update)(model, message)
    }

    pub(crate) fn observe(&self, model: &Model) -> Observation {
        (self.observe)(model)
    }

    pub(crate) fn effect_message(&self, delivery: EffectDelivery<'_, Effect>) -> Option<Message> {
        self.effect_message
            .as_ref()
            .map(|adapter| adapter(delivery))
    }

    pub(crate) fn effect_slot(&self, effect: &Effect) -> Option<String> {
        self.effect_slot.as_ref().and_then(|slot| slot(effect))
    }

    pub(crate) fn effect_label(&self, effect: &Effect) -> String {
        self.effect_label
            .as_ref()
            .map_or_else(|| "effect".to_string(), |label| label(effect))
    }

    pub(crate) fn fact_message(&self, fact: &Fact) -> Option<Message> {
        self.fact_message.as_ref().map(|adapter| adapter(fact))
    }

    pub(crate) fn has_fact_adapter(&self) -> bool {
        self.fact_message.is_some()
    }

    pub(crate) fn invariants(&self) -> &[Invariant<Model>] {
        self.invariants.as_slice()
    }
}

/// One scenario input that becomes available at a virtual tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scheduled<T> {
    /// Earliest virtual tick at which the input may be delivered.
    pub available_at: u64,
    /// Input value.
    pub value: T,
}

impl<T> Scheduled<T> {
    /// Creates a scheduled input.
    #[must_use]
    pub const fn new(available_at: u64, value: T) -> Self {
        Self {
            available_at,
            value,
        }
    }
}

/// Finite simulation scenario supplied by the consumer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scenario<Message, Fact> {
    /// External consumer messages in fixed stable order.
    pub messages: Vec<Scheduled<Message>>,
    /// Consumer-declared lifecycle facts in fixed stable order.
    pub facts: Vec<Scheduled<Fact>>,
    /// Highest virtual tick the scheduler may reach.
    pub clock_limit: u64,
    /// Maximum transitions executed before the run stops.
    pub max_steps: u32,
    /// Maximum effects pending at once before the run stops.
    pub max_effects: u32,
}

impl<Message, Fact> Scenario<Message, Fact> {
    /// Creates a scenario whose clock limit is the latest scheduled input.
    #[must_use]
    pub fn new(messages: Vec<Scheduled<Message>>, facts: Vec<Scheduled<Fact>>) -> Self {
        let clock_limit = messages
            .iter()
            .map(|scheduled| scheduled.available_at)
            .chain(facts.iter().map(|scheduled| scheduled.available_at))
            .max()
            .unwrap_or(0);
        Self {
            messages,
            facts,
            clock_limit,
            max_steps: 256,
            max_effects: 64,
        }
    }

    /// Overrides the step and pending-effect budgets.
    #[must_use]
    pub const fn with_limits(mut self, max_steps: u32, max_effects: u32) -> Self {
        self.max_steps = max_steps;
        self.max_effects = max_effects;
        self
    }
}

/// Scheduler choice recorded for replay.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Choice {
    /// Deliver an external scenario message by stable index.
    DeliverMessage {
        /// Index into [`Scenario::messages`].
        index: u32,
    },
    /// Deliver a lifecycle fact by stable index.
    DeliverFact {
        /// Index into [`Scenario::facts`].
        index: u32,
    },
    /// Advance the virtual clock to an exact tick.
    AdvanceClock {
        /// Target virtual tick.
        to_tick: u64,
    },
    /// Resolve one pending effect.
    ResolveEffect {
        /// Scheduler-assigned effect identity.
        effect_id: u64,
        /// Generation recorded when the effect was issued.
        generation: u64,
        /// Resolution the scheduler selected.
        resolution: Resolution,
    },
}

impl Choice {
    /// Returns the stable single-line fixture/trace rendering.
    #[must_use]
    pub fn render(&self) -> String {
        match self {
            Self::DeliverMessage { index } => format!("message {index}"),
            Self::DeliverFact { index } => format!("fact {index}"),
            Self::AdvanceClock { to_tick } => format!("clock {to_tick}"),
            Self::ResolveEffect {
                effect_id,
                generation,
                resolution,
            } => format!("resolve {effect_id} {generation} {}", resolution.render()),
        }
    }
}

/// Effect resolution selected by the scheduler.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Resolution {
    /// Complete the effect successfully.
    Complete,
    /// Fail the effect with a whitespace-free semantic code.
    Fail {
        /// Failure code passed to the subject adapter.
        code: String,
    },
    /// Cancel the effect.
    Cancel,
    /// Mark the effect superseded by a newer pending effect.
    Supersede {
        /// Identity of the superseding effect.
        by_effect_id: u64,
    },
}

impl Resolution {
    /// Returns the stable fixture rendering.
    #[must_use]
    pub fn render(&self) -> String {
        match self {
            Self::Complete => "complete".to_string(),
            Self::Fail { code } => format!("fail {code}"),
            Self::Cancel => "cancel".to_string(),
            Self::Supersede { by_effect_id } => format!("supersede {by_effect_id}"),
        }
    }
}

pub(crate) struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub(crate) const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub(crate) fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.state;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    pub(crate) fn below(&mut self, upper: usize) -> usize {
        debug_assert!(upper > 0);
        let upper = upper as u64;
        let zone = u64::MAX - (u64::MAX % upper);
        loop {
            let value = self.next_u64();
            if value < zone {
                return usize::try_from(value % upper).unwrap_or(0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_is_reproducible_and_in_range() {
        let mut first = SplitMix64::new(7);
        let mut second = SplitMix64::new(7);
        for _ in 0..64 {
            assert_eq!(first.next_u64(), second.next_u64());
        }
        let mut rng = SplitMix64::new(11);
        for _ in 0..256 {
            assert!(rng.below(7) < 7);
        }
    }

    #[test]
    fn observation_bytes_sort_and_are_unambiguous() {
        let first = Observation::new([
            ("b".to_string(), "2".to_string()),
            ("a".to_string(), "1".to_string()),
        ]);
        let second = Observation::new([
            ("a".to_string(), "1".to_string()),
            ("b".to_string(), "2".to_string()),
        ]);
        assert_eq!(first.canonical_bytes(), second.canonical_bytes());
        assert_eq!(first.hash(), second.hash());
        assert_eq!(
            String::from_utf8(first.canonical_bytes()).unwrap(),
            "1:a=1:1\n1:b=1:2\n"
        );
    }

    #[test]
    fn identity_rejects_whitespace_and_duplicate_invariants() {
        assert!(matches!(
            SubjectIdentity::new("", "v1"),
            Err(SubjectError::EmptyToken { .. })
        ));
        assert!(matches!(
            SubjectIdentity::new("subject one", "v1"),
            Err(SubjectError::InvalidToken { .. })
        ));
        let identity = SubjectIdentity::new("subject", "v1").unwrap();
        let subject = SimSubject::<u32, u32, u32, u32>::new(
            identity,
            0,
            |model, message| {
                *model += *message;
                Transition::accepted(Vec::new())
            },
            |model| Observation::new([("model".to_string(), model.to_string())]),
        );
        let first = Invariant::new("inv", |_, _| true).unwrap();
        let second = Invariant::new("inv", |_, _| true).unwrap();
        assert!(matches!(
            subject.with_invariants(vec![first, second]),
            Err(SubjectError::DuplicateInvariant { .. })
        ));
    }
}
