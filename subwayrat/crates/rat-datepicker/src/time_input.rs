//! `TimeInput`: terminal adapter for the shared `HH:MM` model.

use std::fmt;

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, StatefulWidget, Widget};
use ratcore::headless_components::{
    TimeCommitPolicy, TimeFieldMovement, TimeFieldRole, TimeInputIntent, TimeInputMessage,
    TimeInputModel, TimeInputPart, TimeInputPolicy, TimeInputProjection, TimeInputTransition,
    project_time_input, reduce_time_input,
};
use ratcore::validated_values::{ClockTime, ClockTimeError};

// r[impl time_input_model.adapters]
// r[impl time_input_model.component_boundary]

/// Compatibility field name for the terminal widget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeField {
    /// Hour field.
    Hours,
    /// Minute field.
    Minutes,
}

impl From<TimeFieldRole> for TimeField {
    fn from(value: TimeFieldRole) -> Self {
        match value {
            TimeFieldRole::Hour => Self::Hours,
            TimeFieldRole::Minute => Self::Minutes,
        }
    }
}

/// Terminal compatibility state over the shared pure model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeInputState {
    model: TimeInputModel,
}

impl TimeInputState {
    /// Validates initial components and enables terminal proposal-and-commit policy.
    pub fn new(hours: u8, minutes: u8) -> Result<Self, TimeInputError> {
        let accepted = ClockTime::new(hours, minutes).map_err(TimeInputError::from)?;
        Ok(Self {
            model: TimeInputModel::new(
                accepted,
                0,
                TimeInputPolicy {
                    commit: TimeCommitPolicy::ProposeWhenValid,
                },
            ),
        })
    }

    /// Returns accepted hours.
    #[must_use]
    pub const fn hours(&self) -> u8 {
        self.model.accepted().hour()
    }

    /// Returns accepted minutes.
    #[must_use]
    pub const fn minutes(&self) -> u8 {
        self.model.accepted().minute()
    }

    /// Returns the active compatibility field.
    #[must_use]
    pub fn focused_field(&self) -> TimeField {
        self.model.active().into()
    }

    /// Returns the shared accepted model.
    #[must_use]
    pub const fn model(&self) -> &TimeInputModel {
        &self.model
    }

    /// Atomically replaces the caller-controlled terminal value.
    pub fn replace_external(&mut self, value: ClockTime, generation: u64) -> TimeInputTransition {
        reduce_time_input(
            &mut self.model,
            TimeInputMessage::ReplaceExternal { value, generation },
        )
    }
}

/// Invalid initial terminal time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeInputError {
    /// Hour was outside `0..=23`.
    InvalidHour,
    /// Minute was outside `0..=59`.
    InvalidMinute,
}

impl From<ClockTimeError> for TimeInputError {
    fn from(value: ClockTimeError) -> Self {
        match value {
            ClockTimeError::InvalidHour => Self::InvalidHour,
            ClockTimeError::InvalidMinute => Self::InvalidMinute,
        }
    }
}

impl fmt::Display for TimeInputState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:02}:{:02}", self.hours(), self.minutes())
    }
}

/// Terminal semantic actions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimeAction {
    /// Enter one decimal digit.
    Digit(u8),
    /// Increment active field with wrap arithmetic.
    Increment,
    /// Decrement active field with wrap arithmetic.
    Decrement,
    /// Move to the minute field.
    NextField,
    /// Move to the hour field.
    PrevField,
    /// Restore drafts from accepted time.
    Cancel,
}

/// Converts one terminal action, then commits any accepted proposal immediately.
///
/// The returned transition preserves proposal and focus order. The compatibility
/// shell performs a separate explicit commit after the transition.
pub fn dispatch_time_action(state: &mut TimeInputState, action: TimeAction) -> TimeInputTransition {
    let generation = state.model.generation();
    let message = match action {
        TimeAction::Digit(digit) => TimeInputMessage::Digit {
            digit,
            expected_generation: generation,
        },
        TimeAction::Increment => TimeInputMessage::Increment {
            expected_generation: generation,
        },
        TimeAction::Decrement => TimeInputMessage::Decrement {
            expected_generation: generation,
        },
        TimeAction::NextField => TimeInputMessage::MoveField {
            movement: TimeFieldMovement::Next,
            expected_generation: generation,
        },
        TimeAction::PrevField => TimeInputMessage::MoveField {
            movement: TimeFieldMovement::Previous,
            expected_generation: generation,
        },
        TimeAction::Cancel => TimeInputMessage::Cancel {
            expected_generation: generation,
        },
    };
    let transition = reduce_time_input(&mut state.model, message);
    let proposal = transition.intents.iter().find_map(|intent| match intent {
        TimeInputIntent::TimeChangeProposed(value) => Some(*value),
        TimeInputIntent::TimeCommitted(_)
        | TimeInputIntent::FocusRequested(_)
        | TimeInputIntent::Cancelled => None,
    });
    if let Some(value) = proposal {
        let _ = reduce_time_input(
            &mut state.model,
            TimeInputMessage::Commit {
                value,
                expected_generation: generation,
            },
        );
    }
    transition
}

/// Compatibility action handler that ignores typed output after adaptation.
pub fn handle_time_action(state: &mut TimeInputState, action: TimeAction) {
    let _ = dispatch_time_action(state, action);
}

/// Terminal time-input widget.
pub struct TimeInput<'a> {
    block: Option<Block<'a>>,
}

impl<'a> TimeInput<'a> {
    /// Constructs an unframed widget.
    #[must_use]
    pub const fn new() -> Self {
        Self { block: None }
    }

    /// Adds a renderer-owned frame.
    #[must_use]
    pub fn block(mut self, block: Block<'a>) -> Self {
        self.block = Some(block);
        self
    }
}

impl<'a> Default for TimeInput<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl TimeInput<'_> {
    /// Paints from shared references. The compatibility `StatefulWidget` impl
    /// delegates here; rendering writes nothing.
    pub fn render_ref(&self, area: Rect, buffer: &mut Buffer, state: &TimeInputState) {
        let inner = if let Some(block) = &self.block {
            let inner = block.inner(area);
            block.clone().render(area, buffer);
            inner
        } else {
            area
        };
        if inner.width < 5 || inner.height == 0 {
            return;
        }

        let projection = project_time_input(&state.model);
        let (hour, minute) = field_labels(&projection);
        let hour_style = field_style(&projection, TimeFieldRole::Hour);
        let minute_style = field_style(&projection, TimeFieldRole::Minute);
        let line = Line::from(vec![
            Span::styled(hour, hour_style),
            Span::raw(":"),
            Span::styled(minute, minute_style),
        ]);
        buffer.set_line(inner.x, inner.y, &line, inner.width);
    }
}

impl StatefulWidget for TimeInput<'_> {
    type State = TimeInputState;

    fn render(self, area: Rect, buffer: &mut Buffer, state: &mut Self::State) {
        self.render_ref(area, buffer, state);
    }
}

fn field_labels(projection: &TimeInputProjection) -> (String, String) {
    let mut hour = String::new();
    let mut minute = String::new();
    for part in &projection.parts {
        if let TimeInputPart::Field { role, label, .. } = part {
            match role {
                TimeFieldRole::Hour => hour = label.clone(),
                TimeFieldRole::Minute => minute = label.clone(),
            }
        }
    }
    (format!("{hour:0>2}"), format!("{minute:0>2}"))
}

fn field_style(projection: &TimeInputProjection, field: TimeFieldRole) -> Style {
    if projection.active == field {
        Style::default().add_modifier(Modifier::REVERSED)
    } else {
        Style::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratcore::headless_components::{TimeInputDiagnosticCode, TimeInputTransitionKind};

    // r[verify time_input_model.adapters.scenario]
    #[test]
    fn terminal_sequence_proposes_then_commits_shared_candidate() {
        let mut state = TimeInputState::new(0, 0).unwrap();
        handle_time_action(&mut state, TimeAction::Digit(1));
        let transition = dispatch_time_action(&mut state, TimeAction::Digit(4));
        assert_eq!(state.hours(), 14);
        assert_eq!(state.focused_field(), TimeField::Minutes);
        assert!(
            transition
                .intents
                .contains(&TimeInputIntent::TimeChangeProposed(
                    ClockTime::new(14, 0).unwrap()
                ))
        );
        handle_time_action(&mut state, TimeAction::Digit(3));
        handle_time_action(&mut state, TimeAction::Digit(0));
        assert_eq!(state.minutes(), 30);
    }

    #[test]
    fn arithmetic_wraps_through_shared_reducer() {
        let mut state = TimeInputState::new(23, 0).unwrap();
        handle_time_action(&mut state, TimeAction::Increment);
        assert_eq!(state.hours(), 0);
        handle_time_action(&mut state, TimeAction::Decrement);
        assert_eq!(state.hours(), 23);
        handle_time_action(&mut state, TimeAction::NextField);
        handle_time_action(&mut state, TimeAction::Decrement);
        assert_eq!(state.minutes(), 59);
    }

    // r[verify time_input_model.component_boundary.scenario]
    #[test]
    fn invalid_terminal_candidate_is_not_clamped_or_committed() {
        let mut state = TimeInputState::new(12, 30).unwrap();
        handle_time_action(&mut state, TimeAction::Digit(9));
        let transition = dispatch_time_action(&mut state, TimeAction::Digit(9));
        assert_eq!(transition.kind, TimeInputTransitionKind::Accepted);
        assert_eq!(
            transition.diagnostics[0].code,
            TimeInputDiagnosticCode::DraftOutOfRange
        );
        assert_eq!(state.hours(), 12);
    }

    #[test]
    fn stale_external_value_preserves_terminal_state() {
        let mut state = TimeInputState::new(12, 30).unwrap();
        let before = state.clone();
        let transition = state.replace_external(ClockTime::new(8, 5).unwrap(), 0);
        assert_eq!(transition.kind, TimeInputTransitionKind::Rejected);
        assert_eq!(state, before);
    }

    #[test]
    fn invalid_components_are_rejected_without_clamping() {
        assert!(matches!(
            TimeInputState::new(24, 0),
            Err(TimeInputError::InvalidHour)
        ));
        assert!(matches!(
            TimeInputState::new(23, 60),
            Err(TimeInputError::InvalidMinute)
        ));
    }
}

#[cfg(test)]
mod render_purity {
    use super::*;

    #[test]
    fn rendering_does_not_mutate_time_input_state() {
        let mut state = TimeInputState::new(14, 30).unwrap();
        handle_time_action(&mut state, TimeAction::Increment);
        let before = state.clone();

        for (width, height) in [(20u16, 1u16), (20, 6)] {
            let area = ratatui::layout::Rect::new(0, 0, width, height);
            let mut buffer = ratatui::buffer::Buffer::empty(area);
            ratatui::widgets::StatefulWidget::render(
                TimeInput::new(),
                area,
                &mut buffer,
                &mut state,
            );
        }

        assert_eq!(state, before, "rendering wrote time-input state");
    }
}
