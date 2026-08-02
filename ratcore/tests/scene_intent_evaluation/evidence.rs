use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InventoryClass {
    Domain,
    SceneProjection,
    LayoutMeasurement,
    PaintResource,
    Divergent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventoryRow<'a> {
    pub id: &'a str,
    pub owner: &'a str,
    pub classification: InventoryClass,
    pub evidence: &'a str,
    pub duplication_paths: &'a [&'a str],
    pub renderer_status: &'a str,
    pub divergence_reason: &'a str,
    pub next_action: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererTarget {
    Ratatui,
    Meteorite,
    Iced,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SupportStatus {
    Exact,
    Approximated,
    Unsupported,
    Untested,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidenceRole {
    Semantic,
    Runtime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeasibilityCell<'a> {
    pub operation: &'a str,
    pub target: RendererTarget,
    pub status: SupportStatus,
    pub unit_mapping: &'a str,
    pub divergence: &'a str,
    pub evidence_role: EvidenceRole,
    pub dependency_cost: &'a str,
    pub unsupported_reason: &'a str,
    pub next_action: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConsumerEvidence<'a> {
    pub target: &'a str,
    pub maintained: bool,
    pub experimental: bool,
    pub concrete_need: bool,
    pub same_operations: bool,
    pub hypothetical: bool,
    pub duplication_paths: &'a [&'a str],
    pub expected_gain: u8,
    pub adapter_cost: u8,
    pub owner: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision<'a> {
    Promote {
        pilot_change: &'a str,
        consumers: &'a [&'a str],
        operations: &'a [&'a str],
        owner: &'a str,
        dependencies: &'a str,
        accessibility_input: &'a str,
        evidence_plan: &'a str,
        api_visibility: &'a str,
    },
    Defer {
        triggers: &'a [&'a str],
    },
    Reject {
        rationale: &'a str,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvidenceDiagnostic {
    DuplicateRow,
    IncompleteRow,
    MissingDuplicationPaths,
    MissingDivergenceReason,
    MissingTargetCell,
    UnsupportedWithoutReason,
    SemanticBytesAsRenderProof,
    TerminalApproximationAsExact,
    ConsumerGateUnsatisfied,
    InvalidDecision,
}

pub fn validate_inventory(rows: &[InventoryRow<'_>]) -> Result<(), EvidenceDiagnostic> {
    let mut identities = BTreeSet::new();
    for row in rows {
        if !identities.insert(row.id) {
            return Err(EvidenceDiagnostic::DuplicateRow);
        }
        if [
            row.id,
            row.owner,
            row.evidence,
            row.renderer_status,
            row.next_action,
        ]
        .contains(&"")
        {
            return Err(EvidenceDiagnostic::IncompleteRow);
        }
        if row.duplication_paths.len() == 1 {
            return Err(EvidenceDiagnostic::MissingDuplicationPaths);
        }
        if row.classification == InventoryClass::Divergent && row.divergence_reason.is_empty() {
            return Err(EvidenceDiagnostic::MissingDivergenceReason);
        }
    }
    Ok(())
}

pub fn validate_feasibility(cells: &[FeasibilityCell<'_>]) -> Result<(), EvidenceDiagnostic> {
    let operations = cells
        .iter()
        .map(|cell| cell.operation)
        .collect::<BTreeSet<_>>();
    for operation in operations {
        for target in [
            RendererTarget::Ratatui,
            RendererTarget::Meteorite,
            RendererTarget::Iced,
        ] {
            if !cells
                .iter()
                .any(|cell| cell.operation == operation && cell.target == target)
            {
                return Err(EvidenceDiagnostic::MissingTargetCell);
            }
        }
    }
    for cell in cells {
        if [
            cell.operation,
            cell.unit_mapping,
            cell.divergence,
            cell.dependency_cost,
            cell.next_action,
        ]
        .contains(&"")
        {
            return Err(EvidenceDiagnostic::IncompleteRow);
        }
        if cell.status == SupportStatus::Unsupported && cell.unsupported_reason.is_empty() {
            return Err(EvidenceDiagnostic::UnsupportedWithoutReason);
        }
        if matches!(
            cell.status,
            SupportStatus::Exact | SupportStatus::Approximated
        ) && cell.evidence_role == EvidenceRole::Semantic
        {
            return Err(EvidenceDiagnostic::SemanticBytesAsRenderProof);
        }
        if cell.target == RendererTarget::Ratatui
            && cell.status == SupportStatus::Exact
            && matches!(cell.operation, "line" | "polyline" | "circle")
        {
            return Err(EvidenceDiagnostic::TerminalApproximationAsExact);
        }
    }
    Ok(())
}

pub fn validate_consumer_gate(
    consumers: &[ConsumerEvidence<'_>],
) -> Result<(), EvidenceDiagnostic> {
    let accepted = consumers
        .iter()
        .filter(|consumer| {
            consumer.maintained
                && !consumer.experimental
                && !consumer.hypothetical
                && consumer.concrete_need
                && consumer.same_operations
                && consumer.duplication_paths.len() >= 2
                && consumer.expected_gain > consumer.adapter_cost
                && !consumer.target.is_empty()
                && !consumer.owner.is_empty()
        })
        .map(|consumer| consumer.target)
        .collect::<BTreeSet<_>>();
    if accepted.len() < 2 {
        return Err(EvidenceDiagnostic::ConsumerGateUnsatisfied);
    }
    Ok(())
}

pub fn validate_decision(decision: &Decision<'_>) -> Result<(), EvidenceDiagnostic> {
    let valid = match decision {
        Decision::Promote {
            pilot_change,
            consumers,
            operations,
            owner,
            dependencies,
            accessibility_input,
            evidence_plan,
            api_visibility,
        } => {
            !pilot_change.is_empty()
                && consumers.len() >= 2
                && !operations.is_empty()
                && !owner.is_empty()
                && !dependencies.is_empty()
                && !accessibility_input.is_empty()
                && !evidence_plan.is_empty()
                && !api_visibility.is_empty()
        }
        Decision::Defer { triggers } => !triggers.is_empty(),
        Decision::Reject { rationale } => !rationale.is_empty(),
    };
    if !valid {
        return Err(EvidenceDiagnostic::InvalidDecision);
    }
    Ok(())
}
