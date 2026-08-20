## Phase 1: Queue and baseline

- [x] [serial] r[workspace_validation.quality_drain_evidence.scenario] Inventory remaining high-value Octet/TigerStyle package candidates and choose the first package slice.
- [x] [serial] r[workspace_validation.quality_drain_evidence] Capture baseline command output, failing findings, and any pre-existing blockers for the selected package.
- [x] [parallel] r[workspace_validation.focused_quality_gates] Document the package-scoped validation command that will prove the slice.

## Phase 2: Drain implementation pattern

- [x] [serial] r[workspace_validation.quality_drain_evidence] Address findings with functional-core extraction, named constants, explicit control flow, and scoped API-preserving changes.
- [x] [parallel] r[workspace_validation.quality_drain_evidence] Add positive tests for preserved behavior and negative tests for invalid inputs, boundary cases, or diagnostic paths touched by the drain.
- [x] [parallel] r[workspace_validation.focused_quality_gates.scenario] Update validation notes with the exact command/result and any remaining blockers.

## Phase 3: Verification and archive

- [x] [serial] r[workspace_validation.focused_quality_gates.scenario] Verify the focused quality gate fails on a deliberately unsupported package label or captured invalid configuration when applicable.
- [x] [parallel] r[workspace_validation.quality_drain_evidence.scenario] Run the selected package checks after cleanup and record evidence.
- [x] [serial] r[workspace_validation.quality_drain_evidence] Sync accepted spec updates, archive the change, and commit the completed work.
