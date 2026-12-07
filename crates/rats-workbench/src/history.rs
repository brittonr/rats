//! Append-only Workbench session log with pure replay and time travel.
//!
//! Scrubbing rebuilds the model by replaying accepted and rejected inputs from
//! the initial model with the same pure `update`. No effect executes during
//! replay, and the log is never mutated by scrubbing.

use std::fmt::Write as _;

use crate::message::{Diagnostic, DiagnosticCode, Effect, SurfaceInput};
use crate::model::{AppModel, apply_input};
use crate::receipt::{SurfaceReceipt, model_state, receipt_step};

/// Session log schema.
pub const LOG_SCHEMA: &str = "rats-workbench-log-v1";

/// One recorded input and its outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    /// Normalized input.
    pub input: SurfaceInput,
    /// Whether the input was accepted.
    pub accepted: bool,
    /// Effects the transition returned.
    pub effects: Vec<Effect>,
    /// Diagnostics the transition returned.
    pub diagnostics: Vec<Diagnostic>,
}

/// Session mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionMode {
    /// Live dispatch is allowed.
    Live,
    /// Replay at a fixed step; new input is rejected.
    Scrubbed(usize),
}

/// Result of a live dispatch, scrub, or branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionTransition {
    /// Whether the input or scrub was accepted.
    pub accepted: bool,
    /// Effects a live shell should execute.
    pub effects: Vec<Effect>,
    /// Diagnostics.
    pub diagnostics: Vec<Diagnostic>,
    /// Whether effects executed inside this transition (always false).
    pub effects_run: bool,
    /// Mode after the transition.
    pub mode: SessionMode,
}

/// Parse or replay failure for exported sessions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryError {
    detail: String,
}

impl HistoryError {
    fn new(detail: impl Into<String>) -> Self {
        Self {
            detail: detail.into(),
        }
    }

    /// Returns the failure detail.
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

impl std::fmt::Display for HistoryError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.detail)
    }
}

impl std::error::Error for HistoryError {}

/// One authoritative live model plus its append-only log.
#[derive(Debug, Clone)]
pub struct Session {
    initial: AppModel,
    model: AppModel,
    log: Vec<LogEntry>,
    mode: SessionMode,
}

impl Session {
    /// Starts a live session from the built-in initial model.
    #[must_use]
    pub fn new() -> Self {
        let model = AppModel::new();
        Self {
            initial: model.clone(),
            model,
            log: Vec::new(),
            mode: SessionMode::Live,
        }
    }

    /// Returns the model currently on display.
    #[must_use]
    pub fn model(&self) -> &AppModel {
        &self.model
    }

    /// Returns the initial model.
    #[must_use]
    pub fn initial(&self) -> &AppModel {
        &self.initial
    }

    /// Returns the log.
    #[must_use]
    pub fn log(&self) -> &[LogEntry] {
        &self.log
    }

    /// Returns the live mode.
    #[must_use]
    pub const fn mode(&self) -> SessionMode {
        self.mode
    }

    /// Returns the log length.
    #[must_use]
    pub fn len(&self) -> usize {
        self.log.len()
    }

    /// Returns true when no input has been recorded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.log.is_empty()
    }

    /// Replays the log into the canonical cross-surface receipt.
    ///
    /// The receipt contains the fixed initial state and one step per accepted
    /// or rejected log entry, exactly as a live shell would record it.
    #[must_use]
    pub fn receipt(&self) -> SurfaceReceipt {
        let mut model = self.initial.clone();
        let initial = model_state(&model);
        let mut steps = Vec::with_capacity(self.log.len());
        for (index, entry) in self.log.iter().enumerate() {
            let transition = apply_input(&mut model, entry.input.clone());
            steps.push(receipt_step(
                index + 1,
                &entry.input.encode(),
                &transition,
                &model,
            ));
        }
        SurfaceReceipt { initial, steps }
    }

    /// Dispatches one input in live mode and appends it to the log.
    pub fn dispatch(&mut self, input: SurfaceInput) -> SessionTransition {
        if let SessionMode::Scrubbed(step) = self.mode {
            return SessionTransition {
                accepted: false,
                effects: Vec::new(),
                diagnostics: vec![Diagnostic::new(
                    DiagnosticCode::Scrubbed,
                    format!("step={step}"),
                )],
                effects_run: false,
                mode: self.mode,
            };
        }
        let transition = apply_input(&mut self.model, input.clone());
        self.log.push(LogEntry {
            input,
            accepted: transition.accepted,
            effects: transition.effects.clone(),
            diagnostics: transition.diagnostics.clone(),
        });
        SessionTransition {
            accepted: transition.accepted,
            effects: transition.effects,
            diagnostics: transition.diagnostics,
            effects_run: false,
            mode: self.mode,
        }
    }

    /// Replays the first `step` log entries from the initial model.
    pub fn scrub_to(&mut self, step: usize) -> SessionTransition {
        if step > self.log.len() {
            return SessionTransition {
                accepted: false,
                effects: Vec::new(),
                diagnostics: vec![Diagnostic::new(
                    DiagnosticCode::MalformedHistory,
                    format!("step={step} log={}", self.log.len()),
                )],
                effects_run: false,
                mode: self.mode,
            };
        }
        let mut model = self.initial.clone();
        for (index, entry) in self.log.iter().take(step).enumerate() {
            let transition = apply_input(&mut model, entry.input.clone());
            if transition.accepted != entry.accepted {
                return SessionTransition {
                    accepted: false,
                    effects: Vec::new(),
                    diagnostics: vec![Diagnostic::new(
                        DiagnosticCode::MalformedHistory,
                        format!("step={} acceptance diverged", index + 1),
                    )],
                    effects_run: false,
                    mode: self.mode,
                };
            }
            if transition.effects != entry.effects {
                return SessionTransition {
                    accepted: false,
                    effects: Vec::new(),
                    diagnostics: vec![Diagnostic::new(
                        DiagnosticCode::MalformedHistory,
                        format!("step={} effect diverged", index + 1),
                    )],
                    effects_run: false,
                    mode: self.mode,
                };
            }
        }
        self.model = model;
        self.mode = SessionMode::Scrubbed(step);
        SessionTransition {
            accepted: true,
            effects: Vec::new(),
            diagnostics: Vec::new(),
            effects_run: false,
            mode: self.mode,
        }
    }

    /// Replays the whole log and returns to live mode.
    pub fn return_to_live(&mut self) -> SessionTransition {
        let step = self.log.len();
        let transition = self.replay_into(step);
        if transition.accepted {
            self.mode = SessionMode::Live;
        }
        SessionTransition {
            mode: self.mode,
            ..transition
        }
    }

    /// Truncates the log at the scrub cursor and returns to live mode.
    pub fn branch_here(&mut self) -> SessionTransition {
        let SessionMode::Scrubbed(step) = self.mode else {
            return SessionTransition {
                accepted: false,
                effects: Vec::new(),
                diagnostics: vec![Diagnostic::new(
                    DiagnosticCode::WrongPanel,
                    "branch requires scrub mode",
                )],
                effects_run: false,
                mode: self.mode,
            };
        };
        self.log.truncate(step);
        self.mode = SessionMode::Live;
        SessionTransition {
            accepted: true,
            effects: Vec::new(),
            diagnostics: Vec::new(),
            effects_run: false,
            mode: self.mode,
        }
    }

    fn replay_into(&mut self, step: usize) -> SessionTransition {
        let mut model = self.initial.clone();
        for entry in self.log.iter().take(step) {
            let transition = apply_input(&mut model, entry.input.clone());
            if !transition.accepted {
                return SessionTransition {
                    accepted: false,
                    effects: Vec::new(),
                    diagnostics: transition.diagnostics,
                    effects_run: false,
                    mode: self.mode,
                };
            }
        }
        self.model = model;
        SessionTransition {
            accepted: true,
            effects: Vec::new(),
            diagnostics: Vec::new(),
            effects_run: false,
            mode: SessionMode::Live,
        }
    }

    /// Exports the log as a canonical fixture.
    #[must_use]
    pub fn export(&self) -> String {
        let mut text = String::new();
        let _ = writeln!(text, "schema={LOG_SCHEMA}");
        for entry in &self.log {
            let _ = writeln!(text, "input={}", entry.input.encode());
        }
        text
    }

    /// Imports a canonical fixture and replays it without executing effects.
    ///
    /// # Errors
    ///
    /// Returns [`HistoryError`] when the schema or an input line is malformed.
    pub fn import(text: &str) -> Result<Self, HistoryError> {
        let mut session = Self::new();
        let mut lines = text.lines();
        let Some(schema) = lines.next() else {
            return Err(HistoryError::new("empty session log"));
        };
        if schema != format!("schema={LOG_SCHEMA}") {
            return Err(HistoryError::new(format!("unsupported schema: {schema}")));
        }
        for (index, line) in lines.enumerate() {
            let Some(encoded) = line.strip_prefix("input=") else {
                return Err(HistoryError::new(format!(
                    "line {} is not an input",
                    index + 2
                )));
            };
            let input = SurfaceInput::decode(encoded)
                .map_err(|error| HistoryError::new(format!("line {}: {error}", index + 2)))?;
            let _ = session.dispatch(input);
        }
        Ok(session)
    }

    /// Returns the canonical model state.
    #[must_use]
    pub fn state(&self) -> String {
        model_state(&self.model)
    }
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::{fixture_inputs, reference_receipt};
    use crate::message::{KeyModifier, SurfaceKey, SurfaceKeyCode};

    fn two_hundred_inputs() -> Vec<SurfaceInput> {
        let mut inputs = Vec::new();
        for index in 0..200_u32 {
            let input = match index % 5 {
                0 => SurfaceInput::Key(SurfaceKey::plain(SurfaceKeyCode::Down)),
                1 => SurfaceInput::Key(SurfaceKey::plain(SurfaceKeyCode::PageDown)),
                2 => SurfaceInput::Key(SurfaceKey::plain(SurfaceKeyCode::Up)),
                3 => SurfaceInput::Key(SurfaceKey::new(
                    SurfaceKeyCode::Character('t'),
                    &[KeyModifier::Control],
                )),
                _ => SurfaceInput::Noop,
            };
            inputs.push(input);
        }
        inputs
    }

    #[test]
    fn scrub_forward_matches_live_at_every_checked_step() {
        let mut session = Session::new();
        let mut states = Vec::new();
        for input in two_hundred_inputs() {
            let transition = session.dispatch(input);
            assert!(transition.accepted);
            states.push(session.state());
        }
        let transition = session.scrub_to(120);
        assert!(transition.accepted);
        assert!(!transition.effects_run);
        assert!(transition.effects.is_empty());
        assert_eq!(session.state(), states[119]);
        let transition = session.scrub_to(200);
        assert!(transition.accepted);
        assert_eq!(session.state(), states[199]);
        assert_eq!(session.model().revision(), 200);
    }

    #[test]
    fn session_receipt_matches_the_model_reference() {
        let mut session = Session::new();
        for input in fixture_inputs() {
            let _ = session.dispatch(input);
        }
        let receipt = session.receipt();
        assert_eq!(receipt.steps.len(), fixture_inputs().len());
        assert_eq!(
            crate::compare_receipts("session", &receipt, &reference_receipt()),
            Ok(())
        );
        let mut restored = Session::new();
        for input in fixture_inputs() {
            let _ = restored.dispatch(input);
        }
        assert_eq!(restored.receipt().render(), receipt.render());
    }

    #[test]
    fn input_while_scrubbed_is_rejected_and_does_not_append() {
        let mut session = Session::new();
        for input in two_hundred_inputs().into_iter().take(30) {
            let _ = session.dispatch(input);
        }
        let _ = session.scrub_to(10);
        let length = session.len();
        let transition = session.dispatch(SurfaceInput::Noop);
        assert!(!transition.accepted);
        assert_eq!(transition.diagnostics[0].code(), DiagnosticCode::Scrubbed);
        assert_eq!(session.len(), length);
    }

    #[test]
    fn export_import_reproduces_the_live_state() {
        let mut session = Session::new();
        for input in fixture_inputs() {
            let _ = session.dispatch(input);
        }
        let exported = session.export();
        let imported = Session::import(&exported).expect("import");
        assert_eq!(imported.state(), session.state());
        assert_eq!(imported.export(), exported);
        assert!(imported.log().iter().all(|entry| entry.effects.len() <= 1));
    }

    #[test]
    fn branch_truncates_the_log_and_returns_to_live() {
        let mut session = Session::new();
        for input in two_hundred_inputs().into_iter().take(40) {
            let _ = session.dispatch(input);
        }
        let _ = session.scrub_to(12);
        let transition = session.branch_here();
        assert!(transition.accepted);
        assert_eq!(session.len(), 12);
        assert_eq!(session.mode(), SessionMode::Live);
        let transition = session.dispatch(SurfaceInput::Noop);
        assert!(transition.accepted);
        assert_eq!(session.len(), 13);
    }

    #[test]
    fn malformed_import_is_rejected() {
        assert!(Session::import("").is_err());
        assert!(Session::import("schema=nope\n").is_err());
        assert!(Session::import("schema=rats-workbench-log-v1\nwat=1\n").is_err());
        assert!(Session::import("schema=rats-workbench-log-v1\ninput=key:nope\n").is_err());
    }
}
