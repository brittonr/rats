## ADDED Requirements

### Requirement: Renderer snapshot artifacts
r[interaction_replay.renderer_snapshot_artifacts] The system SHALL generate deterministic renderer snapshot artifacts for workspace shell replay fixtures, with fixture ID, renderer label, artifact path, generator identity, artifact bytes, and BLAKE3 content hash recorded for each artifact.

#### Scenario: Renderer artifact evidence binds replay output
r[interaction_replay.renderer_snapshot_artifacts.scenario]
- GIVEN workspace shell positive and negative replay fixtures have executed against the pure replay target
- WHEN renderer snapshot artifacts are generated for DOM and TUI projections
- THEN each artifact records the source fixture, renderer label, artifact path, generator identity, deterministic bytes, and BLAKE3 content hash without requiring browser or terminal runtime execution.

#### Scenario: Invalid renderer artifact evidence fails closed
r[interaction_replay.renderer_snapshot_artifacts.invalid]
- GIVEN renderer snapshot evidence references a missing fixture, duplicate artifact identity, unsupported renderer, stale hash, or empty artifact bytes
- WHEN the artifact validator evaluates the evidence
- THEN it reports deterministic diagnostics and rejects the evidence without rewriting accepted replay snapshots.
