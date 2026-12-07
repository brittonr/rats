//! Receipt-only ingestion: strict candidate re-validation followed by deterministic merge.

use std::collections::BTreeMap;

/// Merged checked receipts plus per-candidate ingest diagnostics.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PortabilityReceiptIngest {
    /// Merged receipt table, sorted by stable receipt identity.
    pub receipts: Vec<super::PortabilityReceipt>,
    /// Identities accepted into the merged table.
    pub accepted: Vec<String>,
    /// Diagnostics for every rejected candidate.
    pub dropped: Vec<super::PortabilityMatrixIssue>,
}

impl PortabilityReceiptIngest {
    /// Whether every candidate was accepted.
    #[must_use]
    pub fn all_accepted(&self) -> bool {
        self.dropped.is_empty()
    }
}

type CellKey = (
    super::PortabilityProfileId,
    super::super::RustTargetId,
    super::super::HostEvidenceGrade,
    super::super::HostEvidenceMethod,
);

fn cell_key(receipt: &super::PortabilityReceipt) -> CellKey {
    (
        receipt.profile.clone(),
        receipt.target.clone(),
        receipt.grade,
        receipt.method,
    )
}

/// Re-validates every candidate at the current source hash and merges accepted receipts.
///
/// A candidate failing any `rats-verify` rule is dropped with its diagnostics; the existing
/// receipt for that cell is retained so the cell keeps its previous state. A candidate whose
/// identity or exact grade collides with a different receipt is a relabel and is dropped.
#[must_use]
pub fn ingest_portability_receipts(
    existing: &[super::PortabilityReceipt],
    candidates: &[super::PortabilityReceipt],
    context: super::PortabilityReceiptContext<'_>,
) -> PortabilityReceiptIngest {
    let mut by_id = existing
        .iter()
        .cloned()
        .map(|receipt| (receipt.id.clone(), receipt))
        .collect::<BTreeMap<_, _>>();
    let mut cell_owner = by_id
        .values()
        .map(|receipt| (cell_key(receipt), receipt.id.clone()))
        .collect::<BTreeMap<_, _>>();
    let mut ingest = PortabilityReceiptIngest {
        receipts: Vec::new(),
        accepted: Vec::new(),
        dropped: Vec::new(),
    };

    for candidate in candidates {
        let mut issues =
            super::validate_portability_receipts(std::slice::from_ref(candidate), context);
        let key = cell_key(candidate);
        if let Some(current) = by_id.get(&candidate.id)
            && cell_key(current) != key
        {
            issues.push(issue(
                super::PortabilityMatrixIssueCode::DuplicateIdentity,
                &candidate.id,
                "receipt identity is reused for a different exact cell",
            ));
        }
        if let Some(owner) = cell_owner.get(&key)
            && owner != &candidate.id
        {
            issues.push(issue(
                super::PortabilityMatrixIssueCode::DuplicateReceipt,
                &candidate.id,
                "receipt competes with another candidate for one exact grade",
            ));
        }
        if !issues.is_empty() {
            ingest.dropped.extend(issues);
            continue;
        }
        if let Some(replaced) = by_id.insert(candidate.id.clone(), candidate.clone()) {
            debug_assert_eq!(cell_key(&replaced), key);
        }
        cell_owner.insert(key, candidate.id.clone());
        ingest.accepted.push(candidate.id.clone());
    }

    ingest.dropped.sort_by(|left, right| {
        left.code
            .cmp(&right.code)
            .then_with(|| left.subject.cmp(&right.subject))
    });
    ingest.accepted.sort();
    ingest.receipts = by_id.into_values().collect();
    ingest
}

fn issue(
    code: super::PortabilityMatrixIssueCode,
    subject: &str,
    message: &'static str,
) -> super::PortabilityMatrixIssue {
    super::PortabilityMatrixIssue {
        code,
        subject: subject.to_string(),
        message: message.to_string(),
    }
}
