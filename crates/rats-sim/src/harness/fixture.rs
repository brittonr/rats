use super::model::{Choice, InvariantId, Resolution, SubjectIdentity, validate_token};
use super::scheduler::{ChoiceRejection, Harness, RunReport, StopReason};

/// Current version of the text replay fixture schema.
pub const FIXTURE_SCHEMA_VERSION: u32 = 1;

const FIXTURE_HEADER: &str = "rats-sim-fixture";
const MAX_FIXTURE_CHOICES: u32 = 100_000;

/// Versioned replay fixture emitted from a shrunk failing run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fixture {
    /// Schema version.
    pub schema: u32,
    /// Subject identity.
    pub subject: SubjectIdentity,
    /// Invariant expected to fail.
    pub invariant: InvariantId,
    /// BLAKE3 hash of the observation trace.
    pub trace_hash: String,
    /// Choice sequence that reproduces the failure.
    pub choices: Vec<Choice>,
}

impl Fixture {
    /// Creates a fixture from a run that stopped on an invariant violation.
    ///
    /// # Errors
    ///
    /// Returns [`FixtureError::NotFailing`] when the report has no violation.
    pub fn from_failure<Model>(report: &RunReport<Model>) -> Result<Self, FixtureError> {
        let violation = report.violation.as_ref().ok_or(FixtureError::NotFailing)?;
        Ok(Self {
            schema: FIXTURE_SCHEMA_VERSION,
            subject: report.subject.clone(),
            invariant: violation.invariant_id.clone(),
            trace_hash: report.trace_hash.clone(),
            choices: violation.choices.clone(),
        })
    }

    /// Renders the versioned text fixture.
    #[must_use]
    pub fn render(&self) -> String {
        let mut text = format!("{FIXTURE_HEADER} {}\n", self.schema);
        text.push_str(&format!("subject {}\n", self.subject.id()));
        text.push_str(&format!("subject-version {}\n", self.subject.version()));
        text.push_str(&format!("invariant {}\n", self.invariant));
        text.push_str(&format!("trace {}\n", self.trace_hash));
        text.push_str(&format!("choices {}\n", self.choices.len()));
        for choice in &self.choices {
            text.push_str(&choice.render());
            text.push('\n');
        }
        text
    }

    /// Parses a versioned text fixture, failing closed on unknown syntax.
    ///
    /// # Errors
    ///
    /// Returns a stable [`FixtureError`] naming the schema, line, or field
    /// that failed validation.
    pub fn parse(text: &str) -> Result<Self, FixtureError> {
        let mut lines = text.lines().enumerate();
        let (_, header) = lines.next().ok_or(FixtureError::Malformed {
            line: 1,
            reason: "missing schema header",
        })?;
        let header = header.trim_end_matches('\r');
        let mut header_parts = header.split(' ');
        if header_parts.next() != Some(FIXTURE_HEADER) {
            return Err(FixtureError::Malformed {
                line: 1,
                reason: "unknown fixture header",
            });
        }
        let schema = parse_u32(header_parts.next(), 1, "schema version")?;
        if schema != FIXTURE_SCHEMA_VERSION {
            return Err(FixtureError::Schema {
                expected: FIXTURE_SCHEMA_VERSION,
                actual: schema,
            });
        }
        let subject_id = parse_field(&mut lines, "subject")?;
        let subject_version = parse_field(&mut lines, "subject-version")?;
        let invariant_id = parse_field(&mut lines, "invariant")?;
        let trace_hash = parse_field(&mut lines, "trace")?;
        let choices_line = parse_field(&mut lines, "choices")?;
        let choice_count = parse_u32(Some(&choices_line), 6, "choice count")?;
        if choice_count > MAX_FIXTURE_CHOICES {
            return Err(FixtureError::Malformed {
                line: 6,
                reason: "choice count exceeds the fixture bound",
            });
        }
        let subject = SubjectIdentity::new(subject_id, subject_version).map_err(|_| {
            FixtureError::Malformed {
                line: 2,
                reason: "invalid subject identity",
            }
        })?;
        let invariant = InvariantId::new(invariant_id).map_err(|_| FixtureError::Malformed {
            line: 4,
            reason: "invalid invariant ID",
        })?;
        if trace_hash.len() != 64 || !trace_hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(FixtureError::Malformed {
                line: 5,
                reason: "trace hash must be 64 hexadecimal characters",
            });
        }
        let mut choices = Vec::with_capacity(usize::try_from(choice_count).unwrap_or(0));
        for _ in 0..choice_count {
            let (line_number, line) = lines.next().ok_or(FixtureError::Malformed {
                line: 7,
                reason: "missing choice line",
            })?;
            choices.push(parse_choice(line.trim_end_matches('\r'), line_number)?);
        }
        for (line_number, line) in lines {
            if !line.trim().is_empty() {
                return Err(FixtureError::Malformed {
                    line: u32::try_from(line_number.saturating_add(1)).unwrap_or(u32::MAX),
                    reason: "unexpected trailing content",
                });
            }
        }
        Ok(Self {
            schema,
            subject,
            invariant,
            trace_hash,
            choices,
        })
    }

    /// Replays the fixture and checks subject, invariant, and trace identity.
    ///
    /// The fixture and its backing file are never rewritten by this call.
    ///
    /// # Errors
    ///
    /// Returns a stable [`FixtureError`] when the subject, invariant, choices,
    /// or trace hash differ from the recorded failure.
    pub fn replay<Model, Message, Effect, Fact>(
        &self,
        harness: &Harness<Model, Message, Effect, Fact>,
    ) -> Result<RunReport<Model>, FixtureError>
    where
        Model: Clone,
        Message: Clone,
    {
        if self.schema != FIXTURE_SCHEMA_VERSION {
            return Err(FixtureError::Schema {
                expected: FIXTURE_SCHEMA_VERSION,
                actual: self.schema,
            });
        }
        let expected_subject = harness.subject().identity();
        if expected_subject.id() != self.subject.id()
            || expected_subject.version() != self.subject.version()
        {
            return Err(FixtureError::SubjectMismatch {
                expected: format!("{} {}", self.subject.id(), self.subject.version()),
                actual: format!("{} {}", expected_subject.id(), expected_subject.version()),
            });
        }
        let report = harness.replay(&self.choices);
        if let StopReason::ChoiceRejected { rejection, .. } = &report.stop {
            return Err(FixtureError::ChoiceRejected {
                rejection: rejection.clone(),
            });
        }
        let actual_invariant = report
            .violation
            .as_ref()
            .map(|violation| violation.invariant_id.clone());
        if actual_invariant.as_ref() != Some(&self.invariant) {
            return Err(FixtureError::InvariantMismatch {
                expected: self.invariant.clone(),
                actual: actual_invariant,
            });
        }
        if report.trace_hash != self.trace_hash {
            return Err(FixtureError::TraceHashMismatch {
                expected: self.trace_hash.clone(),
                actual: report.trace_hash,
            });
        }
        Ok(report)
    }
}

/// Stable fixture validation or replay failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixtureError {
    /// The fixture used an unsupported schema version.
    Schema {
        /// Supported version.
        expected: u32,
        /// Version read from the fixture.
        actual: u32,
    },
    /// The fixture text was malformed.
    Malformed {
        /// One-based line number.
        line: u32,
        /// Stable reason.
        reason: &'static str,
    },
    /// The harness subject identity differs from the fixture.
    SubjectMismatch {
        /// Fixture identity.
        expected: String,
        /// Harness identity.
        actual: String,
    },
    /// The run failed a different invariant.
    InvariantMismatch {
        /// Invariant recorded by the fixture.
        expected: InvariantId,
        /// Invariant observed during replay.
        actual: Option<InvariantId>,
    },
    /// The observation trace hash differs.
    TraceHashMismatch {
        /// Hash recorded by the fixture.
        expected: String,
        /// Hash produced by replay.
        actual: String,
    },
    /// The replay did not fail any invariant.
    NotFailing,
    /// A recorded choice could not be replayed.
    ChoiceRejected {
        /// Stable rejection reason.
        rejection: ChoiceRejection,
    },
}

impl std::fmt::Display for FixtureError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Schema { expected, actual } => {
                write!(
                    formatter,
                    "unsupported fixture schema {actual}; expected {expected}"
                )
            }
            Self::Malformed { line, reason } => {
                write!(formatter, "fixture line {line}: {reason}")
            }
            Self::SubjectMismatch { expected, actual } => {
                write!(
                    formatter,
                    "fixture subject {expected} does not match {actual}"
                )
            }
            Self::InvariantMismatch { expected, actual } => write!(
                formatter,
                "fixture invariant {expected} did not fail; observed {}",
                actual
                    .as_ref()
                    .map_or_else(|| "no violation".to_string(), ToString::to_string)
            ),
            Self::TraceHashMismatch { expected, actual } => {
                write!(
                    formatter,
                    "trace hash mismatch: expected {expected}, actual {actual}"
                )
            }
            Self::NotFailing => formatter.write_str("run did not fail an invariant"),
            Self::ChoiceRejected { rejection } => {
                write!(formatter, "fixture choice rejected: {rejection}")
            }
        }
    }
}

impl std::error::Error for FixtureError {}

fn parse_field<'a>(
    lines: &mut impl Iterator<Item = (usize, &'a str)>,
    name: &'static str,
) -> Result<String, FixtureError> {
    let (line_number, line) = lines.next().ok_or(FixtureError::Malformed {
        line: 1,
        reason: "missing fixture field",
    })?;
    let line = line.trim_end_matches('\r');
    let Some(value) = line
        .strip_prefix(name)
        .and_then(|rest| rest.strip_prefix(' '))
    else {
        return Err(FixtureError::Malformed {
            line: u32::try_from(line_number.saturating_add(1)).unwrap_or(u32::MAX),
            reason: "unexpected fixture field",
        });
    };
    validate_token(name_field(name), value).map_err(|_| FixtureError::Malformed {
        line: u32::try_from(line_number.saturating_add(1)).unwrap_or(u32::MAX),
        reason: "invalid fixture token",
    })?;
    Ok(value.to_string())
}

const fn name_field(name: &'static str) -> &'static str {
    name
}

fn parse_u32(value: Option<&str>, line: u32, reason: &'static str) -> Result<u32, FixtureError> {
    value
        .ok_or(FixtureError::Malformed { line, reason })?
        .parse()
        .map_err(|_| FixtureError::Malformed { line, reason })
}

fn parse_u64(value: &str, line: u32, reason: &'static str) -> Result<u64, FixtureError> {
    value
        .parse()
        .map_err(|_| FixtureError::Malformed { line, reason })
}

fn parse_choice(line: &str, line_number: usize) -> Result<Choice, FixtureError> {
    let malformed = |reason: &'static str| FixtureError::Malformed {
        line: u32::try_from(line_number.saturating_add(1)).unwrap_or(u32::MAX),
        reason,
    };
    let mut parts = line.split(' ');
    match parts.next() {
        Some("message") => {
            let index = parse_u32(parts.next(), 7, "message index")
                .map_err(|_| malformed("invalid message choice"))?;
            if parts.next().is_some() {
                return Err(malformed("trailing message choice fields"));
            }
            Ok(Choice::DeliverMessage { index })
        }
        Some("fact") => {
            let index = parse_u32(parts.next(), 7, "fact index")
                .map_err(|_| malformed("invalid fact choice"))?;
            if parts.next().is_some() {
                return Err(malformed("trailing fact choice fields"));
            }
            Ok(Choice::DeliverFact { index })
        }
        Some("clock") => {
            let to_tick = parse_u64(
                parts
                    .next()
                    .ok_or_else(|| malformed("missing clock tick"))?,
                7,
                "clock tick",
            )
            .map_err(|_| malformed("invalid clock choice"))?;
            if parts.next().is_some() {
                return Err(malformed("trailing clock choice fields"));
            }
            Ok(Choice::AdvanceClock { to_tick })
        }
        Some("resolve") => {
            let effect_id = parse_u64(
                parts
                    .next()
                    .ok_or_else(|| malformed("missing effect identity"))?,
                7,
                "effect identity",
            )
            .map_err(|_| malformed("invalid effect identity"))?;
            let generation = parse_u64(
                parts
                    .next()
                    .ok_or_else(|| malformed("missing effect generation"))?,
                7,
                "effect generation",
            )
            .map_err(|_| malformed("invalid effect generation"))?;
            let resolution = match parts.next() {
                Some("complete") => Resolution::Complete,
                Some("cancel") => Resolution::Cancel,
                Some("fail") => {
                    let code = parts
                        .next()
                        .ok_or_else(|| malformed("missing failure code"))?;
                    validate_token("effect.failure-code", code)
                        .map_err(|_| malformed("invalid failure code"))?;
                    Resolution::Fail {
                        code: code.to_string(),
                    }
                }
                Some("supersede") => {
                    let by_effect_id = parse_u64(
                        parts
                            .next()
                            .ok_or_else(|| malformed("missing superseding effect"))?,
                        7,
                        "superseding effect",
                    )
                    .map_err(|_| malformed("invalid superseding effect"))?;
                    Resolution::Supersede { by_effect_id }
                }
                _ => return Err(malformed("unknown effect resolution")),
            };
            if parts.next().is_some() {
                return Err(malformed("trailing resolution fields"));
            }
            Ok(Choice::ResolveEffect {
                effect_id,
                generation,
                resolution,
            })
        }
        _ => Err(malformed("unknown choice")),
    }
}

/// Replay budget for shrinking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShrinkBudget {
    /// Maximum candidate replays, including the initial confirmation.
    pub max_replays: u32,
}

impl Default for ShrinkBudget {
    fn default() -> Self {
        Self { max_replays: 256 }
    }
}

/// Result of shrinking a failing run.
#[derive(Debug, Clone)]
pub struct ShrinkOutcome<Model> {
    /// Best fixture found.
    pub fixture: Fixture,
    /// Run for the best fixture.
    pub report: RunReport<Model>,
    /// Candidate replays consumed.
    pub replays: u32,
    /// True when the replay budget stopped minimization early.
    pub budget_exhausted: bool,
}

/// Shrinking could not start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShrinkError;

impl std::fmt::Display for ShrinkError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("shrink requires a failing run")
    }
}

impl std::error::Error for ShrinkError {}

/// Shrinks a failing choice sequence while requiring the same invariant.
///
/// # Errors
///
/// Returns [`ShrinkError`] when `failure` stopped without a violation.
pub fn shrink<Model, Message, Effect, Fact>(
    harness: &Harness<Model, Message, Effect, Fact>,
    failure: &RunReport<Model>,
    budget: ShrinkBudget,
) -> Result<ShrinkOutcome<Model>, ShrinkError>
where
    Model: Clone,
    Message: Clone,
{
    let expected = failure
        .violation
        .as_ref()
        .ok_or(ShrinkError)?
        .invariant_id
        .clone();
    let mut shrinker = Shrinker {
        harness,
        expected,
        budget,
        replays: 0,
        exhausted: false,
    };
    let mut best_choices = failure.choices.clone();
    let mut best_report = shrinker.accept_or_keep(&best_choices);
    let mut chunk_count = 2_usize;
    while best_choices.len() > 1 && !shrinker.exhausted {
        let chunk_size = best_choices.len().div_ceil(chunk_count);
        let mut reduced = false;
        let mut start = 0_usize;
        while start < best_choices.len() {
            let end = (start + chunk_size).min(best_choices.len());
            let mut candidate = best_choices.clone();
            candidate.drain(start..end);
            if let Some(report) = shrinker.try_choices(&candidate) {
                best_choices = candidate;
                best_report = report;
                reduced = true;
                break;
            }
            if shrinker.exhausted {
                break;
            }
            start = end;
        }
        if shrinker.exhausted {
            break;
        }
        if reduced {
            chunk_count = chunk_count.saturating_sub(1).max(2);
        } else if chunk_count >= best_choices.len() {
            break;
        } else {
            chunk_count = (chunk_count * 2).min(best_choices.len());
        }
    }
    loop {
        if shrinker.exhausted {
            break;
        }
        let mut changed = false;
        for index in 0..best_choices.len() {
            let mut candidate = best_choices.clone();
            candidate.remove(index);
            if let Some(report) = shrinker.try_choices(&candidate) {
                best_choices = candidate;
                best_report = report;
                changed = true;
                break;
            }
            if shrinker.exhausted {
                break;
            }
        }
        if changed {
            continue;
        }
        for index in 0..best_choices.len() {
            for replacement in simplification_candidates(&best_choices[index]) {
                let mut candidate = best_choices.clone();
                candidate[index] = replacement;
                if let Some(report) = shrinker.try_choices(&candidate) {
                    best_choices = candidate;
                    best_report = report;
                    changed = true;
                    break;
                }
                if shrinker.exhausted {
                    break;
                }
            }
            if changed || shrinker.exhausted {
                break;
            }
        }
        if !changed || shrinker.exhausted {
            break;
        }
    }
    let fixture = Fixture::from_failure(&best_report).map_err(|_| ShrinkError)?;
    Ok(ShrinkOutcome {
        fixture,
        report: best_report,
        replays: shrinker.replays,
        budget_exhausted: shrinker.exhausted,
    })
}

fn simplification_candidates(choice: &Choice) -> Vec<Choice> {
    match choice {
        Choice::DeliverMessage { index } if *index > 0 => {
            vec![Choice::DeliverMessage { index: 0 }]
        }
        Choice::DeliverFact { index } if *index > 0 => {
            vec![Choice::DeliverFact { index: 0 }]
        }
        Choice::ResolveEffect {
            effect_id,
            generation,
            resolution,
        } if *resolution != Resolution::Complete => vec![Choice::ResolveEffect {
            effect_id: *effect_id,
            generation: *generation,
            resolution: Resolution::Complete,
        }],
        _ => Vec::new(),
    }
}

struct Shrinker<'a, Model, Message, Effect, Fact> {
    harness: &'a Harness<Model, Message, Effect, Fact>,
    expected: InvariantId,
    budget: ShrinkBudget,
    replays: u32,
    exhausted: bool,
}

impl<Model, Message, Effect, Fact> Shrinker<'_, Model, Message, Effect, Fact>
where
    Model: Clone,
    Message: Clone,
{
    fn accept_or_keep(&mut self, choices: &[Choice]) -> RunReport<Model> {
        self.try_choices(choices)
            .unwrap_or_else(|| self.harness.replay(choices))
    }

    fn try_choices(&mut self, choices: &[Choice]) -> Option<RunReport<Model>> {
        if self.replays >= self.budget.max_replays {
            self.exhausted = true;
            return None;
        }
        self.replays = self.replays.saturating_add(1);
        let report = self.harness.replay(choices);
        let same = report
            .violation
            .as_ref()
            .is_some_and(|violation| violation.invariant_id == self.expected);
        same.then_some(report)
    }
}
