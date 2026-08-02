use super::evidence::{
    ConsumerEvidence, Decision, EvidenceDiagnostic, EvidenceRole, FeasibilityCell, InventoryClass,
    InventoryRow, RendererTarget, SupportStatus, validate_consumer_gate, validate_decision,
    validate_feasibility, validate_inventory,
};

const NO_PATHS: &[&str] = &[];
const NODE_PATHS: &[&str] = &["nodegraph.paint", "nodegraph.hit"];

fn inventory_row(id: &'static str, classification: InventoryClass) -> InventoryRow<'static> {
    InventoryRow {
        id,
        owner: "named.owner",
        classification,
        evidence: "source/path.rs",
        duplication_paths: NO_PATHS,
        renderer_status: "maintained",
        divergence_reason: if classification == InventoryClass::Divergent {
            "renderer behavior differs"
        } else {
            ""
        },
        next_action: "keep ownership explicit",
    }
}

fn feasibility_cell(operation: &'static str, target: RendererTarget) -> FeasibilityCell<'static> {
    FeasibilityCell {
        operation,
        target,
        status: SupportStatus::Untested,
        unit_mapping: "explicit logical-to-renderer mapping",
        divergence: "runtime behavior remains unproved",
        evidence_role: EvidenceRole::Semantic,
        dependency_cost: "no evaluation dependency",
        unsupported_reason: "",
        next_action: "capture adapter runtime evidence",
    }
}

fn consumer(target: &'static str) -> ConsumerEvidence<'static> {
    ConsumerEvidence {
        target,
        maintained: true,
        experimental: false,
        concrete_need: true,
        same_operations: true,
        hypothetical: false,
        duplication_paths: NODE_PATHS,
        expected_gain: 8,
        adapter_cost: 2,
        owner: "renderer owner",
    }
}

#[test]
fn inventory_requires_unique_complete_owned_rows_and_evidenced_duplication() {
    let rows = [
        inventory_row("canvas", InventoryClass::Domain),
        inventory_row("geometry", InventoryClass::SceneProjection),
        inventory_row("text", InventoryClass::LayoutMeasurement),
        inventory_row("image", InventoryClass::PaintResource),
        inventory_row("terminal", InventoryClass::Divergent),
    ];
    assert_eq!(validate_inventory(&rows), Ok(()));

    let duplicate = [
        inventory_row("canvas", InventoryClass::Domain),
        inventory_row("canvas", InventoryClass::SceneProjection),
    ];
    assert_eq!(
        validate_inventory(&duplicate),
        Err(EvidenceDiagnostic::DuplicateRow)
    );

    let mut incomplete = inventory_row("canvas", InventoryClass::Domain);
    incomplete.owner = "";
    assert_eq!(
        validate_inventory(&[incomplete]),
        Err(EvidenceDiagnostic::IncompleteRow)
    );

    let mut unsupported_claim = inventory_row("geometry", InventoryClass::SceneProjection);
    unsupported_claim.duplication_paths = &["only.one.path"];
    assert_eq!(
        validate_inventory(&[unsupported_claim]),
        Err(EvidenceDiagnostic::MissingDuplicationPaths)
    );

    let mut divergent = inventory_row("terminal", InventoryClass::Divergent);
    divergent.divergence_reason = "";
    assert_eq!(
        validate_inventory(&[divergent]),
        Err(EvidenceDiagnostic::MissingDivergenceReason)
    );
}

#[test]
fn renderer_matrix_separates_semantic_feasibility_from_runtime_support() {
    let cells = [
        feasibility_cell("rectangle", RendererTarget::Ratatui),
        feasibility_cell("rectangle", RendererTarget::Meteorite),
        feasibility_cell("rectangle", RendererTarget::Iced),
    ];
    assert_eq!(validate_feasibility(&cells), Ok(()));

    assert_eq!(
        validate_feasibility(&cells[..2]),
        Err(EvidenceDiagnostic::MissingTargetCell)
    );

    let mut unsupported = cells.clone();
    unsupported[0].status = SupportStatus::Unsupported;
    assert_eq!(
        validate_feasibility(&unsupported),
        Err(EvidenceDiagnostic::UnsupportedWithoutReason)
    );

    let mut bytes_as_render_proof = cells.clone();
    bytes_as_render_proof[0].status = SupportStatus::Approximated;
    assert_eq!(
        validate_feasibility(&bytes_as_render_proof),
        Err(EvidenceDiagnostic::SemanticBytesAsRenderProof)
    );

    let mut terminal_exact = [
        feasibility_cell("circle", RendererTarget::Ratatui),
        feasibility_cell("circle", RendererTarget::Meteorite),
        feasibility_cell("circle", RendererTarget::Iced),
    ];
    terminal_exact[0].status = SupportStatus::Exact;
    terminal_exact[0].evidence_role = EvidenceRole::Runtime;
    assert_eq!(
        validate_feasibility(&terminal_exact),
        Err(EvidenceDiagnostic::TerminalApproximationAsExact)
    );
}

#[test]
fn experimental_and_hypothetical_consumers_cannot_pass_the_gate() {
    let subwayrat = consumer("subwayrat");
    let mut iced = consumer("iced");
    iced.maintained = false;
    iced.experimental = true;
    assert_eq!(
        validate_consumer_gate(&[subwayrat.clone(), iced]),
        Err(EvidenceDiagnostic::ConsumerGateUnsatisfied)
    );

    let mut hypothetical = consumer("future-chart");
    hypothetical.hypothetical = true;
    assert_eq!(
        validate_consumer_gate(&[subwayrat.clone(), hypothetical]),
        Err(EvidenceDiagnostic::ConsumerGateUnsatisfied)
    );

    let meteorite = consumer("meteorite");
    assert_eq!(validate_consumer_gate(&[subwayrat, meteorite]), Ok(()));
}

#[test]
fn closeout_decisions_require_actionable_evidence() {
    let deferred = Decision::Defer {
        triggers: &[
            "maintained second consumer",
            "accepted final geometry seam",
            "measured duplication removal",
            "separate pilot Cairn",
        ],
    };
    assert_eq!(validate_decision(&deferred), Ok(()));
    assert_eq!(
        validate_decision(&Decision::Defer { triggers: &[] }),
        Err(EvidenceDiagnostic::InvalidDecision)
    );

    let promoted = Decision::Promote {
        pilot_change: "pilot-bounded-scene-intent",
        consumers: &["subwayrat", "meteorite"],
        operations: &["rectangle", "line"],
        owner: "ratcore pilot owner",
        dependencies: "no graphics backend",
        accessibility_input: "semantic IDs plus existing pointer router",
        evidence_plan: "two adapter runtime snapshots",
        api_visibility: "private pilot",
    };
    assert_eq!(validate_decision(&promoted), Ok(()));
    assert_eq!(
        validate_decision(&Decision::Reject { rationale: "" }),
        Err(EvidenceDiagnostic::InvalidDecision)
    );
    assert_eq!(
        validate_decision(&Decision::Reject {
            rationale: "renderer-owned drawing is cheaper",
        }),
        Ok(())
    );
}
