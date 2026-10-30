//! Native Iced render-smoke receipt schema and validation.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Checked native smoke receipt schema.
pub const NATIVE_SMOKE_SCHEMA: &str = "iced.native-smoke.v1";
/// Checked native smoke fixture set.
pub const NATIVE_SMOKE_FIXTURES: &[&str] = &[
    "theme.tokens",
    "chrome.shell",
    "workspace-shell.positive",
    "workspace-shell.negative",
];
const FAILURE_STAGES: &[&str] = &[
    "display-preflight",
    "graphics-adapter",
    "font-load",
    "timeout",
    "unsupported-platform",
    "backend-initialization",
    "render-initialization",
    "initial-render",
    "interaction",
    "post-interaction-render",
    "close-before-complete",
];

/// Native render-smoke status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NativeSmokeStatus {
    /// Window/backend/render/interaction sequence passed.
    Pass,
    /// One classified native stage failed.
    Fail,
}

/// Deterministic native Iced smoke receipt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NativeSmokeReceipt {
    /// Receipt schema.
    pub schema: String,
    /// Pass or fail.
    pub status: NativeSmokeStatus,
    /// Last reached or failed stage.
    pub stage: String,
    /// Cargo target triple.
    pub target: String,
    /// Pinned Iced release.
    pub iced_version: String,
    /// Selected renderer/window backend.
    pub backend: String,
    /// Fixed fixture identities mounted by the smoke.
    pub fixture_ids: Vec<String>,
    /// Whether initial native redraw evidence was observed.
    pub initial_render: bool,
    /// Bounded interaction delivered through the Iced update path.
    pub interaction: String,
    /// Whether the shared transition accepted the interaction.
    pub interaction_accepted: bool,
    /// Whether a redraw was observed after accepted interaction state.
    pub post_interaction_render: bool,
    /// Deterministic exit classification.
    pub exit_reason: String,
    /// Classified runtime diagnostic for failures.
    pub diagnostic: Option<String>,
}

impl NativeSmokeReceipt {
    /// Builds the accepted native smoke receipt.
    #[must_use]
    pub fn passed() -> Self {
        Self {
            schema: NATIVE_SMOKE_SCHEMA.to_string(),
            status: NativeSmokeStatus::Pass,
            stage: "post-interaction-render".to_string(),
            target: crate::TARGET_TRIPLE.to_string(),
            iced_version: crate::ICED_VERSION.to_string(),
            backend: crate::ICED_BACKEND.to_string(),
            fixture_ids: NATIVE_SMOKE_FIXTURES
                .iter()
                .map(|fixture| (*fixture).to_string())
                .collect(),
            initial_render: true,
            interaction: "workspace-shell.positive".to_string(),
            interaction_accepted: true,
            post_interaction_render: true,
            exit_reason: "bounded-smoke-complete".to_string(),
            diagnostic: None,
        }
    }

    /// Builds a fail-closed stage receipt.
    #[must_use]
    pub fn failed(stage: impl Into<String>, diagnostic: impl Into<String>) -> Self {
        Self {
            schema: NATIVE_SMOKE_SCHEMA.to_string(),
            status: NativeSmokeStatus::Fail,
            stage: stage.into(),
            target: crate::TARGET_TRIPLE.to_string(),
            iced_version: crate::ICED_VERSION.to_string(),
            backend: crate::ICED_BACKEND.to_string(),
            fixture_ids: NATIVE_SMOKE_FIXTURES
                .iter()
                .map(|fixture| (*fixture).to_string())
                .collect(),
            initial_render: false,
            interaction: "workspace-shell.positive".to_string(),
            interaction_accepted: false,
            post_interaction_render: false,
            exit_reason: "native-smoke-failed".to_string(),
            diagnostic: Some(diagnostic.into()),
        }
    }
}

/// Stable native receipt diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeSmokeIssueCode {
    /// Receipt schema is unsupported.
    UnsupportedSchema,
    /// Target, Iced release, or backend differs from the pinned configuration.
    EnvironmentMismatch,
    /// Fixed fixture identity or order is stale.
    FixtureMismatch,
    /// Passing receipt lacks render or interaction evidence.
    IncompletePass,
    /// Failure receipt lacks a classified stage or diagnostic.
    UnclassifiedFailure,
    /// Failure stage is outside the bounded native smoke vocabulary.
    UnsupportedFailureStage,
}

/// Deterministic native receipt validation diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeSmokeIssue {
    /// Stable diagnostic code.
    pub code: NativeSmokeIssueCode,
    /// Field subject.
    pub subject: String,
    /// Human-readable explanation.
    pub message: String,
}

/// Validates native receipt structure while preserving pass/fail status as
/// evidence rather than silently converting failure into success.
#[must_use]
pub fn validate_native_smoke_receipt(receipt: &NativeSmokeReceipt) -> Vec<NativeSmokeIssue> {
    let mut issues = Vec::new();
    if receipt.schema != NATIVE_SMOKE_SCHEMA {
        issues.push(smoke_issue(
            NativeSmokeIssueCode::UnsupportedSchema,
            "schema",
            "native Iced smoke receipt schema is unsupported",
        ));
    }
    if receipt.target != crate::TARGET_TRIPLE
        || receipt.iced_version != crate::ICED_VERSION
        || receipt.backend != crate::ICED_BACKEND
    {
        issues.push(smoke_issue(
            NativeSmokeIssueCode::EnvironmentMismatch,
            "environment",
            "native Iced target, version, or backend does not match the pinned configuration",
        ));
    }
    let expected = NATIVE_SMOKE_FIXTURES
        .iter()
        .map(|fixture| (*fixture).to_string())
        .collect::<Vec<_>>();
    if receipt.fixture_ids != expected {
        issues.push(smoke_issue(
            NativeSmokeIssueCode::FixtureMismatch,
            "fixture_ids",
            "native Iced smoke fixture set is stale or reordered",
        ));
    }
    match receipt.status {
        NativeSmokeStatus::Pass
            if !receipt.initial_render
                || !receipt.interaction_accepted
                || !receipt.post_interaction_render
                || receipt.stage != "post-interaction-render"
                || receipt.exit_reason != "bounded-smoke-complete"
                || receipt.diagnostic.is_some() =>
        {
            issues.push(smoke_issue(
                NativeSmokeIssueCode::IncompletePass,
                "status",
                "passing native receipt requires initial and post-interaction render evidence",
            ));
        }
        NativeSmokeStatus::Fail
            if receipt.stage.trim().is_empty()
                || receipt
                    .diagnostic
                    .as_deref()
                    .unwrap_or_default()
                    .trim()
                    .is_empty() =>
        {
            issues.push(smoke_issue(
                NativeSmokeIssueCode::UnclassifiedFailure,
                "diagnostic",
                "failed native receipt requires a stage and diagnostic",
            ));
        }
        NativeSmokeStatus::Pass | NativeSmokeStatus::Fail => {}
    }
    if receipt.status == NativeSmokeStatus::Fail
        && !FAILURE_STAGES.contains(&receipt.stage.as_str())
    {
        issues.push(smoke_issue(
            NativeSmokeIssueCode::UnsupportedFailureStage,
            "stage",
            "failed native receipt stage is outside the bounded vocabulary",
        ));
    }
    issues
}

/// Writes one canonical JSON receipt.
///
/// # Errors
///
/// Returns filesystem or JSON serialization failures.
pub fn write_native_smoke_receipt(
    path: impl AsRef<Path>,
    receipt: &NativeSmokeReceipt,
) -> Result<(), String> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let bytes = serde_json::to_vec_pretty(receipt).map_err(|error| error.to_string())?;
    let mut content = bytes;
    content.push(b'\n');
    std::fs::write(path, content).map_err(|error| error.to_string())
}

/// Reads and parses one JSON receipt.
///
/// # Errors
///
/// Returns filesystem or JSON decoding failures.
pub fn read_native_smoke_receipt(path: impl AsRef<Path>) -> Result<NativeSmokeReceipt, String> {
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    serde_json::from_slice(&bytes).map_err(|error| error.to_string())
}

fn smoke_issue(
    code: NativeSmokeIssueCode,
    subject: impl Into<String>,
    message: impl Into<String>,
) -> NativeSmokeIssue {
    NativeSmokeIssue {
        code,
        subject: subject.into(),
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn successful_and_classified_failure_receipts_validate_without_conflation() {
        let passed = NativeSmokeReceipt::passed();
        assert!(validate_native_smoke_receipt(&passed).is_empty());
        for stage in [
            "display-preflight",
            "graphics-adapter",
            "font-load",
            "timeout",
            "unsupported-platform",
            "backend-initialization",
            "render-initialization",
        ] {
            let failed = NativeSmokeReceipt::failed(stage, format!("{stage} failed"));
            assert!(
                validate_native_smoke_receipt(&failed).is_empty(),
                "stage={stage}"
            );
            assert_eq!(failed.status, NativeSmokeStatus::Fail);
        }
    }

    #[test]
    fn stale_environment_fixture_and_incomplete_pass_fail_closed() {
        let mut receipt = NativeSmokeReceipt::passed();
        receipt.backend = "wgpu".to_string();
        receipt.fixture_ids.pop();
        receipt.post_interaction_render = false;
        let issues = validate_native_smoke_receipt(&receipt);
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == NativeSmokeIssueCode::EnvironmentMismatch)
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == NativeSmokeIssueCode::FixtureMismatch)
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == NativeSmokeIssueCode::IncompletePass)
        );

        let unknown = NativeSmokeReceipt::failed("unknown-stage", "failed");
        assert!(
            validate_native_smoke_receipt(&unknown)
                .iter()
                .any(|issue| { issue.code == NativeSmokeIssueCode::UnsupportedFailureStage })
        );
    }
}
