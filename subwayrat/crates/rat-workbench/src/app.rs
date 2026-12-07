//! Shell-owned message loop over the one Workbench model.

use rats_workbench::message::{Effect, EffectOutcome, SurfaceInput, Transition};
use rats_workbench::model::{AppModel, apply_input};
use rats_workbench::projection::WorkbenchView;

/// Shell-owned messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShellMessage {
    /// One normalized surface input.
    Input(SurfaceInput),
    /// Renderer-measured terminal size.
    Resize {
        /// Columns.
        columns: u16,
        /// Rows.
        rows: u16,
    },
    /// Platform close request or Ctrl+Q.
    Quit,
}

/// Result of one shell message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellUpdate {
    /// Whether the model accepted the input.
    pub accepted: bool,
    /// Effects the runtime must execute.
    pub effects: Vec<Effect>,
}

/// The terminal shell state. It owns the model and no second copy of its data.
#[derive(Debug, Clone)]
pub struct Shell {
    model: AppModel,
    quit: bool,
    completed_effects: u64,
    last_effect: Option<Effect>,
}

impl Shell {
    /// Builds a shell over the deterministic initial model.
    #[must_use]
    pub fn new() -> Self {
        Self {
            model: AppModel::new(),
            quit: false,
            completed_effects: 0,
            last_effect: None,
        }
    }

    /// Builds a shell and sends the measured viewport as a message.
    #[must_use]
    pub fn sized(columns: u16, rows: u16) -> Self {
        let mut shell = Self::new();
        let _ = shell.update(ShellMessage::Resize { columns, rows });
        shell
    }

    /// Returns the model.
    #[must_use]
    pub fn model(&self) -> &AppModel {
        &self.model
    }

    /// Returns the immutable projection.
    #[must_use]
    pub fn view(&self) -> WorkbenchView {
        self.model.view()
    }

    /// Returns whether a close was requested.
    #[must_use]
    pub const fn should_quit(&self) -> bool {
        self.quit
    }

    /// Returns the completed-effect count.
    #[must_use]
    pub const fn completed_effects(&self) -> u64 {
        self.completed_effects
    }

    /// Returns the most recent completed effect.
    #[must_use]
    pub fn last_effect(&self) -> Option<&Effect> {
        self.last_effect.as_ref()
    }

    /// Applies one shell message.
    pub fn update(&mut self, message: ShellMessage) -> ShellUpdate {
        let transition = match message {
            ShellMessage::Input(input) => apply_input(&mut self.model, input),
            ShellMessage::Resize { columns, rows } => {
                apply_input(&mut self.model, SurfaceInput::Resize { columns, rows })
            }
            ShellMessage::Quit => {
                self.quit = true;
                return ShellUpdate {
                    accepted: true,
                    effects: Vec::new(),
                };
            }
        };
        ShellUpdate {
            accepted: transition.accepted,
            effects: transition.effects,
        }
    }

    /// Records one executed effect by feeding its outcome back as a message.
    pub fn complete_effect(&mut self, effect: Effect, outcome: EffectOutcome) -> Transition {
        let transition = apply_input(
            &mut self.model,
            SurfaceInput::EffectCompleted { effect, outcome },
        );
        if transition.accepted {
            self.completed_effects = self.completed_effects.saturating_add(1);
        }
        transition
    }

    /// Resizes only when the measured size differs, so frames do not add
    /// redundant model revisions.
    pub fn resize_if_changed(&mut self, columns: u16, rows: u16) {
        let viewport = self.model.viewport();
        if viewport.columns != columns || viewport.rows != rows {
            let _ = self.update(ShellMessage::Resize { columns, rows });
        }
    }
}

impl Default for Shell {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quit_is_shell_owned_and_does_not_change_the_model() {
        let mut shell = Shell::new();
        let before = shell.model().revision();
        let update = shell.update(ShellMessage::Quit);
        assert!(update.accepted);
        assert!(shell.should_quit());
        assert_eq!(shell.model().revision(), before);
    }

    #[test]
    fn resize_enters_the_model_as_a_message() {
        let mut shell = Shell::new();
        let before = shell.model().revision();
        let update = shell.update(ShellMessage::Resize {
            columns: 60,
            rows: 18,
        });
        assert!(update.accepted);
        assert_eq!(shell.model().revision(), before + 1);
        assert_eq!(shell.model().viewport().columns, 60);
    }

    #[test]
    fn completed_effects_reach_the_model() {
        let mut shell = Shell::new();
        let update = shell.update(ShellMessage::Input(SurfaceInput::Key(
            rats_workbench::message::SurfaceKey::new(
                rats_workbench::message::SurfaceKeyCode::Character('d'),
                &[rats_workbench::message::KeyModifier::Control],
            ),
        )));
        assert_eq!(update.effects.len(), 1);
        let transition = shell.complete_effect(update.effects[0].clone(), EffectOutcome::Ok);
        assert!(transition.accepted);
        assert_eq!(shell.completed_effects(), 1);
        assert!(shell.model().pending_effects().is_empty());
    }
}
