//! Iced-owned message shell delegating authoritative behavior to Ratcore replay.

use crate::replay::{IcedReplayArtifact, run_iced_workspace_replay};
use rats_verify::interaction_replay::{
    workspace_shell_negative_replay_script, workspace_shell_positive_replay_script,
};

const POSITIVE_FIXTURE: &str = "workspace-shell.positive";
const NEGATIVE_FIXTURE: &str = "workspace-shell.negative";

/// Iced-owned application message vocabulary for the shell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IcedShellMessage {
    /// Select a fixture for presentation without running a transition.
    SelectFixture(String),
    /// Run one accepted workspace-shell script through Ratcore.
    RunWorkspaceFixture(String),
    /// Explicit no-op used by shell and convergence tests.
    NoOp,
}

/// Declarative effect returned after a pure shell transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IcedShellEffect {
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
pub enum IcedShellInvalidation {
    /// Accepted state is unchanged.
    None,
    /// Semantic data changed and the Iced view should rebuild.
    View,
}

/// Authoritative semantic state consumed by the Iced view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedShellModel {
    /// Selected fixture identity.
    pub selected_fixture: String,
    /// Count of accepted semantic fixture runs.
    pub accepted_transitions: u64,
    /// Latest authoritative replay output.
    pub replay: Option<IcedReplayArtifact>,
}

impl Default for IcedShellModel {
    fn default() -> Self {
        Self {
            selected_fixture: "theme.tokens".to_string(),
            accepted_transitions: 0,
            replay: None,
        }
    }
}

/// Pure shell transition output. Iced tasks are intentionally absent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedShellUpdateOutput {
    /// Accepted or preserved model.
    pub model: IcedShellModel,
    /// Declarative effects for the Iced shell to execute later.
    pub effects: Vec<IcedShellEffect>,
    /// Stable transition diagnostics.
    pub diagnostics: Vec<String>,
    /// Renderer invalidation intent.
    pub invalidation: IcedShellInvalidation,
    /// Whether the semantic transition was accepted.
    pub accepted: bool,
}

/// Applies one Iced-owned message while delegating workspace behavior to the
/// authoritative Ratcore target.
#[must_use]
pub fn update_iced_shell(
    model: &IcedShellModel,
    message: &IcedShellMessage,
) -> IcedShellUpdateOutput {
    match message {
        IcedShellMessage::NoOp => unchanged(model, true, Vec::new()),
        IcedShellMessage::SelectFixture(fixture_id) if fixture_id == &model.selected_fixture => {
            unchanged(model, true, Vec::new())
        }
        IcedShellMessage::SelectFixture(fixture_id)
            if crate::fixtures::is_supported_fixture(fixture_id) =>
        {
            let mut next = model.clone();
            next.selected_fixture.clone_from(fixture_id);
            IcedShellUpdateOutput {
                model: next,
                effects: vec![IcedShellEffect::RequestRedraw],
                diagnostics: Vec::new(),
                invalidation: IcedShellInvalidation::View,
                accepted: true,
            }
        }
        IcedShellMessage::SelectFixture(fixture_id) => unchanged(
            model,
            false,
            vec![format!("unsupported-fixture:{fixture_id}")],
        ),
        IcedShellMessage::RunWorkspaceFixture(fixture_id) => {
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
            let evidence_effect = IcedShellEffect::PublishSemanticEvidence {
                fixture_id: fixture_id.clone(),
                blake3: replay.blake3.clone(),
            };
            next.replay = Some(replay);
            IcedShellUpdateOutput {
                model: next,
                effects: vec![evidence_effect, IcedShellEffect::RequestRedraw],
                diagnostics: Vec::new(),
                invalidation: IcedShellInvalidation::View,
                accepted: true,
            }
        }
    }
}

/// Iced shell state proving effects are handled only after pure update returns.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IcedShellState {
    /// Authoritative semantic model.
    pub model: IcedShellModel,
    /// Effects already interpreted by the renderer-owned shell.
    pub executed_effects: Vec<IcedShellEffect>,
    /// Diagnostics surfaced by the shell.
    pub diagnostics: Vec<String>,
}

impl IcedShellState {
    /// Runs pure update first and then executes the returned declarative effects.
    pub fn update(&mut self, message: &IcedShellMessage) -> IcedShellUpdateOutput {
        let output = update_iced_shell(&self.model, message);
        self.model = output.model.clone();
        self.record_diagnostics(&output.diagnostics);
        self.executed_effects.extend(output.effects.iter().cloned());
        output
    }

    /// Records diagnostics, keeping only the most recent [`DIAGNOSTIC_HISTORY`] entries.
    ///
    /// Native window moves and pointer moves outside the window arrive as unsupported events on
    /// every frame, so an unbounded list would grow for the life of the process.
    pub fn record_diagnostics(&mut self, diagnostics: &[String]) {
        self.diagnostics.extend(diagnostics.iter().cloned());
        if self.diagnostics.len() > DIAGNOSTIC_HISTORY {
            let excess = self.diagnostics.len() - DIAGNOSTIC_HISTORY;
            self.diagnostics.drain(..excess);
        }
    }
}

/// Most shell diagnostics kept for the status line.
pub const DIAGNOSTIC_HISTORY: usize = 32;

fn unchanged(
    model: &IcedShellModel,
    accepted: bool,
    diagnostics: Vec<String>,
) -> IcedShellUpdateOutput {
    IcedShellUpdateOutput {
        model: model.clone(),
        effects: Vec::new(),
        diagnostics,
        invalidation: IcedShellInvalidation::None,
        accepted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_diagnostics_keep_only_the_most_recent_entries() {
        let mut state = IcedShellState::default();
        let unsupported = IcedShellMessage::SelectFixture("knowledge.workflow".to_string());

        for _ in 0..(DIAGNOSTIC_HISTORY * 3) {
            let _ = state.update(&unsupported);
        }

        assert_eq!(state.diagnostics.len(), DIAGNOSTIC_HISTORY);
        assert_eq!(
            state.diagnostics.last().map(String::as_str),
            Some("unsupported-fixture:knowledge.workflow")
        );
    }

    #[test]
    fn selecting_a_fixture_follows_the_supported_fixture_set() {
        let baseline = IcedShellModel::default();
        for fixture_id in [
            "chrome.shell",
            "dialog.basic",
            POSITIVE_FIXTURE,
            NEGATIVE_FIXTURE,
        ] {
            let output = update_iced_shell(
                &baseline,
                &IcedShellMessage::SelectFixture(fixture_id.to_string()),
            );
            assert!(output.accepted, "{fixture_id} is selectable");
            assert_eq!(output.model.selected_fixture, fixture_id);
            assert_eq!(output.effects, vec![IcedShellEffect::RequestRedraw]);
            assert_eq!(output.invalidation, IcedShellInvalidation::View);
        }

        let rejected = update_iced_shell(
            &baseline,
            &IcedShellMessage::SelectFixture("knowledge.workflow".to_string()),
        );
        assert!(!rejected.accepted);
        assert_eq!(rejected.model, baseline);
        assert_eq!(
            rejected.diagnostics,
            vec!["unsupported-fixture:knowledge.workflow".to_string()]
        );

        let again = update_iced_shell(
            &baseline,
            &IcedShellMessage::SelectFixture(baseline.selected_fixture.clone()),
        );
        assert!(again.accepted, "reselecting the shown fixture is accepted");
        assert!(again.effects.is_empty(), "and needs no redraw");
    }

    #[test]
    fn accepted_rejected_and_noop_messages_preserve_shared_transition_shape() {
        let baseline = IcedShellModel::default();
        let accepted = update_iced_shell(
            &baseline,
            &IcedShellMessage::RunWorkspaceFixture(POSITIVE_FIXTURE.to_string()),
        );
        assert!(accepted.accepted);
        assert_eq!(accepted.model.accepted_transitions, 1);
        assert_eq!(accepted.invalidation, IcedShellInvalidation::View);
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

        let rejected = update_iced_shell(
            &baseline,
            &IcedShellMessage::RunWorkspaceFixture("missing".to_string()),
        );
        assert!(!rejected.accepted);
        assert_eq!(rejected.model, baseline);
        assert!(rejected.effects.is_empty());
        assert_eq!(rejected.invalidation, IcedShellInvalidation::None);

        let no_op = update_iced_shell(&baseline, &IcedShellMessage::NoOp);
        assert!(no_op.accepted);
        assert_eq!(no_op.model, baseline);
        assert!(no_op.effects.is_empty());
        assert!(no_op.diagnostics.is_empty());
    }

    #[test]
    fn shell_executes_declarative_effects_after_pure_update() {
        let mut shell = IcedShellState::default();
        let output = shell.update(&IcedShellMessage::RunWorkspaceFixture(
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
