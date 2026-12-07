use ratcore::hash::blake3_hex;

use super::ledger::{EffectLedger, Supersession};
use super::model::{
    Choice, EffectDelivery, EffectOutcome, InvariantId, Observation, Resolution, Scenario,
    SimSubject, SplitMix64, SubjectIdentity, TRACE_SCHEMA, TransitionDisposition, validate_token,
};

/// One executed transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepRecord {
    /// One-based step index.
    pub step: u32,
    /// Virtual clock tick during the transition.
    pub clock: u64,
    /// Choice that produced the transition.
    pub choice: Choice,
    /// Whether the model accepted or rejected the delivered message.
    pub disposition: TransitionDisposition,
    /// Canonical observation hash after the transition.
    pub observation_hash: String,
    /// Effect identity for an effect-result delivery.
    pub effect_id: Option<u64>,
    /// Human-readable effect label for diagnostics.
    pub effect_label: Option<String>,
    /// True when a superseded effect completed late.
    pub stale_effect: bool,
    /// Supersessions recorded while issuing this transition's effects.
    pub superseded: Vec<Supersession>,
}

/// First invariant violation observed during a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvariantViolation {
    /// One-based step at which the invariant failed.
    pub step: u32,
    /// Stable invariant ID.
    pub invariant_id: InvariantId,
    /// Choices executed up to and including the failing step.
    pub choices: Vec<Choice>,
}

/// Why a run stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StopReason {
    /// The scenario had no remaining runnable choices.
    Completed,
    /// An invariant failed; no later step executed.
    InvariantViolation {
        /// Stable invariant ID.
        invariant_id: InvariantId,
        /// One-based failing step.
        step: u32,
    },
    /// The scenario hit its transition budget.
    StepBudgetExhausted,
    /// The pending effect ledger hit its size budget.
    EffectBudgetExhausted,
    /// A recorded choice could not be applied.
    ChoiceRejected {
        /// Zero-based index into the recorded choice sequence.
        choice_index: u32,
        /// Stable rejection reason.
        rejection: ChoiceRejection,
    },
}

impl StopReason {
    /// Returns the stable trace rendering.
    #[must_use]
    pub fn render(&self) -> String {
        match self {
            Self::Completed => "completed".to_string(),
            Self::InvariantViolation { invariant_id, step } => {
                format!("invariant-violation {invariant_id} {step}")
            }
            Self::StepBudgetExhausted => "step-budget-exhausted".to_string(),
            Self::EffectBudgetExhausted => "effect-budget-exhausted".to_string(),
            Self::ChoiceRejected {
                choice_index,
                rejection,
            } => format!("choice-rejected {choice_index} {}", rejection.render()),
        }
    }
}

/// Stable reason a recorded choice could not be applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChoiceRejection {
    /// Message index is outside the scenario.
    MessageIndexOutOfRange {
        /// Recorded index.
        index: u32,
    },
    /// Message is not yet available at the current virtual tick.
    MessageNotAvailable {
        /// Recorded index.
        index: u32,
        /// Earliest tick.
        available_at: u64,
        /// Current tick.
        clock: u64,
    },
    /// Message was already delivered.
    MessageAlreadyDelivered {
        /// Recorded index.
        index: u32,
    },
    /// Fact index is outside the scenario.
    FactIndexOutOfRange {
        /// Recorded index.
        index: u32,
    },
    /// Fact is not yet available at the current virtual tick.
    FactNotAvailable {
        /// Recorded index.
        index: u32,
        /// Earliest tick.
        available_at: u64,
        /// Current tick.
        clock: u64,
    },
    /// Fact was already delivered.
    FactAlreadyDelivered {
        /// Recorded index.
        index: u32,
    },
    /// The subject declared no fact-to-message adapter.
    MissingFactAdapter,
    /// The clock cannot move backwards or stand still.
    ClockNotForward {
        /// Current tick.
        now: u64,
        /// Recorded target.
        to_tick: u64,
    },
    /// The clock target exceeds the scenario limit.
    ClockBeyondLimit {
        /// Recorded target.
        to_tick: u64,
        /// Scenario limit.
        limit: u64,
    },
    /// The effect identity is unknown.
    UnknownEffect {
        /// Recorded identity.
        effect_id: u64,
    },
    /// The recorded generation differs from the issued generation.
    EffectGenerationMismatch {
        /// Recorded identity.
        effect_id: u64,
        /// Generation recorded when issued.
        expected: u64,
        /// Generation named by the choice.
        actual: u64,
    },
    /// The effect already received a terminal result.
    EffectAlreadyResolved {
        /// Recorded identity.
        effect_id: u64,
    },
    /// The superseding effect cannot replace the named effect.
    InvalidSupersede {
        /// Recorded stale effect identity.
        effect_id: u64,
        /// Recorded superseding identity.
        by_effect_id: u64,
    },
    /// The subject declared no effect-to-message adapter.
    MissingEffectAdapter,
    /// The failure code is empty or contains whitespace.
    InvalidFailureCode,
}

impl ChoiceRejection {
    /// Returns the stable trace rendering.
    #[must_use]
    pub fn render(&self) -> String {
        match self {
            Self::MessageIndexOutOfRange { index } => format!("message-index-out-of-range {index}"),
            Self::MessageNotAvailable {
                index,
                available_at,
                clock,
            } => format!("message-not-available {index} {available_at} {clock}"),
            Self::MessageAlreadyDelivered { index } => {
                format!("message-already-delivered {index}")
            }
            Self::FactIndexOutOfRange { index } => format!("fact-index-out-of-range {index}"),
            Self::FactNotAvailable {
                index,
                available_at,
                clock,
            } => format!("fact-not-available {index} {available_at} {clock}"),
            Self::FactAlreadyDelivered { index } => format!("fact-already-delivered {index}"),
            Self::MissingFactAdapter => "missing-fact-adapter".to_string(),
            Self::ClockNotForward { now, to_tick } => format!("clock-not-forward {now} {to_tick}"),
            Self::ClockBeyondLimit { to_tick, limit } => {
                format!("clock-beyond-limit {to_tick} {limit}")
            }
            Self::UnknownEffect { effect_id } => format!("unknown-effect {effect_id}"),
            Self::EffectGenerationMismatch {
                effect_id,
                expected,
                actual,
            } => format!("effect-generation-mismatch {effect_id} {expected} {actual}"),
            Self::EffectAlreadyResolved { effect_id } => {
                format!("effect-already-resolved {effect_id}")
            }
            Self::InvalidSupersede {
                effect_id,
                by_effect_id,
            } => format!("invalid-supersede {effect_id} {by_effect_id}"),
            Self::MissingEffectAdapter => "missing-effect-adapter".to_string(),
            Self::InvalidFailureCode => "invalid-failure-code".to_string(),
        }
    }
}

impl std::fmt::Display for ChoiceRejection {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.render())
    }
}

/// Complete result of one seeded or replayed run.
#[derive(Debug, Clone)]
pub struct RunReport<Model> {
    /// Subject identity.
    pub subject: SubjectIdentity,
    /// Choices executed, including the failing choice.
    pub choices: Vec<Choice>,
    /// Executed transitions.
    pub steps: Vec<StepRecord>,
    /// Virtual clock ticks reached by explicit choices, in execution order.
    pub clock_advances: Vec<u64>,
    /// All supersessions recorded during the run.
    pub supersessions: Vec<Supersession>,
    /// Final canonical observation.
    pub observation: Observation,
    /// Final consumer model.
    pub model: Model,
    /// First invariant violation, when one occurred.
    pub violation: Option<InvariantViolation>,
    /// Why the run stopped.
    pub stop: StopReason,
    /// Byte-stable canonical trace.
    pub trace: Vec<u8>,
    /// BLAKE3 hash of [`Self::trace`].
    pub trace_hash: String,
}

impl<Model> RunReport<Model> {
    /// Returns true when an invariant failed.
    #[must_use]
    pub fn failed(&self) -> bool {
        self.violation.is_some()
    }

    /// Returns the trace as lossy UTF-8 for diagnostics.
    #[must_use]
    pub fn trace_text(&self) -> String {
        String::from_utf8_lossy(&self.trace).into_owned()
    }
}

/// Outcome of replacing one recorded choice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PerturbationOutcome {
    /// The replacement produced a different trace hash.
    TraceChanged {
        /// Hash produced by the recorded choices.
        original_hash: String,
        /// Hash produced by the replacement.
        replacement_hash: String,
    },
    /// The replacement produced the same trace hash.
    Equivalent,
    /// No valid alternative choice existed at that index.
    NoAlternative,
    /// The choice index is outside the recorded sequence.
    IndexOutOfRange,
    /// Applying the unchanged prefix failed.
    PrefixRejected {
        /// Stable rejection.
        rejection: ChoiceRejection,
    },
    /// Applying the replacement choice failed.
    ReplacementRejected {
        /// Stable rejection.
        rejection: ChoiceRejection,
    },
}

/// One reported single-choice perturbation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Perturbation {
    /// Zero-based choice index.
    pub index: u32,
    /// Original choice, when the index was in range.
    pub original: Option<Choice>,
    /// Replacement choice, when one was valid.
    pub replacement: Option<Choice>,
    /// Observed result.
    pub outcome: PerturbationOutcome,
}

/// Seeded simulator for one subject and scenario.
pub struct Harness<Model, Message, Effect, Fact> {
    subject: SimSubject<Model, Message, Effect, Fact>,
    scenario: Scenario<Message, Fact>,
}

impl<Model, Message, Effect, Fact> Harness<Model, Message, Effect, Fact> {
    /// Creates a harness from a consumer-built subject and finite scenario.
    #[must_use]
    pub const fn new(
        subject: SimSubject<Model, Message, Effect, Fact>,
        scenario: Scenario<Message, Fact>,
    ) -> Self {
        Self { subject, scenario }
    }

    /// Returns the subject.
    #[must_use]
    pub const fn subject(&self) -> &SimSubject<Model, Message, Effect, Fact> {
        &self.subject
    }

    /// Returns the scenario.
    #[must_use]
    pub const fn scenario(&self) -> &Scenario<Message, Fact> {
        &self.scenario
    }

    /// Runs the scenario, drawing every scheduler decision from `seed`.
    #[must_use]
    pub fn run_seeded(&self, seed: u64) -> RunReport<Model>
    where
        Model: Clone,
        Message: Clone,
    {
        let mut machine = Machine::new(&self.subject, &self.scenario);
        let mut rng = SplitMix64::new(seed);
        while machine.stop.is_none() {
            let candidates = machine.candidates();
            if candidates.is_empty() {
                machine.stop = Some(StopReason::Completed);
                break;
            }
            let selected = rng.below(candidates.len());
            let choice = candidates[selected].clone();
            if let Err(rejection) = machine.apply(&choice) {
                machine.stop = Some(StopReason::ChoiceRejected {
                    choice_index: u32::try_from(machine.choices.len()).unwrap_or(u32::MAX),
                    rejection,
                });
            }
        }
        machine.finish()
    }

    /// Replays a recorded choice sequence without a seed.
    #[must_use]
    pub fn replay(&self, choices: &[Choice]) -> RunReport<Model>
    where
        Model: Clone,
        Message: Clone,
    {
        let mut machine = Machine::new(&self.subject, &self.scenario);
        for (index, choice) in choices.iter().enumerate() {
            if machine.stop.is_some() {
                break;
            }
            if let Err(rejection) = machine.apply(choice) {
                machine.stop = Some(StopReason::ChoiceRejected {
                    choice_index: u32::try_from(index).unwrap_or(u32::MAX),
                    rejection,
                });
            }
        }
        if machine.stop.is_none() {
            machine.stop = Some(StopReason::Completed);
        }
        machine.finish()
    }

    /// Replaces one recorded choice with the first valid alternative.
    #[must_use]
    pub fn perturb(&self, choices: &[Choice], index: u32) -> Perturbation
    where
        Model: Clone,
        Message: Clone,
    {
        let index_usize = usize::try_from(index).unwrap_or(usize::MAX);
        let Some(original) = choices.get(index_usize).cloned() else {
            return Perturbation {
                index,
                original: None,
                replacement: None,
                outcome: PerturbationOutcome::IndexOutOfRange,
            };
        };
        let baseline = self.replay(choices);
        let mut machine = Machine::new(&self.subject, &self.scenario);
        for choice in choices.iter().take(index_usize) {
            if let Err(rejection) = machine.apply(choice) {
                return Perturbation {
                    index,
                    original: Some(original),
                    replacement: None,
                    outcome: PerturbationOutcome::PrefixRejected { rejection },
                };
            }
        }
        let Some(replacement) = machine
            .candidates()
            .into_iter()
            .find(|candidate| candidate != &original)
        else {
            return Perturbation {
                index,
                original: Some(original),
                replacement: None,
                outcome: PerturbationOutcome::NoAlternative,
            };
        };
        let mut replaced = choices.to_vec();
        replaced[index_usize] = replacement.clone();
        let report = self.replay(&replaced);
        let outcome = match report.stop {
            StopReason::ChoiceRejected { rejection, .. } => {
                PerturbationOutcome::ReplacementRejected { rejection }
            }
            _ if report.trace_hash == baseline.trace_hash => PerturbationOutcome::Equivalent,
            _ => PerturbationOutcome::TraceChanged {
                original_hash: baseline.trace_hash,
                replacement_hash: report.trace_hash,
            },
        };
        Perturbation {
            index,
            original: Some(original),
            replacement: Some(replacement),
            outcome,
        }
    }
}

struct Machine<'a, Model, Message, Effect, Fact> {
    subject: &'a SimSubject<Model, Message, Effect, Fact>,
    scenario: &'a Scenario<Message, Fact>,
    model: Model,
    clock: u64,
    messages_delivered: Vec<bool>,
    facts_delivered: Vec<bool>,
    ledger: EffectLedger<Effect>,
    choices: Vec<Choice>,
    steps: Vec<StepRecord>,
    clock_advances: Vec<u64>,
    supersessions: Vec<Supersession>,
    violation: Option<InvariantViolation>,
    stop: Option<StopReason>,
}

impl<'a, Model, Message, Effect, Fact> Machine<'a, Model, Message, Effect, Fact>
where
    Model: Clone,
    Message: Clone,
{
    fn new(
        subject: &'a SimSubject<Model, Message, Effect, Fact>,
        scenario: &'a Scenario<Message, Fact>,
    ) -> Self {
        Self {
            subject,
            scenario,
            model: subject.initial().clone(),
            clock: 0,
            messages_delivered: vec![false; scenario.messages.len()],
            facts_delivered: vec![false; scenario.facts.len()],
            ledger: EffectLedger::new(),
            choices: Vec::new(),
            steps: Vec::new(),
            clock_advances: Vec::new(),
            supersessions: Vec::new(),
            violation: None,
            stop: None,
        }
    }

    fn candidates(&self) -> Vec<Choice> {
        let mut candidates = Vec::new();
        for (index, scheduled) in self.scenario.messages.iter().enumerate() {
            if !self.messages_delivered[index] && scheduled.available_at <= self.clock {
                candidates.push(Choice::DeliverMessage {
                    index: u32::try_from(index).unwrap_or(u32::MAX),
                });
            }
        }
        if self.subject.has_fact_adapter() {
            for (index, scheduled) in self.scenario.facts.iter().enumerate() {
                if !self.facts_delivered[index] && scheduled.available_at <= self.clock {
                    candidates.push(Choice::DeliverFact {
                        index: u32::try_from(index).unwrap_or(u32::MAX),
                    });
                }
            }
        }
        for entry in self.ledger.unresolved() {
            for resolution in [
                Resolution::Complete,
                Resolution::Fail {
                    code: "simulated-failure".to_string(),
                },
                Resolution::Cancel,
            ] {
                candidates.push(Choice::ResolveEffect {
                    effect_id: entry.id,
                    generation: entry.generation,
                    resolution,
                });
            }
            for by_effect_id in self.ledger.supersede_candidates(entry.id) {
                candidates.push(Choice::ResolveEffect {
                    effect_id: entry.id,
                    generation: entry.generation,
                    resolution: Resolution::Supersede { by_effect_id },
                });
            }
        }
        let next_tick = self
            .scenario
            .messages
            .iter()
            .enumerate()
            .filter(|(index, scheduled)| {
                !self.messages_delivered[*index] && scheduled.available_at > self.clock
            })
            .map(|(_, scheduled)| scheduled.available_at)
            .chain(
                self.scenario
                    .facts
                    .iter()
                    .enumerate()
                    .filter(|(index, scheduled)| {
                        !self.facts_delivered[*index] && scheduled.available_at > self.clock
                    })
                    .map(|(_, scheduled)| scheduled.available_at),
            )
            .min();
        if let Some(to_tick) = next_tick
            && to_tick <= self.scenario.clock_limit
        {
            candidates.push(Choice::AdvanceClock { to_tick });
        }
        candidates
    }

    fn apply(&mut self, choice: &Choice) -> Result<(), ChoiceRejection> {
        match choice {
            Choice::DeliverMessage { index } => self.deliver_message(*index, choice),
            Choice::DeliverFact { index } => self.deliver_fact(*index, choice),
            Choice::AdvanceClock { to_tick } => {
                self.advance_clock(*to_tick)?;
                self.choices.push(choice.clone());
                self.clock_advances.push(*to_tick);
                Ok(())
            }
            Choice::ResolveEffect {
                effect_id,
                generation,
                resolution,
            } => self.resolve_effect(*effect_id, *generation, resolution, choice),
        }
    }

    fn deliver_message(&mut self, index: u32, choice: &Choice) -> Result<(), ChoiceRejection> {
        let index_usize = usize::try_from(index)
            .map_err(|_| ChoiceRejection::MessageIndexOutOfRange { index })?;
        let scheduled = self
            .scenario
            .messages
            .get(index_usize)
            .ok_or(ChoiceRejection::MessageIndexOutOfRange { index })?;
        if scheduled.available_at > self.clock {
            return Err(ChoiceRejection::MessageNotAvailable {
                index,
                available_at: scheduled.available_at,
                clock: self.clock,
            });
        }
        if self.messages_delivered[index_usize] {
            return Err(ChoiceRejection::MessageAlreadyDelivered { index });
        }
        let message = scheduled.value.clone();
        self.messages_delivered[index_usize] = true;
        self.apply_transition(&message, choice, None, None, false);
        Ok(())
    }

    fn deliver_fact(&mut self, index: u32, choice: &Choice) -> Result<(), ChoiceRejection> {
        let index_usize =
            usize::try_from(index).map_err(|_| ChoiceRejection::FactIndexOutOfRange { index })?;
        let scheduled = self
            .scenario
            .facts
            .get(index_usize)
            .ok_or(ChoiceRejection::FactIndexOutOfRange { index })?;
        if scheduled.available_at > self.clock {
            return Err(ChoiceRejection::FactNotAvailable {
                index,
                available_at: scheduled.available_at,
                clock: self.clock,
            });
        }
        if self.facts_delivered[index_usize] {
            return Err(ChoiceRejection::FactAlreadyDelivered { index });
        }
        let message = self
            .subject
            .fact_message(&scheduled.value)
            .ok_or(ChoiceRejection::MissingFactAdapter)?;
        self.facts_delivered[index_usize] = true;
        self.apply_transition(&message, choice, None, None, false);
        Ok(())
    }

    fn advance_clock(&mut self, to_tick: u64) -> Result<(), ChoiceRejection> {
        if to_tick <= self.clock {
            return Err(ChoiceRejection::ClockNotForward {
                now: self.clock,
                to_tick,
            });
        }
        if to_tick > self.scenario.clock_limit {
            return Err(ChoiceRejection::ClockBeyondLimit {
                to_tick,
                limit: self.scenario.clock_limit,
            });
        }
        self.clock = to_tick;
        Ok(())
    }

    fn resolve_effect(
        &mut self,
        effect_id: u64,
        generation: u64,
        resolution: &Resolution,
        choice: &Choice,
    ) -> Result<(), ChoiceRejection> {
        let (issued_generation, slot, already_superseded) = {
            let entry = self
                .ledger
                .get(effect_id)
                .ok_or(ChoiceRejection::UnknownEffect { effect_id })?;
            if entry.generation != generation {
                return Err(ChoiceRejection::EffectGenerationMismatch {
                    effect_id,
                    expected: entry.generation,
                    actual: generation,
                });
            }
            if entry.resolved {
                return Err(ChoiceRejection::EffectAlreadyResolved { effect_id });
            }
            (entry.generation, entry.slot.clone(), entry.superseded_by)
        };
        let mut superseded_by = already_superseded;
        let outcome = match resolution {
            Resolution::Complete => {
                self.mark_resolved(effect_id);
                EffectOutcome::Completed
            }
            Resolution::Fail { code } => {
                validate_token("effect.failure-code", code)
                    .map_err(|_| ChoiceRejection::InvalidFailureCode)?;
                self.mark_resolved(effect_id);
                EffectOutcome::Failed { code: code.clone() }
            }
            Resolution::Cancel => {
                self.mark_resolved(effect_id);
                EffectOutcome::Cancelled
            }
            Resolution::Supersede { by_effect_id } => {
                let by_generation = {
                    let by = self.ledger.get(*by_effect_id).ok_or(
                        ChoiceRejection::InvalidSupersede {
                            effect_id,
                            by_effect_id: *by_effect_id,
                        },
                    )?;
                    if by.resolved
                        || by.generation <= issued_generation
                        || by.slot.is_none()
                        || by.slot != slot
                    {
                        return Err(ChoiceRejection::InvalidSupersede {
                            effect_id,
                            by_effect_id: *by_effect_id,
                        });
                    }
                    by.generation
                };
                if let Some(existing) = already_superseded
                    && existing != *by_effect_id
                {
                    return Err(ChoiceRejection::InvalidSupersede {
                        effect_id,
                        by_effect_id: *by_effect_id,
                    });
                }
                if let Some(entry) = self.ledger.get_mut(effect_id) {
                    entry.superseded_by = Some(*by_effect_id);
                }
                superseded_by = Some(*by_effect_id);
                EffectOutcome::Superseded { by_generation }
            }
        };
        let stale = superseded_by.is_some() || matches!(&outcome, EffectOutcome::Superseded { .. });
        let (message, label) = {
            let entry = self
                .ledger
                .get(effect_id)
                .ok_or(ChoiceRejection::UnknownEffect { effect_id })?;
            let label = entry.label.clone();
            let delivery = EffectDelivery {
                effect: &entry.effect,
                effect_id,
                generation,
                outcome,
                superseded_by,
            };
            let message = self
                .subject
                .effect_message(delivery)
                .ok_or(ChoiceRejection::MissingEffectAdapter)?;
            (message, label)
        };
        self.apply_transition(&message, choice, Some(effect_id), Some(label), stale);
        Ok(())
    }

    fn mark_resolved(&mut self, effect_id: u64) {
        if let Some(entry) = self.ledger.get_mut(effect_id) {
            entry.resolved = true;
        }
    }

    fn apply_transition(
        &mut self,
        message: &Message,
        choice: &Choice,
        effect_id: Option<u64>,
        effect_label: Option<String>,
        stale_effect: bool,
    ) {
        let generation = self.ledger.begin_generation();
        let transition = self.subject.update(&mut self.model, message);
        let mut superseded = Vec::new();
        for effect in transition.effects {
            let slot = self.subject.effect_slot(&effect);
            let label = self.subject.effect_label(&effect);
            let (_, newly_superseded) = self.ledger.issue(generation, effect, slot, label);
            superseded.extend(newly_superseded);
        }
        self.supersessions.extend(superseded.iter().copied());
        let observation = self.subject.observe(&self.model);
        let step = StepRecord {
            step: u32::try_from(self.steps.len().saturating_add(1)).unwrap_or(u32::MAX),
            clock: self.clock,
            choice: choice.clone(),
            disposition: transition.disposition,
            observation_hash: observation.hash(),
            effect_id,
            effect_label,
            stale_effect,
            superseded,
        };
        self.choices.push(choice.clone());
        self.steps.push(step);
        let failing = self
            .subject
            .invariants()
            .iter()
            .find(|invariant| !invariant.holds(&self.model, &observation))
            .map(|invariant| invariant.id().clone());
        if let Some(invariant_id) = failing {
            let step = u32::try_from(self.steps.len()).unwrap_or(u32::MAX);
            self.violation = Some(InvariantViolation {
                step,
                invariant_id: invariant_id.clone(),
                choices: self.choices.clone(),
            });
            self.stop = Some(StopReason::InvariantViolation { invariant_id, step });
        } else if self.ledger.len() > usize::try_from(self.scenario.max_effects).unwrap_or(0) {
            self.stop = Some(StopReason::EffectBudgetExhausted);
        } else if usize::try_from(self.scenario.max_steps).unwrap_or(0) <= self.steps.len() {
            self.stop = Some(StopReason::StepBudgetExhausted);
        }
    }

    fn finish(self) -> RunReport<Model> {
        let observation = self.subject.observe(&self.model);
        let stop = self.stop.unwrap_or(StopReason::Completed);
        let trace = render_trace(
            self.subject.identity(),
            &self.clock_advances,
            &self.steps,
            &self.supersessions,
            &stop,
            &observation,
        );
        let trace_hash = blake3_hex(&trace);
        RunReport {
            subject: self.subject.identity().clone(),
            choices: self.choices,
            steps: self.steps,
            clock_advances: self.clock_advances,
            supersessions: self.supersessions,
            observation,
            model: self.model,
            violation: self.violation,
            stop,
            trace,
            trace_hash,
        }
    }
}

fn render_trace(
    subject: &SubjectIdentity,
    clock_advances: &[u64],
    steps: &[StepRecord],
    supersessions: &[Supersession],
    stop: &StopReason,
    observation: &Observation,
) -> Vec<u8> {
    use std::fmt::Write as _;
    let mut text = String::new();
    let write_result = writeln!(text, "{TRACE_SCHEMA}");
    debug_assert!(write_result.is_ok());
    let write_result = writeln!(text, "subject {} {}", subject.id(), subject.version());
    debug_assert!(write_result.is_ok());
    for tick in clock_advances {
        let write_result = writeln!(text, "clock-advance {tick}");
        debug_assert!(write_result.is_ok());
    }
    for step in steps {
        let superseded = step
            .superseded
            .iter()
            .map(Supersession::render)
            .collect::<Vec<_>>()
            .join(",");
        let effect = step
            .effect_id
            .map_or_else(String::new, |id| format!("effect {id}"));
        let write_result = writeln!(
            text,
            "step {} clock {} action {} {} {} superseded {} stale {} obs {}",
            step.step,
            step.clock,
            step.choice.render(),
            step.disposition.as_str(),
            effect,
            if superseded.is_empty() {
                "-".to_string()
            } else {
                superseded
            },
            step.stale_effect,
            step.observation_hash,
        );
        debug_assert!(write_result.is_ok());
    }
    for supersession in supersessions {
        let write_result = writeln!(text, "supersession {}", supersession.render());
        debug_assert!(write_result.is_ok());
    }
    let write_result = writeln!(text, "stop {}", stop.render());
    debug_assert!(write_result.is_ok());
    let canonical = observation.canonical_bytes();
    let write_result = writeln!(
        text,
        "final-observation {} bytes {}",
        observation.hash(),
        canonical.len()
    );
    debug_assert!(write_result.is_ok());
    let mut bytes = text.into_bytes();
    bytes.extend_from_slice(&canonical);
    bytes
}

impl Supersession {
    fn render(&self) -> String {
        format!(
            "{}@{}->{}@{}",
            self.superseded_id, self.superseded_generation, self.by_id, self.by_generation
        )
    }
}
