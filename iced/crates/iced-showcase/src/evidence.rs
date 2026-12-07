//! Typed Iced compile, replay, semantic, native, and visual evidence roles.

use std::path::Path;

use serde::Serialize;

use crate::replay::{iced_workspace_replay_artifacts, validate_iced_workspace_replay};
use crate::smoke::{NativeSmokeStatus, read_native_smoke_receipt, validate_native_smoke_receipt};

const COMPILE_RECEIPT_PATH: &str = "docs/generated/iced/compile-receipt.json";
const REPLAY_RECEIPT_PATH: &str = "docs/generated/iced/replay-receipt.json";
const NATIVE_X11_RECEIPT_PATH: &str = "docs/generated/iced/native-smoke-x11-receipt.json";
const NATIVE_WAYLAND_RECEIPT_PATH: &str = "docs/generated/iced/native-smoke-wayland-receipt.json";
/// Checked native receipts and the window path each one must record. A path without a passing
/// receipt keeps the native role incomplete; one path never stands in for another.
const NATIVE_RECEIPTS: [(&str, &str); 2] = [
    (NATIVE_X11_RECEIPT_PATH, crate::BACKEND_X11),
    (NATIVE_WAYLAND_RECEIPT_PATH, crate::BACKEND_WAYLAND),
];

/// Distinct Iced evidence role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IcedEvidenceRole {
    /// Package compile evidence only.
    Compile,
    /// Pure authoritative reducer replay.
    PureReplay,
    /// Deterministic Iced-labeled semantic bytes.
    SemanticProjection,
    /// Live native window/backend render smoke.
    NativeRenderSmoke,
    /// Approved live renderer capture bytes.
    VisualSnapshot,
}

/// Evidence completion status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcedEvidenceStatus {
    /// Role is complete through its approved adapter path.
    Complete,
    /// Role remains pending and names a next action.
    Pending,
    /// Role is unsupported and names a reason.
    Unsupported,
}

/// One artifact identity attached to an evidence role.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedEvidenceArtifact {
    /// Registered adapter identity.
    pub adapter: String,
    /// Repository-relative artifact or receipt path.
    pub path: String,
    /// BLAKE3 hash of checked bytes.
    pub blake3: String,
}

/// One typed role row in the Iced evidence matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedEvidenceRecord {
    /// Distinct evidence role.
    pub role: IcedEvidenceRole,
    /// Completion state.
    pub status: IcedEvidenceStatus,
    /// Artifacts produced by the approved role adapter.
    pub artifacts: Vec<IcedEvidenceArtifact>,
    /// Unsupported reason.
    pub reason: Option<String>,
    /// Pending next action.
    pub next_action: Option<String>,
}

/// Stable evidence matrix validation diagnostic code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IcedEvidenceIssueCode {
    /// Required role row is absent or duplicated.
    RoleCardinality,
    /// Complete role lacks an artifact.
    MissingArtifact,
    /// Artifact bytes are absent or stale.
    StaleArtifact,
    /// Adapter does not match the role's approved path.
    WrongAdapter,
    /// Pending or unsupported row lacks truthful metadata.
    MissingGapMetadata,
    /// Native receipt is invalid or records failure.
    NativeSmokeIncomplete,
    /// Semantic bytes were mislabeled as visual evidence.
    SemanticAsVisual,
    /// Visual evidence is required on this target, or its checked capture is invalid.
    VisualSnapshotInvalid,
}

/// Deterministic evidence matrix validation issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedEvidenceIssue {
    /// Stable issue code.
    pub code: IcedEvidenceIssueCode,
    /// Role, adapter, or artifact subject.
    pub subject: String,
    /// Human-readable explanation.
    pub message: String,
}

#[derive(Serialize)]
struct CompileReceipt<'a> {
    schema: &'a str,
    package: &'a str,
    package_version: &'a str,
    iced_version: &'a str,
    target: &'a str,
    backend: &'a str,
    default_features: bool,
    features: &'a [&'a str],
    command: &'a str,
    boundary: &'a str,
}

#[derive(Serialize)]
struct ReplayReceipt<'a> {
    schema: &'a str,
    adapter: &'a str,
    evidence_role: &'a str,
    artifacts: Vec<ReplayReceiptArtifact<'a>>,
}

#[derive(Serialize)]
struct ReplayReceiptArtifact<'a> {
    fixture_id: &'a str,
    state_blake3: &'a str,
    workspace_snapshot_blake3: &'a str,
    semantic_artifact: &'a str,
    semantic_blake3: &'a str,
}

/// Writes deterministic compile, replay, semantic, and visual artifacts. Native
/// smoke is produced only by the live binary path.
///
/// # Errors
///
/// Returns replay validation, serialization, directory, or write failures.
pub fn write_portable_evidence(root: impl AsRef<Path>) -> Result<(), String> {
    let root = root.as_ref();
    let artifacts = iced_workspace_replay_artifacts();
    let replay_issues = validate_iced_workspace_replay(&artifacts);
    if !replay_issues.is_empty() {
        return Err(format!("Iced replay validation failed: {replay_issues:?}"));
    }
    write_json(root.join(COMPILE_RECEIPT_PATH), &compile_receipt())?;
    for artifact in &artifacts {
        write_bytes(root.join(&artifact.path), &artifact.bytes)?;
    }
    write_json(root.join(REPLAY_RECEIPT_PATH), &replay_receipt(&artifacts))?;
    crate::visual::write_visual_evidence(root)
}

/// Builds the current evidence matrix from repository artifacts.
#[must_use]
pub fn iced_evidence_matrix(_root: impl AsRef<Path>) -> Vec<IcedEvidenceRecord> {
    let replay = iced_workspace_replay_artifacts();
    let compile = expected_artifact(
        rats_verify::renderer_target_policy::ADAPTER_ICED_COMPILE,
        COMPILE_RECEIPT_PATH,
        &json_bytes(&compile_receipt()),
    );
    let replay_receipt = expected_artifact(
        rats_verify::renderer_target_policy::ADAPTER_ICED_REPLAY,
        REPLAY_RECEIPT_PATH,
        &json_bytes(&replay_receipt(&replay)),
    );
    let semantic = replay
        .iter()
        .map(|artifact| IcedEvidenceArtifact {
            adapter: artifact.adapter.clone(),
            path: artifact.path.clone(),
            blake3: artifact.blake3.clone(),
        })
        .collect::<Vec<_>>();
    let native = NATIVE_RECEIPTS
        .iter()
        .map(|(path, backend)| {
            expected_artifact(
                rats_verify::renderer_target_policy::ADAPTER_ICED_NATIVE_SMOKE,
                path,
                &json_bytes(&crate::smoke::NativeSmokeReceipt::passed(backend)),
            )
        })
        .collect::<Vec<_>>();
    vec![
        complete_record(IcedEvidenceRole::Compile, vec![compile]),
        complete_record(IcedEvidenceRole::PureReplay, vec![replay_receipt]),
        complete_record(IcedEvidenceRole::SemanticProjection, semantic),
        complete_record(IcedEvidenceRole::NativeRenderSmoke, native),
        visual_record(),
    ]
}

/// Builds the visual role row. Bytes are exact per target, so a target without checked
/// captures reports the role pending instead of comparing against another target's bytes.
fn visual_record() -> IcedEvidenceRecord {
    let pending = |next_action: String| IcedEvidenceRecord {
        role: IcedEvidenceRole::VisualSnapshot,
        status: IcedEvidenceStatus::Pending,
        artifacts: Vec::new(),
        reason: None,
        next_action: Some(next_action),
    };
    if !crate::visual::VISUAL_TARGETS.contains(&crate::TARGET_TRIPLE) {
        return pending(format!(
            "record and review offscreen captures on {}; checked captures are exact for {}",
            crate::TARGET_TRIPLE,
            crate::visual::VISUAL_TARGETS.join(", ")
        ));
    }
    match crate::visual::capture_supported() {
        Err(error) => pending(format!("repair the offscreen capture: {error}")),
        Ok(captures) => {
            let mut artifacts = captures
                .iter()
                .map(|capture| {
                    expected_artifact(
                        rats_verify::renderer_target_policy::ADAPTER_ICED_VISUAL,
                        &crate::visual::artifact_path(&capture.fixture_id),
                        &capture.png,
                    )
                })
                .collect::<Vec<_>>();
            artifacts.push(expected_artifact(
                rats_verify::renderer_target_policy::ADAPTER_ICED_VISUAL,
                crate::visual::VISUAL_MANIFEST_PATH,
                &json_bytes(&crate::visual::manifest_for(&captures)),
            ));
            complete_record(IcedEvidenceRole::VisualSnapshot, artifacts)
        }
    }
}

/// Validates role cardinality, approved adapters, bytes/hashes, native receipt,
/// and the semantic-versus-visual boundary.
#[must_use]
pub fn validate_iced_evidence(
    root: impl AsRef<Path>,
    records: &[IcedEvidenceRecord],
) -> Vec<IcedEvidenceIssue> {
    let root = root.as_ref();
    let required = [
        IcedEvidenceRole::Compile,
        IcedEvidenceRole::PureReplay,
        IcedEvidenceRole::SemanticProjection,
        IcedEvidenceRole::NativeRenderSmoke,
        IcedEvidenceRole::VisualSnapshot,
    ];
    let mut issues = Vec::new();
    for role in required {
        if records.iter().filter(|record| record.role == role).count() != 1 {
            issues.push(evidence_issue(
                IcedEvidenceIssueCode::RoleCardinality,
                format!("{role:?}"),
                "Iced evidence role must appear exactly once",
            ));
        }
    }
    for record in records {
        validate_record(root, record, &mut issues);
    }
    if let Some(visual) = records
        .iter()
        .find(|record| record.role == IcedEvidenceRole::VisualSnapshot)
    {
        if crate::visual::VISUAL_TARGETS.contains(&crate::TARGET_TRIPLE)
            && visual.status != IcedEvidenceStatus::Complete
        {
            issues.push(evidence_issue(
                IcedEvidenceIssueCode::VisualSnapshotInvalid,
                "VisualSnapshot",
                format!(
                    "visual evidence is required on {} and must be complete",
                    crate::TARGET_TRIPLE
                ),
            ));
        }
        if visual.status == IcedEvidenceStatus::Complete {
            issues.extend(
                crate::visual::validate_visual_evidence(root)
                    .into_iter()
                    .map(|found| {
                        evidence_issue(
                            IcedEvidenceIssueCode::VisualSnapshotInvalid,
                            found.subject,
                            format!("{:?}: {}", found.code, found.message),
                        )
                    }),
            );
        }
    }
    issues.sort_by(|left, right| {
        format!("{:?}:{}", left.code, left.subject)
            .cmp(&format!("{:?}:{}", right.code, right.subject))
    });
    issues
}

fn validate_record(root: &Path, record: &IcedEvidenceRecord, issues: &mut Vec<IcedEvidenceIssue>) {
    match record.status {
        IcedEvidenceStatus::Complete if record.artifacts.is_empty() => issues.push(evidence_issue(
            IcedEvidenceIssueCode::MissingArtifact,
            format!("{:?}", record.role),
            "complete Iced evidence role requires an artifact or receipt",
        )),
        IcedEvidenceStatus::Pending
            if record
                .next_action
                .as_deref()
                .unwrap_or_default()
                .trim()
                .is_empty() =>
        {
            issues.push(evidence_issue(
                IcedEvidenceIssueCode::MissingGapMetadata,
                format!("{:?}", record.role),
                "pending Iced evidence requires a next action",
            ));
        }
        IcedEvidenceStatus::Unsupported
            if record
                .reason
                .as_deref()
                .unwrap_or_default()
                .trim()
                .is_empty() =>
        {
            issues.push(evidence_issue(
                IcedEvidenceIssueCode::MissingGapMetadata,
                format!("{:?}", record.role),
                "unsupported Iced evidence requires a reason",
            ));
        }
        IcedEvidenceStatus::Complete
        | IcedEvidenceStatus::Pending
        | IcedEvidenceStatus::Unsupported => {}
    }
    for artifact in &record.artifacts {
        let expected_adapter = adapter_for_role(record.role);
        if expected_adapter.is_none_or(|expected| expected != artifact.adapter) {
            issues.push(evidence_issue(
                IcedEvidenceIssueCode::WrongAdapter,
                &artifact.adapter,
                "artifact adapter does not match its Iced evidence role",
            ));
        }
        if record.role == IcedEvidenceRole::VisualSnapshot
            && artifact.adapter == rats_verify::renderer_target_policy::ADAPTER_ICED_SEMANTIC
        {
            issues.push(evidence_issue(
                IcedEvidenceIssueCode::SemanticAsVisual,
                &artifact.path,
                "semantic Iced bytes cannot satisfy visual snapshot evidence",
            ));
        }
        let actual_hash = std::fs::read(root.join(&artifact.path))
            .ok()
            .map(|bytes| replay_hash(&bytes));
        if actual_hash.as_deref() != Some(artifact.blake3.as_str()) {
            issues.push(evidence_issue(
                IcedEvidenceIssueCode::StaleArtifact,
                &artifact.path,
                "Iced evidence artifact is missing or has a stale hash",
            ));
        }
    }
    if record.role == IcedEvidenceRole::NativeRenderSmoke
        && record.status == IcedEvidenceStatus::Complete
    {
        validate_native_record(root, issues);
    }
}

fn validate_native_record(root: &Path, issues: &mut Vec<IcedEvidenceIssue>) {
    for (path, backend) in NATIVE_RECEIPTS {
        match read_native_smoke_receipt(root.join(path)) {
            Ok(receipt)
                if receipt.status == NativeSmokeStatus::Pass
                    && receipt.backend == backend
                    && validate_native_smoke_receipt(&receipt).is_empty() => {}
            Ok(receipt) => issues.push(evidence_issue(
                IcedEvidenceIssueCode::NativeSmokeIncomplete,
                path,
                format!(
                    "native receipt is not a passing {backend} run: status={:?} backend={} stage={} diagnostic={} issues={:?}",
                    receipt.status,
                    receipt.backend,
                    receipt.stage,
                    receipt.diagnostic.as_deref().unwrap_or("none"),
                    validate_native_smoke_receipt(&receipt)
                ),
            )),
            Err(error) => issues.push(evidence_issue(
                IcedEvidenceIssueCode::NativeSmokeIncomplete,
                path,
                format!("native receipt cannot be read: {error}"),
            )),
        }
    }
}

fn adapter_for_role(role: IcedEvidenceRole) -> Option<&'static str> {
    match role {
        IcedEvidenceRole::Compile => {
            Some(rats_verify::renderer_target_policy::ADAPTER_ICED_COMPILE)
        }
        IcedEvidenceRole::PureReplay => {
            Some(rats_verify::renderer_target_policy::ADAPTER_ICED_REPLAY)
        }
        IcedEvidenceRole::SemanticProjection => {
            Some(rats_verify::renderer_target_policy::ADAPTER_ICED_SEMANTIC)
        }
        IcedEvidenceRole::NativeRenderSmoke => {
            Some(rats_verify::renderer_target_policy::ADAPTER_ICED_NATIVE_SMOKE)
        }
        IcedEvidenceRole::VisualSnapshot => {
            Some(rats_verify::renderer_target_policy::ADAPTER_ICED_VISUAL)
        }
    }
}

fn complete_record(
    role: IcedEvidenceRole,
    artifacts: Vec<IcedEvidenceArtifact>,
) -> IcedEvidenceRecord {
    IcedEvidenceRecord {
        role,
        status: IcedEvidenceStatus::Complete,
        artifacts,
        reason: None,
        next_action: None,
    }
}

fn expected_artifact(adapter: &str, path: &str, bytes: &[u8]) -> IcedEvidenceArtifact {
    IcedEvidenceArtifact {
        adapter: adapter.to_string(),
        path: path.to_string(),
        blake3: replay_hash(bytes),
    }
}

fn compile_receipt() -> CompileReceipt<'static> {
    CompileReceipt {
        schema: "iced.compile-receipt.v1",
        package: "iced-showcase",
        package_version: env!("CARGO_PKG_VERSION"),
        iced_version: crate::ICED_VERSION,
        target: crate::TARGET_TRIPLE,
        backend: crate::iced_backend(),
        default_features: false,
        features: &crate::ICED_FEATURES,
        command: "cargo test -p iced-widgets -p iced-showcase --all-targets",
        boundary: "Iced, winit, tiny-skia, and executor dependencies terminate in iced-widgets and iced-showcase",
    }
}

fn replay_receipt(artifacts: &[crate::replay::IcedReplayArtifact]) -> ReplayReceipt<'_> {
    ReplayReceipt {
        schema: "iced.replay-receipt.v1",
        adapter: rats_verify::renderer_target_policy::ADAPTER_ICED_REPLAY,
        evidence_role: "pure-replay",
        artifacts: artifacts
            .iter()
            .map(|artifact| ReplayReceiptArtifact {
                fixture_id: &artifact.fixture_id,
                state_blake3: &artifact.state_hash,
                workspace_snapshot_blake3: &artifact.snapshot_hash,
                semantic_artifact: &artifact.path,
                semantic_blake3: &artifact.blake3,
            })
            .collect(),
    }
}

fn write_json(path: impl AsRef<Path>, value: &impl Serialize) -> Result<(), String> {
    write_bytes(path, &json_bytes(value))
}

pub(crate) fn json_bytes(value: &impl Serialize) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(value)
        .expect("built-in Iced receipt values are JSON serializable");
    bytes.push(b'\n');
    bytes
}

pub(crate) fn write_bytes(path: impl AsRef<Path>, bytes: &[u8]) -> Result<(), String> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    std::fs::write(path, bytes).map_err(|error| error.to_string())
}

fn evidence_issue(
    code: IcedEvidenceIssueCode,
    subject: impl Into<String>,
    message: impl Into<String>,
) -> IcedEvidenceIssue {
    IcedEvidenceIssue {
        code,
        subject: subject.into(),
        message: message.into(),
    }
}

fn replay_hash(bytes: &[u8]) -> String {
    ratcore::hash::blake3_hex(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_adapters_are_distinct_and_visual_is_complete_only_where_captures_are_checked_in() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let mut records = iced_evidence_matrix(&root);
        assert_eq!(records.len(), 5);
        if owns_checked_evidence() {
            assert!(
                validate_iced_evidence(&root, &records).is_empty(),
                "checked evidence should match canonical generation"
            );
        }
        let adapters = records
            .iter()
            .flat_map(|record| record.artifacts.iter().map(|artifact| &artifact.adapter))
            .collect::<std::collections::BTreeSet<_>>();
        let visual = records
            .iter()
            .find(|record| record.role == IcedEvidenceRole::VisualSnapshot)
            .unwrap();
        if crate::visual::VISUAL_TARGETS.contains(&crate::TARGET_TRIPLE) {
            assert!(adapters.len() >= 5, "{adapters:?}");
            assert_eq!(visual.status, IcedEvidenceStatus::Complete);
            assert!(
                visual.artifacts.iter().all(|artifact| artifact.adapter
                    == rats_verify::renderer_target_policy::ADAPTER_ICED_VISUAL),
                "visual evidence comes only from the visual adapter"
            );
            assert!(
                visual
                    .artifacts
                    .iter()
                    .any(|artifact| artifact.path == crate::visual::VISUAL_MANIFEST_PATH),
                "the manifest is part of the role"
            );
        } else {
            assert_eq!(visual.status, IcedEvidenceStatus::Pending);
            assert!(visual.artifacts.is_empty());
            assert!(visual.next_action.is_some());
        }

        records
            .iter_mut()
            .find(|record| record.role == IcedEvidenceRole::SemanticProjection)
            .and_then(|record| record.artifacts.first_mut())
            .expect("semantic artifact")
            .blake3 = "stale".to_string();
        assert!(
            validate_iced_evidence(&root, &records)
                .iter()
                .any(|issue| { issue.code == IcedEvidenceIssueCode::StaleArtifact })
        );
    }

    #[test]
    fn semantic_artifact_cannot_be_reclassified_as_visual() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let mut records = iced_evidence_matrix(&root);
        let semantic = records
            .iter()
            .find(|record| record.role == IcedEvidenceRole::SemanticProjection)
            .and_then(|record| record.artifacts.first())
            .cloned()
            .unwrap_or(IcedEvidenceArtifact {
                adapter: rats_verify::renderer_target_policy::ADAPTER_ICED_SEMANTIC.to_string(),
                path: "missing".to_string(),
                blake3: "missing".to_string(),
            });
        records.push(IcedEvidenceRecord {
            role: IcedEvidenceRole::VisualSnapshot,
            status: IcedEvidenceStatus::Complete,
            artifacts: vec![semantic],
            reason: None,
            next_action: None,
        });
        let issues = validate_iced_evidence(&root, &records);
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == IcedEvidenceIssueCode::RoleCardinality)
        );
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == IcedEvidenceIssueCode::SemanticAsVisual)
        );
    }

    #[test]
    fn visual_evidence_is_required_on_the_target_that_owns_the_captures() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let mut records = iced_evidence_matrix(&root);
        let visual = records
            .iter_mut()
            .find(|record| record.role == IcedEvidenceRole::VisualSnapshot)
            .expect("visual row");
        visual.status = IcedEvidenceStatus::Pending;
        visual.artifacts.clear();
        visual.next_action = Some("capture later".to_string());
        let issues = validate_iced_evidence(&root, &records);
        assert_eq!(
            issues
                .iter()
                .any(|issue| issue.code == IcedEvidenceIssueCode::VisualSnapshotInvalid),
            crate::visual::VISUAL_TARGETS.contains(&crate::TARGET_TRIPLE),
            "a pending visual role is a gap only on targets that own no checked captures: {issues:?}"
        );
    }

    #[test]
    fn a_drifted_visual_capture_fails_the_matrix_with_the_visual_diagnostic() {
        if !crate::visual::VISUAL_TARGETS.contains(&crate::TARGET_TRIPLE) {
            return; // Checked captures are exact for the listed targets only.
        }
        let root =
            std::env::temp_dir().join(format!("iced-evidence-visual-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        write_portable_evidence(&root).expect("generate");
        let records = iced_evidence_matrix(&root);
        let artifact = root.join(crate::visual::artifact_path("theme.tokens"));
        let mut bytes = std::fs::read(&artifact).expect("artifact");
        let last = bytes.len() - 1;
        bytes[last] ^= 0x01;
        std::fs::write(&artifact, bytes).expect("drift");
        let issues = validate_iced_evidence(&root, &records);
        assert!(
            issues
                .iter()
                .any(|issue| issue.code == IcedEvidenceIssueCode::StaleArtifact
                    && issue.subject.ends_with("theme-tokens.iced-visual.png")),
            "{issues:?}"
        );
        assert!(
            issues.iter().any(
                |issue| issue.code == IcedEvidenceIssueCode::VisualSnapshotInvalid
                    && issue.message.starts_with("BytesDrifted")
            ),
            "{issues:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_failed_native_smoke_keeps_the_native_role_incomplete_and_names_the_path_and_stage() {
        if !owns_checked_evidence() {
            return; // The receipts and their backend labels are exact for the checked target.
        }
        let root = native_scratch_root("failed");
        let records = iced_evidence_matrix(&root);
        let baseline = validate_iced_evidence(&root, &records);
        assert!(
            baseline.is_empty(),
            "the evidence with a passing receipt per path is consistent before the failure: {baseline:?}"
        );
        crate::smoke::write_native_smoke_receipt(
            root.join(NATIVE_WAYLAND_RECEIPT_PATH),
            &crate::smoke::NativeSmokeReceipt::deadline_exceeded(
                crate::BACKEND_WAYLAND,
                crate::smoke::SmokeProgress::InitialRender,
            ),
        )
        .expect("overwrite the Wayland receipt with a stalled run");
        let issues = validate_iced_evidence(&root, &records);
        let native = |path: &str| {
            issues
                .iter()
                .filter(|issue| {
                    issue.code == IcedEvidenceIssueCode::NativeSmokeIncomplete
                        && issue.subject == path
                })
                .collect::<Vec<_>>()
        };
        let wayland = native(NATIVE_WAYLAND_RECEIPT_PATH);
        assert!(
            wayland
                .iter()
                .any(|issue| issue.message.contains("status=Fail")
                    && issue.message.contains("backend=tiny-skia+wayland+winit")
                    && issue.message.contains("stage=interaction")
                    && issue.message.contains("did not complete within")),
            "a stalled run must be reported with its path and stage, not as a generic mismatch: {issues:?}"
        );
        assert!(
            native(NATIVE_X11_RECEIPT_PATH).is_empty(),
            "a failing Wayland run must not taint the passing X11 receipt: {issues:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_passing_receipt_for_one_window_path_cannot_satisfy_the_other_path() {
        if !owns_checked_evidence() {
            return;
        }
        let root = native_scratch_root("cross-path");
        let records = iced_evidence_matrix(&root);
        crate::smoke::write_native_smoke_receipt(
            root.join(NATIVE_WAYLAND_RECEIPT_PATH),
            &crate::smoke::NativeSmokeReceipt::passed(crate::BACKEND_X11),
        )
        .expect("copy the X11 pass into the Wayland slot");
        let issues = validate_iced_evidence(&root, &records);
        assert!(
            issues.iter().any(
                |issue| issue.code == IcedEvidenceIssueCode::NativeSmokeIncomplete
                    && issue.subject == NATIVE_WAYLAND_RECEIPT_PATH
                    && issue
                        .message
                        .contains("not a passing tiny-skia+wayland+winit run")
            ),
            "{issues:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_window_path_with_no_receipt_keeps_the_native_role_incomplete() {
        if !owns_checked_evidence() {
            return;
        }
        for (index, (path, _)) in BOTH_WINDOW_PATHS.iter().enumerate() {
            let root = native_scratch_root(&format!("missing-{index}"));
            let records = iced_evidence_matrix(&root);
            std::fs::remove_file(root.join(path)).expect("remove the receipt");
            let issues = validate_iced_evidence(&root, &records);
            assert!(
                issues.iter().any(|issue| issue.code
                    == IcedEvidenceIssueCode::NativeSmokeIncomplete
                    && issue.subject == *path
                    && issue.message.contains("cannot be read")),
                "the native role must require a receipt for {path}: {issues:?}"
            );
            let _ = std::fs::remove_dir_all(&root);
        }
    }

    /// Both Linux window paths and the backend each receipt must record. The list is spelled
    /// out here, not taken from the implementation's own list, so that dropping a path from
    /// the implementation fails the tests instead of silently shrinking them.
    const BOTH_WINDOW_PATHS: [(&str, &str); 2] = [
        (
            "docs/generated/iced/native-smoke-x11-receipt.json",
            "tiny-skia+x11+winit",
        ),
        (
            "docs/generated/iced/native-smoke-wayland-receipt.json",
            "tiny-skia+wayland+winit",
        ),
    ];

    /// Checked evidence is exact per target. A target that owns none skips the comparisons
    /// against it, the way the visual role reports itself pending there.
    fn owns_checked_evidence() -> bool {
        crate::visual::VISUAL_TARGETS.contains(&crate::TARGET_TRIPLE)
    }

    /// A scratch root holding generated evidence plus the live-run receipts for both Linux
    /// window paths, which native runs place rather than generation.
    fn native_scratch_root(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "iced-evidence-native-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        write_portable_evidence(&root).expect("generate");
        for (path, backend) in BOTH_WINDOW_PATHS {
            crate::smoke::write_native_smoke_receipt(
                root.join(path),
                &crate::smoke::NativeSmokeReceipt::passed(backend),
            )
            .expect("place the live-run receipt");
        }
        root
    }

    /// The root manifest is the audited requirement: an exact pin, defaults off, these features.
    const ROOT_MANIFEST: &str = include_str!("../../../../Cargo.toml");

    #[test]
    fn the_compile_receipt_the_constants_and_the_workspace_manifest_agree_on_the_audited_iced_requirement()
     {
        let line = ROOT_MANIFEST
            .lines()
            .find(|line| line.starts_with("iced = {"))
            .expect("the workspace declares the iced requirement");
        assert!(
            line.contains("git = \"https://github.com/ibaryshnikov/iced\""),
            "{line}"
        );
        assert!(
            line.contains(&format!("rev = \"{}\"", crate::ICED_REVISION)),
            "{line}"
        );
        assert!(line.contains("default-features = false"), "{line}");
        let manifest_features = line
            .split("features = [")
            .nth(1)
            .and_then(|rest| rest.split(']').next())
            .expect("a feature list")
            .split(',')
            .map(|feature| feature.trim().trim_matches('"'))
            .collect::<std::collections::BTreeSet<_>>();
        let audited = crate::ICED_FEATURES
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            manifest_features, audited,
            "the manifest and ICED_FEATURES list the same features"
        );
        let mut sorted = crate::ICED_FEATURES;
        sorted.sort_unstable();
        assert_eq!(crate::ICED_FEATURES, sorted, "ICED_FEATURES stays sorted");

        let receipt = serde_json::to_value(compile_receipt()).expect("serializable receipt");
        assert_eq!(receipt["features"], serde_json::json!(crate::ICED_FEATURES));
        assert_eq!(receipt["iced_version"], crate::ICED_VERSION);
        let boundary = receipt["boundary"].as_str().expect("a boundary statement");
        assert!(
            boundary.contains("iced-widgets") && boundary.contains("iced-showcase"),
            "the boundary names both Iced packages: {boundary}"
        );
    }
}
