//! Iced accessibility capability-matrix publication.
//!
//! A passing Iced semantic projection receipt proves shared semantic data only.
//! The pinned Iced release exposes no accessibility API, so the native
//! accessibility cell is published as `unsupported` with its owner and revisit
//! trigger. A semantic receipt, however plausible, is never accepted as
//! assistive-technology evidence.

use ratcore::focus::{
    SemanticEvidence, SemanticEvidenceKind, SemanticRendererTarget, SemanticSnapshot,
    validate_semantic_evidence,
};

/// Owner of the Iced packages, projection, and native accessibility boundary.
pub const ICED_ACCESSIBILITY_OWNER: &str = crate::host_portability::ICED_OWNER;

/// Stable capability ID for the shared Iced semantic projection.
pub const ICED_SEMANTIC_ACCESSIBILITY_CAPABILITY: &str = "iced.accessibility.projection";

/// Stable capability ID for native platform accessibility.
pub const ICED_NATIVE_ACCESSIBILITY_CAPABILITY: &str = "iced.accessibility.native";

/// Condition under which native platform accessibility is reconsidered.
pub const ICED_NATIVE_ACCESSIBILITY_REVISIT_TRIGGER: &str =
    "an Iced release that exposes an accessibility API, adopted by a separate Cairn";

const NATIVE_UNSUPPORTED_REASON: &str = "the pinned Iced release exposes no accessibility API, and no assistive-technology receipt exists";

/// Published capability status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IcedAccessibilityStatus {
    /// Passing projection evidence proves the capability.
    Complete,
    /// No accepted evidence exists.
    Missing,
    /// The renderer cannot expose the capability.
    Unsupported,
}

impl IcedAccessibilityStatus {
    /// Stable lower-case status label.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::Missing => "missing",
            Self::Unsupported => "unsupported",
        }
    }
}

/// One published row in the Iced accessibility capability matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedAccessibilityRow {
    /// Stable capability ID.
    pub capability: &'static str,
    /// Published status.
    pub status: IcedAccessibilityStatus,
    /// Accepted receipt identities.
    pub evidence: Vec<String>,
    /// Gap or unsupported reason.
    pub reason: Option<String>,
    /// Accountable owner.
    pub owner: &'static str,
    /// Condition that reopens an unsupported decision.
    pub revisit_trigger: Option<&'static str>,
}

/// Stable diagnostic for rejected or incomplete publication input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum IcedAccessibilityIssueCode {
    /// Offered evidence is missing, stale, or misclassified.
    RejectedEvidence,
    /// No passing semantic projection receipt exists.
    MissingSemanticEvidence,
}

/// Deterministic publication diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedAccessibilityIssue {
    /// Stable issue code.
    pub code: IcedAccessibilityIssueCode,
    /// Receipt, fixture, or capability subject.
    pub subject: String,
    /// Human-readable explanation.
    pub message: String,
}

impl IcedAccessibilityIssue {
    fn new(
        code: IcedAccessibilityIssueCode,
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

/// One exact-target semantic projection receipt offered to the matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedAccessibilityEvidence {
    /// Exact target or artifact identity the receipt was produced for.
    pub target: String,
    /// Repository-relative receipt path.
    pub receipt: String,
    /// Snapshot the evidence was projected from.
    pub snapshot: SemanticSnapshot,
    /// Checked semantic evidence and its classification.
    pub evidence: SemanticEvidence,
}

/// Published Iced accessibility capability matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IcedAccessibilityMatrix {
    /// Publication diagnostics.
    pub issues: Vec<IcedAccessibilityIssue>,
    /// Capability rows in stable order.
    pub rows: Vec<IcedAccessibilityRow>,
}

impl IcedAccessibilityMatrix {
    /// Returns the row for one stable capability ID.
    #[must_use]
    pub fn row(&self, capability: &str) -> Option<&IcedAccessibilityRow> {
        self.rows.iter().find(|row| row.capability == capability)
    }
}

/// Publishes the Iced accessibility capability matrix.
///
/// Only passing semantic projection evidence produced for the `IcedNative`
/// target is accepted. Native platform accessibility stays `unsupported` with
/// its owner and revisit trigger until a separate Cairn adopts an upstream
/// Accessibility API and its assistive-technology receipts.
#[must_use]
pub fn publish_iced_accessibility_matrix(
    receipts: &[IcedAccessibilityEvidence],
) -> IcedAccessibilityMatrix {
    let mut issues = Vec::new();
    let mut projection_evidence = Vec::new();
    for receipt in receipts {
        let subject = if receipt.receipt.trim().is_empty() {
            receipt.target.clone()
        } else {
            receipt.receipt.clone()
        };
        if receipt.target.trim().is_empty() || receipt.receipt.trim().is_empty() {
            issues.push(IcedAccessibilityIssue::new(
                IcedAccessibilityIssueCode::RejectedEvidence,
                subject,
                "Iced accessibility evidence requires a non-empty exact target and receipt path",
            ));
            continue;
        }
        if !receipt
            .evidence
            .support
            .iter()
            .any(|row| row.target == SemanticRendererTarget::IcedNative)
        {
            issues.push(IcedAccessibilityIssue::new(
                IcedAccessibilityIssueCode::RejectedEvidence,
                subject,
                "Iced accessibility evidence requires at least one IcedNative support row",
            ));
            continue;
        }
        let validation = validate_semantic_evidence(&receipt.evidence, &receipt.snapshot);
        if !validation.is_empty() {
            issues.push(IcedAccessibilityIssue::new(
                IcedAccessibilityIssueCode::RejectedEvidence,
                subject,
                format!(
                    "Iced evidence failed semantic validation: {:?}",
                    validation
                        .iter()
                        .map(|issue| issue.code)
                        .collect::<Vec<_>>()
                ),
            ));
            continue;
        }
        if receipt.evidence.kind != SemanticEvidenceKind::SemanticProjection {
            issues.push(IcedAccessibilityIssue::new(
                IcedAccessibilityIssueCode::RejectedEvidence,
                subject,
                "Iced semantic output cannot be published as runtime or native accessibility evidence",
            ));
            continue;
        }
        projection_evidence.push(receipt.receipt.clone());
    }
    let projection_status = if projection_evidence.is_empty() {
        issues.push(IcedAccessibilityIssue::new(
            IcedAccessibilityIssueCode::MissingSemanticEvidence,
            ICED_SEMANTIC_ACCESSIBILITY_CAPABILITY,
            "no passing Iced semantic projection receipt exists",
        ));
        IcedAccessibilityStatus::Missing
    } else {
        IcedAccessibilityStatus::Complete
    };
    let projection_reason = (projection_status == IcedAccessibilityStatus::Missing)
        .then(|| "no passing Iced semantic projection receipt exists".to_string());
    IcedAccessibilityMatrix {
        issues,
        rows: vec![
            IcedAccessibilityRow {
                capability: ICED_SEMANTIC_ACCESSIBILITY_CAPABILITY,
                status: projection_status,
                evidence: projection_evidence,
                reason: projection_reason,
                owner: ICED_ACCESSIBILITY_OWNER,
                revisit_trigger: None,
            },
            IcedAccessibilityRow {
                capability: ICED_NATIVE_ACCESSIBILITY_CAPABILITY,
                status: IcedAccessibilityStatus::Unsupported,
                evidence: Vec::new(),
                reason: Some(NATIVE_UNSUPPORTED_REASON.to_string()),
                owner: ICED_ACCESSIBILITY_OWNER,
                revisit_trigger: Some(ICED_NATIVE_ACCESSIBILITY_REVISIT_TRIGGER),
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use ratcore::focus::{
        SemanticSupportLevel, menu_dialog_semantic_fixture, project_semantic_summary,
        semantic_fixture_evidence, tree_semantic_fixture,
    };

    use super::*;

    fn iced_semantic_receipt(
        fixture_id: &str,
        snapshot: SemanticSnapshot,
    ) -> IcedAccessibilityEvidence {
        let mut evidence = semantic_fixture_evidence(fixture_id, &snapshot);
        evidence.support = project_semantic_summary(&snapshot, SemanticRendererTarget::IcedNative)
            .nodes
            .into_iter()
            .flat_map(|node| node.support)
            .collect();
        IcedAccessibilityEvidence {
            target: "x86_64-unknown-linux-gnu".to_string(),
            receipt: format!("docs/generated/iced/{fixture_id}.iced-semantic.txt"),
            snapshot,
            evidence,
        }
    }

    #[test]
    fn only_a_semantic_receipt_publishes_native_accessibility_unsupported_with_owner_and_trigger() {
        let receipt = iced_semantic_receipt("accessibility.tree", tree_semantic_fixture());
        let receipt_path = receipt.receipt.clone();
        let matrix = publish_iced_accessibility_matrix(&[receipt]);
        assert!(matrix.issues.is_empty(), "{:?}", matrix.issues);

        let projection = matrix
            .row(ICED_SEMANTIC_ACCESSIBILITY_CAPABILITY)
            .expect("the projection row is always published");
        assert_eq!(projection.status, IcedAccessibilityStatus::Complete);
        assert_eq!(projection.evidence, [receipt_path]);
        assert_eq!(projection.owner, "iced-maintainers");

        let native = matrix
            .row(ICED_NATIVE_ACCESSIBILITY_CAPABILITY)
            .expect("the native accessibility row is always published");
        assert_eq!(native.status, IcedAccessibilityStatus::Unsupported);
        assert_eq!(native.owner, "iced-maintainers");
        assert_eq!(
            native.revisit_trigger,
            Some("an Iced release that exposes an accessibility API, adopted by a separate Cairn")
        );
        assert!(native.evidence.is_empty());
        assert!(
            native
                .reason
                .as_deref()
                .is_some_and(|reason| reason.contains("no accessibility API")
                    && reason.contains("no assistive-technology receipt")),
            "{:?}",
            native.reason
        );
    }

    #[test]
    fn relabeling_a_semantic_receipt_as_runtime_evidence_is_rejected_and_never_promotes_native() {
        let mut receipt = iced_semantic_receipt("accessibility.tree", tree_semantic_fixture());
        receipt.evidence.kind = SemanticEvidenceKind::NativeRuntime;
        receipt.evidence.runtime_receipt = Some(receipt.receipt.clone());

        let matrix = publish_iced_accessibility_matrix(&[receipt]);
        assert!(
            matrix
                .issues
                .iter()
                .any(|issue| issue.code == IcedAccessibilityIssueCode::RejectedEvidence),
            "{:?}",
            matrix.issues
        );
        assert!(
            matrix
                .row(ICED_SEMANTIC_ACCESSIBILITY_CAPABILITY)
                .is_some_and(|row| row.status == IcedAccessibilityStatus::Missing)
        );
        assert!(
            matrix
                .row(ICED_NATIVE_ACCESSIBILITY_CAPABILITY)
                .is_some_and(|row| row.status == IcedAccessibilityStatus::Unsupported)
        );
    }

    #[test]
    fn evidence_without_an_iced_projection_is_not_counted() {
        let snapshot = tree_semantic_fixture();
        let evidence = semantic_fixture_evidence("accessibility.tree", &snapshot);
        assert!(
            !evidence
                .support
                .iter()
                .any(|row| row.target == SemanticRendererTarget::IcedNative),
            "the unmodified fixture evidence has no Iced rows"
        );
        let matrix = publish_iced_accessibility_matrix(&[IcedAccessibilityEvidence {
            target: "x86_64-unknown-linux-gnu".to_string(),
            receipt: "docs/generated/accessibility/tree.semantic.txt".to_string(),
            snapshot,
            evidence,
        }]);
        assert!(
            matrix
                .issues
                .iter()
                .any(|issue| issue.code == IcedAccessibilityIssueCode::RejectedEvidence)
        );
        assert!(
            matrix
                .row(ICED_SEMANTIC_ACCESSIBILITY_CAPABILITY)
                .is_some_and(|row| row.status == IcedAccessibilityStatus::Missing)
        );
        assert!(
            matrix
                .row(ICED_NATIVE_ACCESSIBILITY_CAPABILITY)
                .is_some_and(|row| row.status == IcedAccessibilityStatus::Unsupported)
        );
    }

    #[test]
    fn every_non_direct_projection_row_carries_a_reason_and_never_claims_direct_iced_support() {
        let receipt =
            iced_semantic_receipt("accessibility.menu-dialog", menu_dialog_semantic_fixture());
        for row in &receipt.evidence.support {
            assert_eq!(row.target, SemanticRendererTarget::IcedNative);
            assert_ne!(row.level, SemanticSupportLevel::Direct);
            assert!(
                row.reason.as_ref().is_some_and(|reason| !reason.is_empty()),
                "{:?}",
                row.feature
            );
        }
        assert!(
            publish_iced_accessibility_matrix(&[receipt])
                .issues
                .is_empty()
        );
    }
}
