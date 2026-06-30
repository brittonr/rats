# Renderer Parity Matrix Specification Delta

## Purpose

Adds shared-core extraction inventory rows to the renderer parity matrix so cross-renderer modularity decisions are explicit and evidence-backed.

## Requirements

### Requirement: Shared core candidate inventory
r[renderer_parity_matrix.shared_core_candidate_inventory] The system MUST publish renderer parity rows or a companion inventory for shared-core extraction candidates, including stable feature ID, feature family, current Subwayrat owner/status, current Meteorite owner/status, proposed `ratcore` owner, extraction status, evidence links, reason for renderer-owned or divergent behavior, and next action.

#### Scenario: Candidate has an explicit owner decision
r[renderer_parity_matrix.shared_core_candidate_inventory.scenario]
- GIVEN a behavior appears in both Subwayrat and Meteorite, appears in one renderer with a planned parity gap, or could be represented by a pure shared model
- WHEN the parity inventory is authored
- THEN exactly one row records whether the behavior should move to `ratcore`, stay renderer-owned, remain blocked, intentionally diverge, or wait for more evidence.

#### Scenario: Candidate inventory rejects incomplete rows
r[renderer_parity_matrix.shared_core_candidate_inventory.validation]
- GIVEN a shared-core candidate row omits the proposed owner, duplicates a feature ID, marks extraction complete without tests, marks renderer-owned without a reason, or marks a gap without a next action
- WHEN matrix validation runs
- THEN validation fails with deterministic diagnostics naming the feature ID and missing or inconsistent field.
