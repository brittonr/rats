//! Pure application model for the maintained Linux terminal starter.
//!
//! The terminal shell owns physical input and terminal lifecycle. This module
//! receives normalized messages and returns state, effects, diagnostics, and
//! invalidation as explicit data.

const MAX_COUNT: u64 = 999;

/// Authoritative starter state.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Model {
    /// Current counter value.
    pub count: u64,
    /// Most recent count acknowledged by the effect adapter.
    pub last_acknowledged: Option<u64>,
    /// Last accepted terminal width.
    pub columns: u16,
    /// Last accepted terminal height.
    pub rows: u16,
    /// Whether the workspace-save action has run.
    pub saved: bool,
    /// Whether the application loop should continue.
    pub running: bool,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            count: 0,
            last_acknowledged: None,
            columns: 80,
            rows: 24,
            saved: false,
            running: true,
        }
    }
}

/// Renderer-neutral actions produced by the terminal input adapter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Increment,
    Reset,
    Acknowledge,
    SaveWorkspace,
    Quit,
    Unsupported,
}

/// Typed messages accepted by the pure update function.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Message {
    Action(Action),
    Resize {
        columns: u16,
        rows: u16,
    },
    EffectResult {
        requested_count: u64,
        outcome: EffectOutcome,
    },
}

/// Declarative work requested by an accepted transition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Effect {
    AcknowledgeCount(u64),
}

/// Caller-supplied result for one declarative effect.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EffectOutcome {
    Acknowledged,
    Rejected,
}

/// Stable transition diagnostic.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Diagnostic {
    UnsupportedAction,
    CountLimitReached,
    AlreadyReset,
    InvalidSize,
    StaleEffectResult,
    EffectRejected,
}

/// Complete result of one application transition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Transition {
    pub model: Model,
    pub effects: Vec<Effect>,
    pub diagnostics: Vec<Diagnostic>,
    pub should_redraw: bool,
}

impl Transition {
    fn preserved(model: &Model, diagnostic: Diagnostic) -> Self {
        Self {
            model: model.clone(),
            effects: Vec::new(),
            diagnostics: vec![diagnostic],
            should_redraw: false,
        }
    }

    fn accepted(model: Model) -> Self {
        Self {
            model,
            effects: Vec::new(),
            diagnostics: Vec::new(),
            should_redraw: true,
        }
    }
}

/// Apply one typed message without reading a terminal, clock, process, or file.
#[must_use]
pub fn update(model: &Model, message: Message) -> Transition {
    match message {
        Message::Action(action) => update_action(model, action),
        Message::Resize { columns, rows } => update_size(model, columns, rows),
        Message::EffectResult {
            requested_count,
            outcome,
        } => update_effect_result(model, requested_count, outcome),
    }
}

fn update_action(model: &Model, action: Action) -> Transition {
    match action {
        Action::Increment if model.count < MAX_COUNT => {
            let mut next = model.clone();
            next.count += 1;
            Transition::accepted(next)
        }
        Action::Increment => Transition::preserved(model, Diagnostic::CountLimitReached),
        Action::Reset if model.count == 0 => Transition::preserved(model, Diagnostic::AlreadyReset),
        Action::Reset => {
            let mut next = model.clone();
            next.count = 0;
            Transition::accepted(next)
        }
        Action::Acknowledge => Transition {
            model: model.clone(),
            effects: vec![Effect::AcknowledgeCount(model.count)],
            diagnostics: Vec::new(),
            should_redraw: false,
        },
        Action::SaveWorkspace => {
            let mut next = model.clone();
            next.saved = true;
            Transition::accepted(next)
        }
        Action::Quit => {
            let mut next = model.clone();
            next.running = false;
            Transition::accepted(next)
        }
        Action::Unsupported => Transition::preserved(model, Diagnostic::UnsupportedAction),
    }
}

fn update_size(model: &Model, columns: u16, rows: u16) -> Transition {
    if columns == 0 || rows == 0 {
        return Transition::preserved(model, Diagnostic::InvalidSize);
    }
    if (columns, rows) == (model.columns, model.rows) {
        return Transition {
            model: model.clone(),
            effects: Vec::new(),
            diagnostics: Vec::new(),
            should_redraw: false,
        };
    }
    let mut next = model.clone();
    next.columns = columns;
    next.rows = rows;
    Transition::accepted(next)
}

fn update_effect_result(model: &Model, requested_count: u64, outcome: EffectOutcome) -> Transition {
    if requested_count != model.count {
        return Transition::preserved(model, Diagnostic::StaleEffectResult);
    }
    match outcome {
        EffectOutcome::Acknowledged => {
            let mut next = model.clone();
            next.last_acknowledged = Some(requested_count);
            Transition::accepted(next)
        }
        EffectOutcome::Rejected => Transition::preserved(model, Diagnostic::EffectRejected),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepted_action_changes_state_and_invalidates() {
        let transition = update(&Model::default(), Message::Action(Action::Increment));
        assert_eq!(transition.model.count, 1);
        assert!(transition.should_redraw);
        assert!(transition.effects.is_empty());
        assert!(transition.diagnostics.is_empty());
    }

    #[test]
    fn rejected_and_no_op_actions_preserve_state() {
        let model = Model::default();
        for action in [Action::Unsupported, Action::Reset] {
            let transition = update(&model, Message::Action(action));
            assert_eq!(transition.model, model);
            assert!(!transition.should_redraw);
            assert_eq!(transition.diagnostics.len(), 1);
        }
    }

    #[test]
    fn resize_accepts_positive_geometry_and_rejects_zero() {
        let model = Model::default();
        let resized = update(
            &model,
            Message::Resize {
                columns: 100,
                rows: 30,
            },
        );
        assert_eq!((resized.model.columns, resized.model.rows), (100, 30));
        let rejected = update(
            &resized.model,
            Message::Resize {
                columns: 0,
                rows: 30,
            },
        );
        assert_eq!(rejected.model, resized.model);
        assert_eq!(rejected.diagnostics, vec![Diagnostic::InvalidSize]);
    }

    #[test]
    fn effect_is_declarative_and_result_returns_as_message() {
        let model = Model {
            count: 2,
            ..Model::default()
        };
        let requested = update(&model, Message::Action(Action::Acknowledge));
        assert_eq!(requested.effects, vec![Effect::AcknowledgeCount(2)]);
        assert_eq!(requested.model, model);

        let completed = update(
            &model,
            Message::EffectResult {
                requested_count: 2,
                outcome: EffectOutcome::Acknowledged,
            },
        );
        assert_eq!(completed.model.last_acknowledged, Some(2));
    }

    #[test]
    fn stale_and_rejected_effect_results_preserve_state() {
        let model = Model {
            count: 3,
            ..Model::default()
        };
        let stale = update(
            &model,
            Message::EffectResult {
                requested_count: 2,
                outcome: EffectOutcome::Acknowledged,
            },
        );
        assert_eq!(stale.model, model);
        assert_eq!(stale.diagnostics, vec![Diagnostic::StaleEffectResult]);

        let rejected = update(
            &model,
            Message::EffectResult {
                requested_count: 3,
                outcome: EffectOutcome::Rejected,
            },
        );
        assert_eq!(rejected.model, model);
        assert_eq!(rejected.diagnostics, vec![Diagnostic::EffectRejected]);
    }

    #[test]
    fn quit_preserves_data_and_stops_the_loop() {
        let model = Model {
            count: 4,
            ..Model::default()
        };
        let transition = update(&model, Message::Action(Action::Quit));
        assert_eq!(transition.model.count, 4);
        assert!(!transition.model.running);
    }
}
