//! Versioned replay fixtures for pure TEA subjects driven by encoded inputs.
//!
//! A replay fixture records one opaque encoded input per step, the BLAKE3 hash
//! of the initial observation and of every step observation, and a BLAKE3 hash
//! over the canonical observation trace. Consumers supply their own dispatch and
//! observation closures; this module executes no effect, stores no model, and
//! owns no application type.

use std::fmt::Write as _;

use ratcore::hash::blake3_hex;

use crate::harness::{SubjectError, SubjectIdentity};

/// Current version of the replay fixture schema.
pub const REPLAY_SCHEMA_VERSION: u32 = 1;

const REPLAY_HEADER: &str = "rats-sim-replay";
const MAX_REPLAY_INPUTS: usize = 100_000;

/// Versioned replay fixture shared by every surface of one subject.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayFixture {
    schema: u32,
    subject: SubjectIdentity,
    initial: String,
    inputs: Vec<String>,
    steps: Vec<String>,
    trace: String,
}

impl ReplayFixture {
    /// Builds a fixture from the canonical inputs and observations.
    ///
    /// # Errors
    ///
    /// Returns [`ReplayFixtureError::Malformed`] when an input contains a line
    /// break, is empty, or the step count exceeds the fixture bound.
    pub fn from_observations(
        subject: SubjectIdentity,
        inputs: Vec<String>,
        initial: &str,
        steps: &[String],
    ) -> Result<Self, ReplayFixtureError> {
        if inputs.len() > MAX_REPLAY_INPUTS {
            return Err(ReplayFixtureError::Malformed {
                line: 6,
                reason: "input count exceeds the fixture bound",
            });
        }
        for (index, input) in inputs.iter().enumerate() {
            if input.is_empty() {
                return Err(ReplayFixtureError::Malformed {
                    line: u32::try_from(index + 7).unwrap_or(u32::MAX),
                    reason: "input must not be empty",
                });
            }
            if input.contains('\n') || input.contains('\r') {
                return Err(ReplayFixtureError::Malformed {
                    line: u32::try_from(index + 7).unwrap_or(u32::MAX),
                    reason: "input must not contain a line break",
                });
            }
        }
        if steps.len() != inputs.len() {
            return Err(ReplayFixtureError::StepCount {
                expected: inputs.len(),
                actual: steps.len(),
            });
        }
        let initial_hash = observation_hash(initial);
        let step_hashes = steps
            .iter()
            .map(|step| observation_hash(step))
            .collect::<Vec<_>>();
        let trace = trace_hash(&initial_hash, &step_hashes);
        Ok(Self {
            schema: REPLAY_SCHEMA_VERSION,
            subject,
            initial: initial_hash,
            inputs,
            steps: step_hashes,
            trace,
        })
    }

    /// Returns the subject identity recorded by the fixture.
    #[must_use]
    pub fn subject(&self) -> &SubjectIdentity {
        &self.subject
    }

    /// Returns the encoded input for every step.
    #[must_use]
    pub fn inputs(&self) -> &[String] {
        &self.inputs
    }

    /// Returns the initial observation hash.
    #[must_use]
    pub fn initial_hash(&self) -> &str {
        &self.initial
    }

    /// Returns the observation hash for every step.
    #[must_use]
    pub fn step_hashes(&self) -> &[String] {
        &self.steps
    }

    /// Returns the hash over the canonical observation trace.
    #[must_use]
    pub fn trace_hash(&self) -> &str {
        &self.trace
    }

    /// Renders the versioned text fixture.
    #[must_use]
    pub fn render(&self) -> String {
        let mut text = format!("{REPLAY_HEADER} {}\n", self.schema);
        let _ = writeln!(text, "subject {}", self.subject.id());
        let _ = writeln!(text, "subject-version {}", self.subject.version());
        let _ = writeln!(text, "initial {}", self.initial);
        let _ = writeln!(text, "inputs {}", self.inputs.len());
        for input in &self.inputs {
            let _ = writeln!(text, "input={input}");
        }
        for (index, step) in self.steps.iter().enumerate() {
            let _ = writeln!(text, "step={:03} {}", index + 1, step);
        }
        let _ = writeln!(text, "trace {}", self.trace);
        text
    }

    /// Parses a versioned text fixture, failing closed on unknown syntax.
    ///
    /// # Errors
    ///
    /// Returns a stable [`ReplayFixtureError`] naming the schema, line, or field
    /// that failed validation.
    pub fn parse(text: &str) -> Result<Self, ReplayFixtureError> {
        let mut lines = text.lines().enumerate();
        let (_, header) = lines.next().ok_or(ReplayFixtureError::Malformed {
            line: 1,
            reason: "missing schema header",
        })?;
        let header = header.trim_end_matches('\r');
        let mut header_parts = header.split(' ');
        if header_parts.next() != Some(REPLAY_HEADER) {
            return Err(ReplayFixtureError::Malformed {
                line: 1,
                reason: "unknown fixture header",
            });
        }
        let schema = parse_u32(header_parts.next(), 1, "schema version")?;
        if schema != REPLAY_SCHEMA_VERSION {
            return Err(ReplayFixtureError::Schema {
                expected: REPLAY_SCHEMA_VERSION,
                actual: schema,
            });
        }
        let subject_id = parse_field(&mut lines, "subject")?;
        let subject_version = parse_field(&mut lines, "subject-version")?;
        let subject = SubjectIdentity::new(subject_id, subject_version).map_err(|_| {
            ReplayFixtureError::Malformed {
                line: 2,
                reason: "invalid subject identity",
            }
        })?;
        let initial = parse_hash_field(&mut lines, "initial", 4)?;
        let inputs_line = parse_field(&mut lines, "inputs")?;
        let input_count = parse_u32(Some(&inputs_line), 5, "input count")?;
        let input_count =
            usize::try_from(input_count).map_err(|_| ReplayFixtureError::Malformed {
                line: 5,
                reason: "input count does not fit in memory",
            })?;
        if input_count > MAX_REPLAY_INPUTS {
            return Err(ReplayFixtureError::Malformed {
                line: 5,
                reason: "input count exceeds the fixture bound",
            });
        }
        let mut inputs = Vec::with_capacity(input_count);
        for _ in 0..input_count {
            let (line_number, line) = lines.next().ok_or(ReplayFixtureError::Malformed {
                line: 6,
                reason: "missing input line",
            })?;
            let line = line.trim_end_matches('\r');
            let Some(input) = line.strip_prefix("input=") else {
                return Err(ReplayFixtureError::Malformed {
                    line: u32::try_from(line_number + 1).unwrap_or(u32::MAX),
                    reason: "input line must start with input=",
                });
            };
            if input.is_empty() {
                return Err(ReplayFixtureError::Malformed {
                    line: u32::try_from(line_number + 1).unwrap_or(u32::MAX),
                    reason: "input must not be empty",
                });
            }
            inputs.push(input.to_string());
        }
        let mut steps = Vec::with_capacity(input_count);
        for index in 0..input_count {
            let (line_number, line) = lines.next().ok_or(ReplayFixtureError::Malformed {
                line: 6,
                reason: "missing step line",
            })?;
            let line = line.trim_end_matches('\r');
            let mut parts = line.split(' ');
            let Some(label) = parts.next() else {
                return Err(ReplayFixtureError::Malformed {
                    line: u32::try_from(line_number + 1).unwrap_or(u32::MAX),
                    reason: "missing step label",
                });
            };
            let expected = format!("step={:03}", index + 1);
            if label != expected {
                return Err(ReplayFixtureError::Malformed {
                    line: u32::try_from(line_number + 1).unwrap_or(u32::MAX),
                    reason: "step label is out of order",
                });
            }
            let hash = parts.next().ok_or(ReplayFixtureError::Malformed {
                line: u32::try_from(line_number + 1).unwrap_or(u32::MAX),
                reason: "missing step hash",
            })?;
            if parts.next().is_some() {
                return Err(ReplayFixtureError::Malformed {
                    line: u32::try_from(line_number + 1).unwrap_or(u32::MAX),
                    reason: "unexpected step content",
                });
            }
            validate_hash(hash, u32::try_from(line_number + 1).unwrap_or(u32::MAX))?;
            steps.push(hash.to_string());
        }
        let trace = parse_hash_field(&mut lines, "trace", 6)?;
        for (line_number, line) in lines {
            if !line.trim().is_empty() {
                return Err(ReplayFixtureError::Malformed {
                    line: u32::try_from(line_number + 1).unwrap_or(u32::MAX),
                    reason: "unexpected trailing content",
                });
            }
        }
        Ok(Self {
            schema,
            subject,
            initial,
            inputs,
            steps,
            trace,
        })
    }

    /// Verifies observed states against the fixture, naming the first difference.
    ///
    /// # Errors
    ///
    /// Returns [`ReplayFixtureError::SubjectMismatch`],
    /// [`ReplayFixtureError::InitialMismatch`],
    /// [`ReplayFixtureError::StepCount`], or
    /// [`ReplayFixtureError::StepMismatch`] naming the first differing step.
    pub fn verify(
        &self,
        subject: &SubjectIdentity,
        initial: &str,
        steps: &[String],
    ) -> Result<ReplayReport, ReplayFixtureError> {
        if subject.id() != self.subject.id() || subject.version() != self.subject.version() {
            return Err(ReplayFixtureError::SubjectMismatch {
                expected: format!("{} {}", self.subject.id(), self.subject.version()),
                actual: format!("{} {}", subject.id(), subject.version()),
            });
        }
        let recomputed_trace = trace_hash(&self.initial, &self.steps);
        if recomputed_trace != self.trace {
            return Err(ReplayFixtureError::TraceMismatch {
                expected: self.trace.clone(),
                actual: recomputed_trace,
            });
        }
        let actual_initial = observation_hash(initial);
        if actual_initial != self.initial {
            return Err(ReplayFixtureError::InitialMismatch {
                expected: self.initial.clone(),
                actual: actual_initial,
            });
        }
        if steps.len() != self.inputs.len() {
            return Err(ReplayFixtureError::StepCount {
                expected: self.inputs.len(),
                actual: steps.len(),
            });
        }
        let mut actual_hashes = Vec::with_capacity(steps.len());
        for (index, step) in steps.iter().enumerate() {
            let actual = observation_hash(step);
            let expected = &self.steps[index];
            if &actual != expected {
                return Err(ReplayFixtureError::StepMismatch {
                    step: index + 1,
                    expected: expected.clone(),
                    actual,
                });
            }
            actual_hashes.push(actual);
        }
        Ok(ReplayReport {
            initial: actual_initial,
            steps: actual_hashes,
            trace: recomputed_trace,
        })
    }
}

/// Verified observation hashes produced by one replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayReport {
    initial: String,
    steps: Vec<String>,
    trace: String,
}

impl ReplayReport {
    /// Returns the initial observation hash.
    #[must_use]
    pub fn initial_hash(&self) -> &str {
        &self.initial
    }

    /// Returns the observation hash for every step.
    #[must_use]
    pub fn step_hashes(&self) -> &[String] {
        &self.steps
    }

    /// Returns the hash over the canonical observation trace.
    #[must_use]
    pub fn trace_hash(&self) -> &str {
        &self.trace
    }
}

/// Stable replay fixture validation or verification failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplayFixtureError {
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
    /// The subject identity differs from the fixture.
    SubjectMismatch {
        /// Fixture identity.
        expected: String,
        /// Observed identity.
        actual: String,
    },
    /// The initial observation hash differs.
    InitialMismatch {
        /// Fixture hash.
        expected: String,
        /// Observed hash.
        actual: String,
    },
    /// The observation count differs from the input count.
    StepCount {
        /// Fixture count.
        expected: usize,
        /// Observed count.
        actual: usize,
    },
    /// The observation at one step differs.
    StepMismatch {
        /// One-based step index.
        step: usize,
        /// Fixture hash.
        expected: String,
        /// Observed hash.
        actual: String,
    },
    /// The fixture's own trace hash is inconsistent with its step hashes.
    TraceMismatch {
        /// Recorded hash.
        expected: String,
        /// Recomputed hash.
        actual: String,
    },
}

impl std::fmt::Display for ReplayFixtureError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Schema { expected, actual } => {
                write!(
                    formatter,
                    "unsupported replay schema {actual}; expected {expected}"
                )
            }
            Self::Malformed { line, reason } => {
                write!(formatter, "replay fixture line {line}: {reason}")
            }
            Self::SubjectMismatch { expected, actual } => write!(
                formatter,
                "replay subject {expected} does not match {actual}"
            ),
            Self::InitialMismatch { expected, actual } => write!(
                formatter,
                "replay initial observation expected={expected} actual={actual}"
            ),
            Self::StepCount { expected, actual } => write!(
                formatter,
                "replay observation count expected={expected} actual={actual}"
            ),
            Self::StepMismatch {
                step,
                expected,
                actual,
            } => write!(
                formatter,
                "replay step={step:03} expected={expected} actual={actual}"
            ),
            Self::TraceMismatch { expected, actual } => write!(
                formatter,
                "replay trace expected={expected} actual={actual}"
            ),
        }
    }
}

impl std::error::Error for ReplayFixtureError {}

/// Converts a subject construction failure into a fixture failure.
impl From<SubjectError> for ReplayFixtureError {
    fn from(error: SubjectError) -> Self {
        Self::Malformed {
            line: 2,
            reason: match error {
                SubjectError::EmptyToken { .. } => "subject identity is empty",
                SubjectError::InvalidToken { .. } => "subject identity contains whitespace",
                SubjectError::DuplicateInvariant { .. } => "subject identity is duplicated",
            },
        }
    }
}

fn observation_hash(observation: &str) -> String {
    blake3_hex(observation.as_bytes())
}

fn trace_hash(initial: &str, steps: &[String]) -> String {
    let mut trace = format!("initial={initial}\n");
    for (index, step) in steps.iter().enumerate() {
        let _ = writeln!(trace, "step={:03} {step}", index + 1);
    }
    blake3_hex(trace.as_bytes())
}

fn parse_field<'a>(
    lines: &mut impl Iterator<Item = (usize, &'a str)>,
    name: &str,
) -> Result<String, ReplayFixtureError> {
    let (line_number, line) = lines.next().ok_or(ReplayFixtureError::Malformed {
        line: 1,
        reason: "missing field line",
    })?;
    let line = line.trim_end_matches('\r');
    let prefix = format!("{name} ");
    let Some(value) = line.strip_prefix(&prefix) else {
        return Err(ReplayFixtureError::Malformed {
            line: u32::try_from(line_number + 1).unwrap_or(u32::MAX),
            reason: "field line has the wrong name",
        });
    };
    if value.is_empty() {
        return Err(ReplayFixtureError::Malformed {
            line: u32::try_from(line_number + 1).unwrap_or(u32::MAX),
            reason: "field value is empty",
        });
    }
    Ok(value.to_string())
}

fn parse_hash_field<'a>(
    lines: &mut impl Iterator<Item = (usize, &'a str)>,
    name: &str,
    fallback_line: u32,
) -> Result<String, ReplayFixtureError> {
    let (line_number, line) = lines.next().ok_or(ReplayFixtureError::Malformed {
        line: fallback_line,
        reason: "missing hash field",
    })?;
    let line = line.trim_end_matches('\r');
    let prefix = format!("{name} ");
    let Some(hash) = line.strip_prefix(&prefix) else {
        return Err(ReplayFixtureError::Malformed {
            line: u32::try_from(line_number + 1).unwrap_or(u32::MAX),
            reason: "hash field has the wrong name",
        });
    };
    validate_hash(hash, u32::try_from(line_number + 1).unwrap_or(u32::MAX))?;
    Ok(hash.to_string())
}

fn validate_hash(hash: &str, line: u32) -> Result<(), ReplayFixtureError> {
    if hash.len() != 64 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(ReplayFixtureError::Malformed {
            line,
            reason: "hash must be 64 hexadecimal characters",
        });
    }
    Ok(())
}

fn parse_u32(
    value: Option<&str>,
    line: u32,
    reason: &'static str,
) -> Result<u32, ReplayFixtureError> {
    let value = value.ok_or(ReplayFixtureError::Malformed { line, reason })?;
    value
        .parse()
        .map_err(|_| ReplayFixtureError::Malformed { line, reason })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn subject() -> SubjectIdentity {
        SubjectIdentity::new("workbench.cross-surface", "v1").expect("subject")
    }

    fn fixture() -> ReplayFixture {
        ReplayFixture::from_observations(
            subject(),
            vec!["key:tab".to_string(), "text:dock".to_string()],
            "state=initial rendered=1,2",
            &[
                "input=key:tab accepted=true state=1 rendered=1,2".to_string(),
                "input=text:dock accepted=true state=2 rendered=2".to_string(),
            ],
        )
        .expect("fixture")
    }

    #[test]
    fn rendered_fixture_round_trips() {
        let fixture = fixture();
        let rendered = fixture.render();
        assert_eq!(ReplayFixture::parse(&rendered).expect("parse"), fixture);
        assert!(rendered.starts_with("rats-sim-replay 1\n"));
        assert!(rendered.contains("subject workbench.cross-surface\n"));
        assert!(rendered.contains("input=key:tab\n"));
        assert!(rendered.contains("step=001 "));
        assert!(rendered.contains("step=002 "));
    }

    #[test]
    fn matching_observations_produce_the_recorded_trace() {
        let fixture = fixture();
        let report = fixture
            .verify(
                &subject(),
                "state=initial rendered=1,2",
                &[
                    "input=key:tab accepted=true state=1 rendered=1,2".to_string(),
                    "input=text:dock accepted=true state=2 rendered=2".to_string(),
                ],
            )
            .expect("verify");
        assert_eq!(report.trace_hash(), fixture.trace_hash());
        assert_eq!(report.step_hashes().len(), 2);
    }

    #[test]
    fn first_differing_step_is_named() {
        let fixture = fixture();
        let error = fixture
            .verify(
                &subject(),
                "state=initial rendered=1,2",
                &[
                    "input=key:tab accepted=true state=1 rendered=1,2".to_string(),
                    "input=text:dock accepted=true state=2 rendered=1,2".to_string(),
                ],
            )
            .expect_err("drift");
        assert!(
            matches!(error, ReplayFixtureError::StepMismatch { step: 2, .. }),
            "{error:?}"
        );
        assert!(error.to_string().contains("step=002"), "{error}");
    }

    #[test]
    fn subject_and_schema_drift_fail_closed() {
        let fixture = fixture();
        let other = SubjectIdentity::new("workbench.other", "v1").expect("subject");
        assert!(matches!(
            fixture.verify(&other, "state=initial rendered=1,2", &[]),
            Err(ReplayFixtureError::SubjectMismatch { .. })
        ));
        let rendered = fixture
            .render()
            .replacen("rats-sim-replay 1", "rats-sim-replay 9", 1);
        assert!(matches!(
            ReplayFixture::parse(&rendered),
            Err(ReplayFixtureError::Schema { actual: 9, .. })
        ));
    }

    #[test]
    fn malformed_inputs_and_hashes_are_rejected() {
        let error = ReplayFixture::from_observations(
            subject(),
            vec!["bad\ninput".to_string()],
            "initial",
            &["step".to_string()],
        )
        .expect_err("line break");
        assert!(matches!(error, ReplayFixtureError::Malformed { .. }));

        let rendered = fixture().render().replacen("input=key:tab", "input=", 1);
        assert!(ReplayFixture::parse(&rendered).is_err());

        let rendered = fixture().render().replacen("trace ", "trace zz", 1);
        assert!(ReplayFixture::parse(&rendered).is_err());

        let rendered = fixture().render().replacen("step=002 ", "step=003 ", 1);
        assert!(ReplayFixture::parse(&rendered).is_err());
    }

    #[test]
    fn inputs_with_spaces_are_preserved() {
        let fixture = ReplayFixture::from_observations(
            subject(),
            vec!["text:hello world".to_string()],
            "initial",
            &["step".to_string()],
        )
        .expect("fixture");
        let parsed = ReplayFixture::parse(&fixture.render()).expect("parse");
        assert_eq!(parsed.inputs(), ["text:hello world".to_string()]);
    }

    #[test]
    fn tampered_trace_hash_is_rejected() {
        let fixture = fixture();
        let rendered = fixture.render();
        let mut tampered = String::new();
        for line in rendered.lines() {
            if line.starts_with("trace ") {
                tampered.push_str("trace ");
                tampered.push_str(&"0".repeat(64));
                tampered.push('\n');
            } else {
                tampered.push_str(line);
                tampered.push('\n');
            }
        }
        let parsed = ReplayFixture::parse(&tampered).expect("parse");
        assert!(matches!(
            parsed.verify(
                &subject(),
                "state=initial rendered=1,2",
                &[
                    "input=key:tab accepted=true state=1 rendered=1,2".to_string(),
                    "input=text:dock accepted=true state=2 rendered=2".to_string(),
                ],
            ),
            Err(ReplayFixtureError::TraceMismatch { .. })
        ));
    }
}
