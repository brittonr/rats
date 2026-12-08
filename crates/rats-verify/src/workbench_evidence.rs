//! Workbench per-surface runtime evidence admission.
//!
//! One model receipt proves equal behavior across surfaces; it is not runtime
//! evidence. This module parses the checked Workbench runtime table and keeps
//! every exact surface cell honest: only a direct runtime receipt may mark a
//! runtime cell `pass`, and a cell whose only receipt is a model, replay,
//! compile, or host-test receipt is `missing` with the exact mounted run it
//! still needs.

use std::collections::BTreeSet;

/// Checked Workbench runtime evidence table.
pub const RUNTIME_STATUS_PATH: &str = "docs/generated/workbench/runtime-status.tsv";

/// Exact column header for the checked runtime table.
pub const RUNTIME_STATUS_HEADER: &str = "cell\tstatus\tevidence\tblocker";

const MODEL_CELL: &str = "model-and-cross-surface";
const COMPILE_CELL: &str = "met-workbench-wasm32-compile";
const HOST_TEST_CELLS: &[&str] = &[
    "portal-host-shared-projection",
    "iced-mobile-shared-update-path",
    "subwayrat-tui-test-backend",
];
const RUNTIME_CELLS: &[&str] = &[
    "subwayrat-tui-linux-pty",
    "iced-linux-x11",
    "iced-linux-wayland",
    "mobile-iced-android",
    "pixel-9-pro-fold-android",
    "meteorite-exact-chromium",
    "ratzilla-exact-chromium",
    "portal-exact-chromium-keyboard-tree",
    "windows-macos-ios",
];

/// Published status of one Workbench surface cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RuntimeCellStatus {
    /// A direct runtime receipt for the exact surface exists.
    Pass,
    /// A runtime attempt or prerequisite is blocked, with a reason.
    Blocked,
    /// No matching runtime receipt exists; a next action names the missing run.
    Missing,
}

impl RuntimeCellStatus {
    /// Returns the stable table spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Blocked => "blocked",
            Self::Missing => "missing",
        }
    }

    /// Parses a stable table spelling.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "pass" => Some(Self::Pass),
            "blocked" => Some(Self::Blocked),
            "missing" => Some(Self::Missing),
            _ => None,
        }
    }
}

/// Role a checked Workbench cell plays in the evidence table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RuntimeCellRole {
    /// Model and cross-surface receipt comparison.
    ModelReceipt,
    /// Exact-target compilation only.
    CompileReceipt,
    /// A host test, test backend, or shared update path.
    HostTest,
    /// An exact surface runtime cell.
    Runtime,
}

impl RuntimeCellRole {
    /// Classifies a checked cell identity.
    #[must_use]
    pub fn for_cell(cell: &str) -> Option<Self> {
        if cell == MODEL_CELL {
            return Some(Self::ModelReceipt);
        }
        if cell == COMPILE_CELL {
            return Some(Self::CompileReceipt);
        }
        if HOST_TEST_CELLS.contains(&cell) {
            return Some(Self::HostTest);
        }
        RUNTIME_CELLS.contains(&cell).then_some(Self::Runtime)
    }

    /// Returns the stable role spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ModelReceipt => "model-receipt",
            Self::CompileReceipt => "compile-receipt",
            Self::HostTest => "host-test",
            Self::Runtime => "runtime",
        }
    }

    /// Returns whether this role is an exact surface runtime cell.
    #[must_use]
    pub const fn is_runtime(self) -> bool {
        matches!(self, Self::Runtime)
    }
}

/// Kind of receipt or command recorded in one evidence field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RuntimeEvidenceKind {
    /// No receipt or command is recorded.
    None,
    /// A model, replay, or cross-surface receipt.
    ModelReceipt,
    /// An exact-target compilation.
    CompileReceipt,
    /// A host test command.
    HostTest,
    /// A renderer test-backend receipt.
    TestBackendReceipt,
    /// A direct runtime receipt bound to a surface.
    RuntimeReceipt,
    /// Unclassified evidence text.
    Unknown,
}

impl RuntimeEvidenceKind {
    /// Returns the stable kind spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::ModelReceipt => "model-receipt",
            Self::CompileReceipt => "compile-receipt",
            Self::HostTest => "host-test",
            Self::TestBackendReceipt => "test-backend-receipt",
            Self::RuntimeReceipt => "runtime-receipt",
            Self::Unknown => "unknown",
        }
    }

    /// Returns whether evidence of this kind is a direct runtime receipt.
    #[must_use]
    pub const fn is_runtime(self) -> bool {
        matches!(self, Self::RuntimeReceipt)
    }
}

/// Classifies one evidence field.
#[must_use]
pub fn classify_evidence(evidence: &str) -> RuntimeEvidenceKind {
    let text = evidence.trim();
    if text.is_empty() || text == "-" {
        return RuntimeEvidenceKind::None;
    }
    if text.contains(".receipt") {
        if text.contains("test-backend") {
            return RuntimeEvidenceKind::TestBackendReceipt;
        }
        return RuntimeEvidenceKind::RuntimeReceipt;
    }
    if text.contains("cargo xtask check workbench")
        || text.contains("cross-surface")
        || text.contains("reference_trace")
    {
        return RuntimeEvidenceKind::ModelReceipt;
    }
    if text.starts_with("cargo check") || text.contains("--target wasm32-unknown-unknown") {
        return RuntimeEvidenceKind::CompileReceipt;
    }
    if text.starts_with("cargo test") {
        return RuntimeEvidenceKind::HostTest;
    }
    RuntimeEvidenceKind::Unknown
}

/// One claimed runtime cell offered to admission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuntimeCellClaim<'a> {
    /// Checked cell identity.
    pub cell: &'a str,
    /// Claimed published status.
    pub status: RuntimeCellStatus,
    /// Recorded evidence or command.
    pub evidence: &'a str,
    /// Recorded blocker or next action.
    pub reason: &'a str,
}

/// Admission decision for one runtime cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeCellAdmission {
    /// Checked cell identity.
    pub cell: String,
    /// Cell role.
    pub role: RuntimeCellRole,
    /// Admitted status.
    pub status: RuntimeCellStatus,
    /// Classified evidence kind.
    pub evidence_kind: RuntimeEvidenceKind,
    /// Exact missing run when status is [`RuntimeCellStatus::Missing`].
    pub next_action: Option<String>,
}

/// Admits one runtime cell from its claimed status and evidence.
///
/// A model, replay, compile, or host-test receipt never supports a runtime
/// cell. When one is offered, the cell is admitted as `missing` and carries
/// the direct runtime run it still needs.
#[must_use]
pub fn admit_runtime_cell(claim: &RuntimeCellClaim<'_>) -> RuntimeCellAdmission {
    let role = RuntimeCellRole::for_cell(claim.cell).unwrap_or(RuntimeCellRole::Runtime);
    let evidence_kind = classify_evidence(claim.evidence);
    let model_only = matches!(
        evidence_kind,
        RuntimeEvidenceKind::ModelReceipt
            | RuntimeEvidenceKind::CompileReceipt
            | RuntimeEvidenceKind::HostTest
            | RuntimeEvidenceKind::TestBackendReceipt
    );
    let status = match (claim.status, evidence_kind) {
        (RuntimeCellStatus::Pass, RuntimeEvidenceKind::RuntimeReceipt) => RuntimeCellStatus::Pass,
        (RuntimeCellStatus::Pass, _) => RuntimeCellStatus::Missing,
        (RuntimeCellStatus::Blocked, _) if model_only => RuntimeCellStatus::Missing,
        (status, _) => status,
    };
    let next_action = match status {
        RuntimeCellStatus::Missing => Some(missing_next_action(claim.cell)),
        RuntimeCellStatus::Blocked if !claim.reason.trim().is_empty() => {
            Some(claim.reason.trim().to_string())
        }
        RuntimeCellStatus::Blocked | RuntimeCellStatus::Pass => None,
    };
    RuntimeCellAdmission {
        cell: claim.cell.to_string(),
        role,
        status,
        evidence_kind,
        next_action,
    }
}

/// Returns the next action required to promote one missing runtime cell.
#[must_use]
pub fn missing_next_action(cell: &str) -> String {
    match cell {
        "meteorite-exact-chromium" => {
            "build a dx met-workbench bundle and run the exact-Chromium scenario harness, then record its direct runtime receipt".to_string()
        }
        "ratzilla-exact-chromium" => {
            "build a dx rat-workbench bundle and run the exact-Chromium scenario harness, then record its direct runtime receipt".to_string()
        }
        "portal-exact-chromium-keyboard-tree" => {
            "add a portal browser bundle and run the exact-Chromium keyboard/tree scenario harness, then record its direct runtime receipt".to_string()
        }
        "windows-macos-ios" => "out of scope for this change".to_string(),
        _ => format!(
            "record a direct runtime receipt for {cell}; model, replay, compile, and host-test receipts do not satisfy a runtime cell"
        ),
    }
}

/// Stable diagnostic code for one Workbench evidence issue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WorkbenchEvidenceIssueCode {
    /// The table header is missing or malformed.
    MalformedHeader,
    /// A row does not have exactly four tab-separated fields.
    MalformedRow,
    /// A cell identity appears more than once.
    DuplicateCell,
    /// A cell identity is not registered in the Workbench evidence policy.
    UnknownCell,
    /// A registered runtime cell is missing from the table.
    MissingCell,
    /// A status is not `pass`, `blocked`, or `missing`.
    UnknownStatus,
    /// A passing cell records no evidence.
    MissingEvidence,
    /// A blocked cell records no blocker.
    MissingReason,
    /// A missing cell records no next action.
    MissingNextAction,
    /// Evidence text cannot be classified.
    UnknownEvidenceKind,
    /// Evidence kind does not match the cell role.
    EvidenceKindMismatch,
    /// A model or replay receipt claims a runtime cell.
    ModelReceiptClaimsRuntime,
    /// A compile or host-test receipt claims a runtime cell.
    NonRuntimeReceiptClaimsRuntime,
    /// A runtime cell carries non-runtime evidence and must be `missing`.
    RuntimeCellMustBeMissing,
    /// A direct runtime receipt lacks its content digest.
    RuntimeReceiptWithoutDigest,
}

impl WorkbenchEvidenceIssueCode {
    /// Returns the stable diagnostic spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MalformedHeader => "malformed-header",
            Self::MalformedRow => "malformed-row",
            Self::DuplicateCell => "duplicate-cell",
            Self::UnknownCell => "unknown-cell",
            Self::MissingCell => "missing-cell",
            Self::UnknownStatus => "unknown-status",
            Self::MissingEvidence => "missing-evidence",
            Self::MissingReason => "missing-reason",
            Self::MissingNextAction => "missing-next-action",
            Self::UnknownEvidenceKind => "unknown-evidence-kind",
            Self::EvidenceKindMismatch => "evidence-kind-mismatch",
            Self::ModelReceiptClaimsRuntime => "model-receipt-claims-runtime",
            Self::NonRuntimeReceiptClaimsRuntime => "non-runtime-receipt-claims-runtime",
            Self::RuntimeCellMustBeMissing => "runtime-cell-must-be-missing",
            Self::RuntimeReceiptWithoutDigest => "runtime-receipt-without-digest",
        }
    }
}

/// One deterministic Workbench evidence issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkbenchEvidenceIssue {
    /// Stable diagnostic code.
    pub code: WorkbenchEvidenceIssueCode,
    /// Affected cell identity.
    pub cell: String,
    /// Affected field name.
    pub subject: String,
    /// Human-readable diagnostic.
    pub message: String,
}

impl WorkbenchEvidenceIssue {
    fn new(
        code: WorkbenchEvidenceIssueCode,
        cell: impl Into<String>,
        subject: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            code,
            cell: cell.into(),
            subject: subject.into(),
            message: message.into(),
        }
    }
}

/// One parsed runtime table row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeStatusRow {
    /// Cell identity.
    pub cell: String,
    /// Cell role.
    pub role: RuntimeCellRole,
    /// Published status.
    pub status: RuntimeCellStatus,
    /// Recorded evidence or command.
    pub evidence: String,
    /// Classified evidence kind.
    pub evidence_kind: RuntimeEvidenceKind,
    /// Recorded blocker or next action.
    pub reason: String,
}

/// Validation report for the Workbench runtime evidence table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeStatusReport {
    /// Parsed rows in table order.
    pub rows: Vec<RuntimeStatusRow>,
    /// Runtime cell admissions in table order.
    pub admissions: Vec<RuntimeCellAdmission>,
    /// Deterministic issues.
    pub issues: Vec<WorkbenchEvidenceIssue>,
}

impl RuntimeStatusReport {
    /// Returns true when the table is admitted without issues.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }

    /// Returns the one-line failure summary used by receipts.
    #[must_use]
    pub fn summary(&self) -> String {
        let details = self
            .issues
            .iter()
            .take(8)
            .map(|issue| {
                format!(
                    "{}:{}:{}: {}",
                    issue.code.as_str(),
                    issue.cell,
                    issue.subject,
                    issue.message
                )
            })
            .collect::<Vec<_>>()
            .join("; ");
        format!(
            "workbench runtime evidence: {} issue(s): {details}",
            self.issues.len()
        )
    }
}

/// Parses and validates the Workbench runtime evidence table.
#[must_use]
pub fn validate_runtime_status(input: &str) -> RuntimeStatusReport {
    let mut report = RuntimeStatusReport {
        rows: Vec::new(),
        admissions: Vec::new(),
        issues: Vec::new(),
    };
    let mut seen = BTreeSet::new();
    let mut header_seen = false;
    for (index, line) in input.lines().enumerate() {
        let line_number = index + 1;
        let trimmed = line.trim_end_matches('\n').trim_end_matches('\r');
        if trimmed.trim().is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if !header_seen {
            if trimmed != RUNTIME_STATUS_HEADER {
                report.issues.push(WorkbenchEvidenceIssue::new(
                    WorkbenchEvidenceIssueCode::MalformedHeader,
                    "",
                    "header",
                    format!(
                        "line {line_number}: expected header '{RUNTIME_STATUS_HEADER}', found '{trimmed}'"
                    ),
                ));
                return report;
            }
            header_seen = true;
            continue;
        }
        let fields = trimmed.split('\t').collect::<Vec<_>>();
        if fields.len() != 4 {
            report.issues.push(WorkbenchEvidenceIssue::new(
                WorkbenchEvidenceIssueCode::MalformedRow,
                fields.first().copied().unwrap_or_default(),
                "row",
                format!(
                    "line {line_number}: expected 4 tab-separated columns, found {}",
                    fields.len()
                ),
            ));
            continue;
        }
        let cell = fields[0].trim();
        if cell.is_empty() {
            report.issues.push(WorkbenchEvidenceIssue::new(
                WorkbenchEvidenceIssueCode::UnknownCell,
                "",
                "cell",
                format!("line {line_number}: empty cell identity"),
            ));
            continue;
        }
        if !seen.insert(cell.to_string()) {
            report.issues.push(WorkbenchEvidenceIssue::new(
                WorkbenchEvidenceIssueCode::DuplicateCell,
                cell,
                "cell",
                format!("line {line_number}: duplicate cell identity"),
            ));
        }
        let Some(role) = RuntimeCellRole::for_cell(cell) else {
            report.issues.push(WorkbenchEvidenceIssue::new(
                WorkbenchEvidenceIssueCode::UnknownCell,
                cell,
                "cell",
                format!(
                    "line {line_number}: cell is not registered in the Workbench evidence policy"
                ),
            ));
            continue;
        };
        let status_text = fields[1].trim();
        let Some(status) = RuntimeCellStatus::parse(status_text) else {
            report.issues.push(WorkbenchEvidenceIssue::new(
                WorkbenchEvidenceIssueCode::UnknownStatus,
                cell,
                "status",
                format!("line {line_number}: unknown status '{status_text}'"),
            ));
            continue;
        };
        let evidence = fields[2].trim();
        let reason = fields[3].trim();
        let evidence_kind = classify_evidence(evidence);
        if role.is_runtime() {
            report
                .admissions
                .push(admit_runtime_cell(&RuntimeCellClaim {
                    cell,
                    status,
                    evidence,
                    reason,
                }));
        }
        if evidence_kind == RuntimeEvidenceKind::Unknown {
            report.issues.push(WorkbenchEvidenceIssue::new(
                WorkbenchEvidenceIssueCode::UnknownEvidenceKind,
                cell,
                "evidence",
                "evidence text is not a model receipt, compile, host test, test-backend receipt, or direct runtime receipt",
            ));
        }
        validate_row(
            &mut report,
            cell,
            role,
            status,
            evidence,
            evidence_kind,
            reason,
        );
        report.rows.push(RuntimeStatusRow {
            cell: cell.to_string(),
            role,
            status,
            evidence: evidence.to_string(),
            evidence_kind,
            reason: reason.to_string(),
        });
    }
    if !header_seen {
        report.issues.push(WorkbenchEvidenceIssue::new(
            WorkbenchEvidenceIssueCode::MalformedHeader,
            "",
            "header",
            format!("missing required header '{RUNTIME_STATUS_HEADER}'"),
        ));
        return report;
    }
    for cell in RUNTIME_CELLS {
        if !seen.contains(*cell) {
            report.issues.push(WorkbenchEvidenceIssue::new(
                WorkbenchEvidenceIssueCode::MissingCell,
                *cell,
                "cell",
                "a registered runtime cell must be published as pass, blocked, or missing",
            ));
        }
    }
    report
}

fn validate_row(
    report: &mut RuntimeStatusReport,
    cell: &str,
    role: RuntimeCellRole,
    status: RuntimeCellStatus,
    evidence: &str,
    evidence_kind: RuntimeEvidenceKind,
    reason: &str,
) {
    if status == RuntimeCellStatus::Pass && evidence_kind == RuntimeEvidenceKind::None {
        report.issues.push(WorkbenchEvidenceIssue::new(
            WorkbenchEvidenceIssueCode::MissingEvidence,
            cell,
            "evidence",
            "a passing cell requires recorded evidence",
        ));
    }
    if status == RuntimeCellStatus::Blocked && reason.is_empty() {
        report.issues.push(WorkbenchEvidenceIssue::new(
            WorkbenchEvidenceIssueCode::MissingReason,
            cell,
            "blocker",
            "a blocked cell requires its exact blocker",
        ));
    }
    if status == RuntimeCellStatus::Missing && reason.is_empty() {
        report.issues.push(WorkbenchEvidenceIssue::new(
            WorkbenchEvidenceIssueCode::MissingNextAction,
            cell,
            "blocker",
            "a missing cell requires a next action",
        ));
    }
    match role {
        RuntimeCellRole::ModelReceipt => {
            expect_kind(
                report,
                cell,
                evidence_kind,
                &[RuntimeEvidenceKind::ModelReceipt],
                "the model cell requires a model or cross-surface receipt",
            );
        }
        RuntimeCellRole::CompileReceipt => {
            expect_kind(
                report,
                cell,
                evidence_kind,
                &[RuntimeEvidenceKind::CompileReceipt],
                "the compile cell requires an exact-target compilation",
            );
        }
        RuntimeCellRole::HostTest => {
            expect_kind(
                report,
                cell,
                evidence_kind,
                &[
                    RuntimeEvidenceKind::HostTest,
                    RuntimeEvidenceKind::TestBackendReceipt,
                ],
                "the host-test cell requires a host test or test-backend receipt",
            );
        }
        RuntimeCellRole::Runtime => validate_runtime_role(report, cell, status, evidence_kind),
    }
    if evidence_kind == RuntimeEvidenceKind::RuntimeReceipt && !has_sha256_digest(evidence) {
        report.issues.push(WorkbenchEvidenceIssue::new(
            WorkbenchEvidenceIssueCode::RuntimeReceiptWithoutDigest,
            cell,
            "evidence",
            "a direct runtime receipt requires a sha256 content digest",
        ));
    }
}

fn validate_runtime_role(
    report: &mut RuntimeStatusReport,
    cell: &str,
    status: RuntimeCellStatus,
    evidence_kind: RuntimeEvidenceKind,
) {
    let model_only = matches!(
        evidence_kind,
        RuntimeEvidenceKind::ModelReceipt
            | RuntimeEvidenceKind::CompileReceipt
            | RuntimeEvidenceKind::HostTest
            | RuntimeEvidenceKind::TestBackendReceipt
    );
    match status {
        RuntimeCellStatus::Pass => match evidence_kind {
            RuntimeEvidenceKind::ModelReceipt => {
                report.issues.push(WorkbenchEvidenceIssue::new(
                    WorkbenchEvidenceIssueCode::ModelReceiptClaimsRuntime,
                    cell,
                    "evidence",
                    "a model or replay receipt never satisfies a surface runtime cell",
                ));
            }
            RuntimeEvidenceKind::RuntimeReceipt => {}
            _ => {
                report.issues.push(WorkbenchEvidenceIssue::new(
                    WorkbenchEvidenceIssueCode::NonRuntimeReceiptClaimsRuntime,
                    cell,
                    "evidence",
                    "only a direct runtime receipt may mark a surface runtime cell pass",
                ));
            }
        },
        RuntimeCellStatus::Blocked if model_only => {
            report.issues.push(WorkbenchEvidenceIssue::new(
                WorkbenchEvidenceIssueCode::RuntimeCellMustBeMissing,
                cell,
                "status",
                "a runtime cell with no mounted run is missing, not blocked, and must name the next mounted run",
            ));
        }
        RuntimeCellStatus::Blocked | RuntimeCellStatus::Missing => {}
    }
}

fn expect_kind(
    report: &mut RuntimeStatusReport,
    cell: &str,
    actual: RuntimeEvidenceKind,
    expected: &[RuntimeEvidenceKind],
    message: &str,
) {
    if !expected.contains(&actual) {
        report.issues.push(WorkbenchEvidenceIssue::new(
            WorkbenchEvidenceIssueCode::EvidenceKindMismatch,
            cell,
            "evidence",
            message,
        ));
    }
}

fn has_sha256_digest(evidence: &str) -> bool {
    let Some((_, digest)) = evidence.split_once("sha256=") else {
        return false;
    };
    let digest = digest.trim();
    digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests {
    use super::{
        RUNTIME_STATUS_HEADER, RuntimeCellClaim, RuntimeCellRole, RuntimeCellStatus,
        RuntimeEvidenceKind, WorkbenchEvidenceIssueCode, admit_runtime_cell, classify_evidence,
        validate_runtime_status,
    };

    const MODEL_RECEIPT: &str = "cargo xtask check workbench";
    const CHROMIUM_RECEIPT: &str = concat!(
        "target/workbench-evidence/met-workbench-exact-chromium.receipt ",
        "sha256=0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
    );

    fn table(body: &str) -> String {
        format!("{RUNTIME_STATUS_HEADER}\n{body}")
    }

    #[test]
    fn model_receipt_alone_leaves_meteorite_runtime_missing() {
        let claim = RuntimeCellClaim {
            cell: "meteorite-exact-chromium",
            status: RuntimeCellStatus::Pass,
            evidence: MODEL_RECEIPT,
            reason: "-",
        };
        assert_eq!(
            RuntimeCellRole::for_cell(claim.cell),
            Some(RuntimeCellRole::Runtime)
        );
        assert_eq!(
            classify_evidence(claim.evidence),
            RuntimeEvidenceKind::ModelReceipt
        );
        let admission = admit_runtime_cell(&claim);
        assert_eq!(admission.status, RuntimeCellStatus::Missing);
        let next_action = admission.next_action.expect("missing cell names its run");
        assert!(next_action.contains("exact-Chromium"), "{next_action}");

        let report = validate_runtime_status(&table(
            "meteorite-exact-chromium\tpass\tcargo xtask check workbench\t-\n",
        ));
        assert!(!report.is_valid());
        assert!(report.issues.iter().any(|issue| {
            issue.code == WorkbenchEvidenceIssueCode::ModelReceiptClaimsRuntime
                && issue.cell == "meteorite-exact-chromium"
        }));
        assert!(report.summary().contains("meteorite-exact-chromium"));
    }

    #[test]
    fn direct_chromium_receipt_supports_the_runtime_cell() {
        let claim = RuntimeCellClaim {
            cell: "meteorite-exact-chromium",
            status: RuntimeCellStatus::Pass,
            evidence: CHROMIUM_RECEIPT,
            reason: "-",
        };
        let admission = admit_runtime_cell(&claim);
        assert_eq!(admission.status, RuntimeCellStatus::Pass);
        assert_eq!(admission.next_action, None);
        let report = validate_runtime_status(&table(&format!(
            "meteorite-exact-chromium\tpass\t{CHROMIUM_RECEIPT}\t-\n"
        )));
        assert!(
            !report
                .issues
                .iter()
                .any(|issue| issue.cell == "meteorite-exact-chromium"),
            "{}",
            report.summary()
        );
    }

    #[test]
    fn compile_and_host_test_receipts_never_support_a_runtime_cell() {
        for evidence in [
            "cargo check -p met-workbench --target wasm32-unknown-unknown",
            "cargo test -p met-workbench",
            "target/workbench-evidence/subwayrat-tui-test-backend.receipt sha256=0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        ] {
            let report = validate_runtime_status(&table(&format!(
                "meteorite-exact-chromium\tpass\t{evidence}\t-\n"
            )));
            assert!(!report.is_valid(), "evidence accepted: {evidence}");
            assert!(report.issues.iter().any(|issue| {
                issue.cell == "meteorite-exact-chromium"
                    && matches!(
                        issue.code,
                        WorkbenchEvidenceIssueCode::NonRuntimeReceiptClaimsRuntime
                            | WorkbenchEvidenceIssueCode::RuntimeCellMustBeMissing
                    )
            }));
        }
    }

    #[test]
    fn model_evidence_cannot_block_a_runtime_cell_either() {
        let report = validate_runtime_status(&table(
            "meteorite-exact-chromium\tblocked\tcargo xtask check workbench\tno mounted run\n",
        ));
        assert!(!report.is_valid());
        assert!(
            report.issues.iter().any(|issue| {
                issue.code == WorkbenchEvidenceIssueCode::RuntimeCellMustBeMissing
            })
        );
        let admission = admit_runtime_cell(&RuntimeCellClaim {
            cell: "meteorite-exact-chromium",
            status: RuntimeCellStatus::Blocked,
            evidence: MODEL_RECEIPT,
            reason: "no mounted run",
        });
        assert_eq!(admission.status, RuntimeCellStatus::Missing);
    }

    #[test]
    fn blocked_and_missing_cells_require_their_text() {
        let blocked = validate_runtime_status(&table("iced-linux-wayland\tblocked\t-\t\n"));
        assert!(blocked.issues.iter().any(|issue| {
            issue.code == WorkbenchEvidenceIssueCode::MissingReason && issue.subject == "blocker"
        }));
        let missing = validate_runtime_status(&table("iced-linux-wayland\tmissing\t-\t\n"));
        assert!(
            missing
                .issues
                .iter()
                .any(|issue| { issue.code == WorkbenchEvidenceIssueCode::MissingNextAction })
        );
    }

    #[test]
    fn runtime_receipt_requires_a_sha256_digest() {
        let report = validate_runtime_status(&table(
            "iced-linux-x11\tpass\ttarget/workbench-evidence/iced-workbench-x11.receipt\t-\n",
        ));
        assert!(report.issues.iter().any(|issue| {
            issue.code == WorkbenchEvidenceIssueCode::RuntimeReceiptWithoutDigest
        }));
    }

    #[test]
    fn unknown_cells_and_statuses_fail_closed() {
        let unknown_cell = validate_runtime_status(&table("made-up-cell\tpass\t-\t-\n"));
        assert!(
            unknown_cell
                .issues
                .iter()
                .any(|issue| { issue.code == WorkbenchEvidenceIssueCode::UnknownCell })
        );
        let unknown_status = validate_runtime_status(&table(
            "iced-linux-x11\tsupported\ttarget/workbench-evidence/iced-workbench-x11.receipt sha256=0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\t-\n",
        ));
        assert!(
            unknown_status
                .issues
                .iter()
                .any(|issue| { issue.code == WorkbenchEvidenceIssueCode::UnknownStatus })
        );
    }

    #[test]
    fn malformed_header_and_rows_are_reported() {
        let header = validate_runtime_status("cell\tstatus\n");
        assert!(
            header
                .issues
                .iter()
                .any(|issue| { issue.code == WorkbenchEvidenceIssueCode::MalformedHeader })
        );
        let row = validate_runtime_status(&format!("{RUNTIME_STATUS_HEADER}\nbroken\n"));
        assert!(
            row.issues
                .iter()
                .any(|issue| { issue.code == WorkbenchEvidenceIssueCode::MalformedRow })
        );
    }

    #[test]
    fn omitted_runtime_cells_are_rejected() {
        let report = validate_runtime_status(&table(
            "model-and-cross-surface\tpass\tcargo xtask check workbench\t-\n",
        ));
        assert!(report.issues.iter().any(|issue| {
            issue.code == WorkbenchEvidenceIssueCode::MissingCell
                && issue.cell == "meteorite-exact-chromium"
        }));
    }

    #[test]
    fn checked_table_is_admitted() {
        let input = include_str!("../../../docs/generated/workbench/runtime-status.tsv");
        let report = validate_runtime_status(input);
        assert!(report.is_valid(), "{}", report.summary());
        let meteorite = report
            .rows
            .iter()
            .find(|row| row.cell == "meteorite-exact-chromium")
            .expect("checked table records the Meteorite cell");
        assert_eq!(meteorite.status, RuntimeCellStatus::Pass);
        assert_eq!(
            meteorite.evidence_kind,
            RuntimeEvidenceKind::RuntimeReceipt,
            "a passing runtime cell is supported only by a direct runtime receipt"
        );
        assert!(report.rows.iter().any(|row| {
            row.role == RuntimeCellRole::ModelReceipt
                && row.cell == "model-and-cross-surface"
                && row.status == RuntimeCellStatus::Pass
        }));
    }
}
