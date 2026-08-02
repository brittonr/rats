//! Iced-owned message shell delegating authoritative behavior to Ratcore replay.

use crate::replay::{IcedReplayArtifact, run_iced_workspace_replay};
use ratcore::interaction_replay::{
    workspace_shell_negative_replay_script, workspace_shell_positive_replay_script,
};

const POSITIVE_FIXTURE: &str = "workspace-shell.positive";
const NEGATIVE_FIXTURE: &str = "workspace-shell.negative";

/// Iced-owned application message vocabulary for the bounded pilot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PilotMessage {
    /// Select a fixture for presentation without running a transition.
    SelectFixture(String),
    /// Run one accepted workspace-shell script through Ratcore.
    RunWorkspaceFixture(String),
    /// Explicit no-op used by shell and convergence tests.
    NoOp,
}

/// Declarative effect returned after a pure pilot transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PilotEffect {
    /// Persist or publish semantic evidence after the reducer completes.
    PublishSemanticEvidence {
        /// Source fixture.
        fixture_id: String,
        /// Deterministic semantic projection hash.
        blake3: String,
    },
    /// Ask Iced to schedule another renderer-owned view pass.
    RequestRedraw,
}

/// Renderer invalidation intent returned by a pure transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PilotInvalidation {
    /// Accepted state is unchanged.
    None,
    /// Semantic data changed and the Iced view should rebuild.
    View,
}

/// Authoritative semantic state consumed by the Iced view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PilotModel {
    /// Selected fixture identity.
    pub selected_fixture: String,
    /// Count of accepted semantic fixture runs.
    pub accepted_transitions: u64,
    /// Latest authoritative replay output.
    pub replay: Option<IcedReplayArtifact>,
}

impl Default for PilotModel {
    fn default() -> Self {
        Self {
            selected_fixture: "theme.tokens".to_string(),
            accepted_transitions: 0,
            replay: None,
        }
    }
}

/// Pure pilot transition output. Iced tasks are intentionally absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PilotUpdateOutput {
    /// Accepted or preserved model.
    pub model: PilotModel,
    /// Declarative effects for the Iced shell to execute later.
    pub effects: Vec<PilotEffect>,
    /// Stable transition diagnostics.
    pub diagnostics: Vec<String>,
    /// Renderer invalidation intent.
    pub invalidation: PilotInvalidation,
    /// Whether the semantic transition was accepted.
    pub accepted: bool,
}

/// Applies one Iced-owned message while delegating workspace behavior to the
/// authoritative Ratcore target.
#[must_use]
pub fn update_pilot(model: &PilotModel, message: &PilotMessage) -> PilotUpdateOutput {
    match message {
        PilotMessage::NoOp => unchanged(model, true, Vec::new()),
        PilotMessage::SelectFixture(fixture_id) if fixture_id == &model.selected_fixture => {
            unchanged(model, true, Vec::new())
        }
        PilotMessage::SelectFixture(fixture_id) if is_pilot_fixture(fixture_id) => {
            let mut next = model.clone();
            next.selected_fixture.clone_from(fixture_id);
            PilotUpdateOutput {
                model: next,
                effects: vec![PilotEffect::RequestRedraw],
                diagnostics: Vec::new(),
                invalidation: PilotInvalidation::View,
                accepted: true,
            }
        }
        PilotMessage::SelectFixture(fixture_id) => unchanged(
            model,
            false,
            vec![format!("unsupported-fixture:{fixture_id}")],
        ),
        PilotMessage::RunWorkspaceFixture(fixture_id) => {
            let script = match fixture_id.as_str() {
                POSITIVE_FIXTURE => workspace_shell_positive_replay_script(),
                NEGATIVE_FIXTURE => workspace_shell_negative_replay_script(),
                _ => {
                    return unchanged(
                        model,
                        false,
                        vec![format!("unsupported-workspace-fixture:{fixture_id}")],
                    );
                }
            };
            let replay = run_iced_workspace_replay(script);
            let mut next = model.clone();
            next.selected_fixture.clone_from(fixture_id);
            next.accepted_transitions = next.accepted_transitions.saturating_add(1);
            let evidence_effect = PilotEffect::PublishSemanticEvidence {
                fixture_id: fixture_id.clone(),
                blake3: replay.blake3.clone(),
            };
            next.replay = Some(replay);
            PilotUpdateOutput {
                model: next,
                effects: vec![evidence_effect, PilotEffect::RequestRedraw],
                diagnostics: Vec::new(),
                invalidation: PilotInvalidation::View,
                accepted: true,
            }
        }
    }
}

/// Iced shell state proving effects are handled only after pure update returns.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PilotShellState {
    /// Authoritative semantic model.
    pub model: PilotModel,
    /// Effects already interpreted by the renderer-owned shell.
    pub executed_effects: Vec<PilotEffect>,
    /// Diagnostics surfaced by the shell.
    pub diagnostics: Vec<String>,
}

impl PilotShellState {
    /// Runs pure update first and then executes the returned declarative effects.
    pub fn update(&mut self, message: &PilotMessage) -> PilotUpdateOutput {
        let output = update_pilot(&self.model, message);
        self.model = output.model.clone();
        self.diagnostics.extend(output.diagnostics.iter().cloned());
        self.executed_effects.extend(output.effects.iter().cloned());
        output
    }
}

fn unchanged(model: &PilotModel, accepted: bool, diagnostics: Vec<String>) -> PilotUpdateOutput {
    PilotUpdateOutput {
        model: model.clone(),
        effects: Vec::new(),
        diagnostics,
        invalidation: PilotInvalidation::None,
        accepted,
    }
}

fn is_pilot_fixture(fixture_id: &str) -> bool {
    matches!(
        fixture_id,
        "theme.tokens" | "chrome.shell" | POSITIVE_FIXTURE | NEGATIVE_FIXTURE
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepted_rejected_and_noop_messages_preserve_shared_transition_shape() {
        let baseline = PilotModel::default();
        let accepted = update_pilot(
            &baseline,
            &PilotMessage::RunWorkspaceFixture(POSITIVE_FIXTURE.to_string()),
        );
        assert!(accepted.accepted);
        assert_eq!(accepted.model.accepted_transitions, 1);
        assert_eq!(accepted.invalidation, PilotInvalidation::View);
        assert_eq!(accepted.effects.len(), 2);
        assert_eq!(
            accepted
                .model
                .replay
                .as_ref()
                .and_then(|replay| replay.state.get("focus_pane"))
                .map(String::as_str),
            Some("pane:task")
        );

        let rejected = update_pilot(
            &baseline,
            &PilotMessage::RunWorkspaceFixture("missing".to_string()),
        );
        assert!(!rejected.accepted);
        assert_eq!(rejected.model, baseline);
        assert!(rejected.effects.is_empty());
        assert_eq!(rejected.invalidation, PilotInvalidation::None);

        let no_op = update_pilot(&baseline, &PilotMessage::NoOp);
        assert!(no_op.accepted);
        assert_eq!(no_op.model, baseline);
        assert!(no_op.effects.is_empty());
        assert!(no_op.diagnostics.is_empty());
    }

    #[test]
    fn shell_executes_declarative_effects_after_pure_update() {
        let mut shell = PilotShellState::default();
        let output = shell.update(&PilotMessage::RunWorkspaceFixture(
            NEGATIVE_FIXTURE.to_string(),
        ));
        assert_eq!(shell.model, output.model);
        assert_eq!(shell.executed_effects, output.effects);
        assert!(
            shell
                .model
                .replay
                .as_ref()
                .unwrap()
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic == "DisabledAction")
        );
    }
}
