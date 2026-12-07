//! Iced-labeled semantic replay over the authoritative Ratcore target.

use std::collections::{BTreeMap, BTreeSet};

use ratcore::hash::blake3_hex;
use rats_verify::interaction_replay::{
    ReplayIssueCode, ReplayScript, ReplayTarget, run_replay,
    workspace_shell_negative_replay_script, workspace_shell_positive_replay_script,
    workspace_shell_replay_evidence, workspace_shell_replay_target,
};

const GENERATOR: &str = "iced-workspace-semantic-v1";
const ADAPTER: &str = rats_verify::renderer_target_policy::ADAPTER_ICED_SEMANTIC;
const SNAPSHOT_LABEL: &str = "workspace-state";
const ARTIFACT_ROOT: &str = "docs/generated/iced";

/// One deterministic Iced semantic replay artifact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedReplayArtifact {
    /// Source fixture identity.
    pub fixture_id: String,
    /// Evidence adapter identity.
    pub adapter: String,
    /// Generator version.
    pub generator: String,
    /// Repository-relative artifact path.
    pub path: String,
    /// Authoritative Ratcore state hash.
    pub state_hash: String,
    /// Workspace snapshot hash.
    pub snapshot_hash: String,
    /// Iced semantic artifact hash.
    pub blake3: String,
    /// Stable accepted state projection.
    pub state: BTreeMap<String, String>,
    /// Effect markers returned by authoritative transitions.
    pub effects: Vec<String>,
    /// Replay diagnostics.
    pub diagnostics: Vec<String>,
    /// Deterministic semantic bytes.
    pub bytes: Vec<u8>,
}

/// Stable replay artifact validation diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcedReplayIssueCode {
    /// Fixture is not one of the selected workspace scripts.
    UnknownFixture,
    /// Fixture appears more than once.
    DuplicateFixture,
    /// Required positive or negative fixture is absent.
    MissingFixture,
    /// Adapter or generator identity is unsupported.
    UnsupportedMetadata,
    /// Authoritative state or workspace snapshot differs from shared evidence.
    SharedOutcomeMismatch,
    /// Artifact content hash is stale.
    StaleArtifactHash,
    /// Artifact content is not the canonical semantic projection.
    StaleArtifactBytes,
}

/// Deterministic replay artifact validation diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedReplayIssue {
    /// Stable diagnostic code.
    pub code: IcedReplayIssueCode,
    /// Fixture or field subject.
    pub subject: String,
    /// Human-readable explanation.
    pub message: String,
}

impl IcedReplayIssue {
    fn new(
        code: IcedReplayIssueCode,
        subject: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            subject: subject.into(),
            message: message.into(),
        }
    }
}

/// Runs both accepted workspace-shell scripts through the Iced adapter.
#[must_use]
pub fn iced_workspace_replay_artifacts() -> Vec<IcedReplayArtifact> {
    [
        workspace_shell_positive_replay_script(),
        workspace_shell_negative_replay_script(),
    ]
    .into_iter()
    .map(run_iced_workspace_replay)
    .collect()
}

/// Runs one renderer-neutral workspace script through the authoritative target
/// and builds Iced-owned semantic bytes.
#[must_use]
pub fn run_iced_workspace_replay(script: ReplayScript) -> IcedReplayArtifact {
    let fixture_id = script.metadata.id.clone();
    let mut target = workspace_shell_replay_target();
    let report = run_replay(&script, &mut target);
    let state = target.snapshot_state();
    let snapshot_hash = target
        .snapshot_bytes(SNAPSHOT_LABEL)
        .map_or_else(String::new, |bytes| blake3_hex(&bytes));
    let diagnostics = report
        .issues
        .iter()
        .map(|issue| format!("{:?}", issue.code))
        .collect::<Vec<_>>();
    let effects = state
        .get("diagnostics")
        .into_iter()
        .flat_map(|value| value.split(','))
        .filter(|value| value.starts_with("effect."))
        .map(str::to_string)
        .collect::<Vec<_>>();
    let path = artifact_path(&fixture_id);
    let bytes = semantic_bytes(SemanticBytesInput {
        fixture_id: &fixture_id,
        state_hash: &report.state_hash,
        snapshot_hash: &snapshot_hash,
        state: &state,
        effects: &effects,
        diagnostics: &diagnostics,
    });
    IcedReplayArtifact {
        fixture_id,
        adapter: ADAPTER.to_string(),
        generator: GENERATOR.to_string(),
        path,
        state_hash: report.state_hash,
        snapshot_hash,
        blake3: blake3_hex(&bytes),
        state,
        effects,
        diagnostics,
        bytes,
    }
}

/// Validates Iced replay artifacts against current shared evidence and canonical
/// semantic bytes.
#[must_use]
pub fn validate_iced_workspace_replay(artifacts: &[IcedReplayArtifact]) -> Vec<IcedReplayIssue> {
    let shared = workspace_shell_replay_evidence();
    let shared_by_id = shared
        .rows
        .iter()
        .map(|row| (row.fixture_id.as_str(), row))
        .collect::<BTreeMap<_, _>>();
    let mut seen = BTreeSet::new();
    let mut issues = Vec::new();
    for artifact in artifacts {
        if !seen.insert(artifact.fixture_id.as_str()) {
            issues.push(issue(
                IcedReplayIssueCode::DuplicateFixture,
                &artifact.fixture_id,
                "Iced replay fixture is duplicated",
            ));
        }
        let Some(shared_row) = shared_by_id.get(artifact.fixture_id.as_str()) else {
            issues.push(issue(
                IcedReplayIssueCode::UnknownFixture,
                &artifact.fixture_id,
                "Iced replay artifact references an unknown fixture",
            ));
            continue;
        };
        if artifact.adapter != ADAPTER || artifact.generator != GENERATOR {
            issues.push(issue(
                IcedReplayIssueCode::UnsupportedMetadata,
                &artifact.fixture_id,
                "Iced replay adapter or generator identity is unsupported",
            ));
        }
        if artifact.state_hash != shared_row.state_hash
            || artifact.snapshot_hash != shared_row.snapshot_hash
        {
            issues.push(issue(
                IcedReplayIssueCode::SharedOutcomeMismatch,
                &artifact.fixture_id,
                "Iced authoritative state or snapshot differs from shared replay evidence",
            ));
        }
        let expected = semantic_bytes(SemanticBytesInput {
            fixture_id: &artifact.fixture_id,
            state_hash: &artifact.state_hash,
            snapshot_hash: &artifact.snapshot_hash,
            state: &artifact.state,
            effects: &artifact.effects,
            diagnostics: &artifact.diagnostics,
        });
        if artifact.bytes != expected {
            issues.push(issue(
                IcedReplayIssueCode::StaleArtifactBytes,
                &artifact.fixture_id,
                "Iced semantic projection bytes are not canonical",
            ));
        }
        if artifact.blake3 != blake3_hex(&artifact.bytes) {
            issues.push(issue(
                IcedReplayIssueCode::StaleArtifactHash,
                &artifact.fixture_id,
                "Iced semantic projection hash is stale",
            ));
        }
    }
    for fixture_id in shared_by_id.keys() {
        if !seen.contains(fixture_id) {
            issues.push(issue(
                IcedReplayIssueCode::MissingFixture,
                *fixture_id,
                "Iced semantic replay fixture is missing",
            ));
        }
    }
    issues.sort_by(|left, right| {
        format!("{:?}:{}", left.code, left.subject)
            .cmp(&format!("{:?}:{}", right.code, right.subject))
    });
    issues
}

/// Returns true when a replay artifact contains a named stable diagnostic.
#[must_use]
pub fn has_replay_diagnostic(artifact: &IcedReplayArtifact, code: ReplayIssueCode) -> bool {
    artifact.diagnostics.contains(&format!("{code:?}"))
}

struct SemanticBytesInput<'a> {
    fixture_id: &'a str,
    state_hash: &'a str,
    snapshot_hash: &'a str,
    state: &'a BTreeMap<String, String>,
    effects: &'a [String],
    diagnostics: &'a [String],
}

fn semantic_bytes(input: SemanticBytesInput<'_>) -> Vec<u8> {
    use std::fmt::Write as _;

    let mut output = String::new();
    let _ = writeln!(output, "schema=iced.semantic-projection.v1");
    let _ = writeln!(output, "fixture={}", input.fixture_id);
    let _ = writeln!(output, "adapter={ADAPTER}");
    let _ = writeln!(output, "generator={GENERATOR}");
    let _ = writeln!(output, "evidence-role=semantic-projection");
    let _ = writeln!(output, "state-blake3={}", input.state_hash);
    let _ = writeln!(output, "workspace-snapshot-blake3={}", input.snapshot_hash);
    for (key, value) in input.state {
        let _ = writeln!(output, "state.{key}={value}");
    }
    let _ = writeln!(output, "effects={}", joined(input.effects));
    let _ = writeln!(output, "diagnostics={}", joined(input.diagnostics));
    output.into_bytes()
}

fn joined(values: &[String]) -> String {
    if values.is_empty() {
        "-".to_string()
    } else {
        values.join(",")
    }
}

fn artifact_path(fixture_id: &str) -> String {
    format!(
        "{ARTIFACT_ROOT}/{}.iced-semantic.txt",
        fixture_id.replace('.', "-")
    )
}

fn issue(
    code: IcedReplayIssueCode,
    subject: impl Into<String>,
    message: impl Into<String>,
) -> IcedReplayIssue {
    IcedReplayIssue::new(code, subject, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_and_negative_scripts_converge_with_shared_reducer_evidence() {
        let artifacts = iced_workspace_replay_artifacts();
        assert!(validate_iced_workspace_replay(&artifacts).is_empty());
        assert_eq!(artifacts.len(), 2);
        let positive = artifacts
            .iter()
            .find(|artifact| artifact.fixture_id == "workspace-shell.positive")
            .unwrap();
        assert_eq!(positive.state.get("focus_pane").unwrap(), "pane:task");
        assert_eq!(positive.state.get("workspace_status").unwrap(), "working");
        assert!(positive.effects.contains(&"effect.split-pane".to_string()));
        assert!(
            positive
                .effects
                .contains(&"effect.status-update".to_string())
        );
        assert!(positive.effects.contains(&"effect.focus-pane".to_string()));
        let negative = artifacts
            .iter()
            .find(|artifact| artifact.fixture_id == "workspace-shell.negative")
            .unwrap();
        assert!(has_replay_diagnostic(
            negative,
            ReplayIssueCode::DisabledAction
        ));
        assert!(has_replay_diagnostic(
            negative,
            ReplayIssueCode::ImpossibleGeometry
        ));
        assert!(has_replay_diagnostic(
            negative,
            ReplayIssueCode::UnsupportedWaitPredicate
        ));
    }

    #[test]
    fn stale_unknown_duplicate_and_missing_artifacts_fail_closed() {
        let mut artifacts = iced_workspace_replay_artifacts();
        artifacts[0].blake3 = "stale".to_string();
        artifacts[0].bytes.push(b'!');
        artifacts[1].fixture_id = "unknown".to_string();
        artifacts.push(artifacts[0].clone());
        let issues = validate_iced_workspace_replay(&artifacts);
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == IcedReplayIssueCode::StaleArtifactHash)
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == IcedReplayIssueCode::StaleArtifactBytes)
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == IcedReplayIssueCode::UnknownFixture)
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == IcedReplayIssueCode::DuplicateFixture)
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == IcedReplayIssueCode::MissingFixture)
        );
    }
}
