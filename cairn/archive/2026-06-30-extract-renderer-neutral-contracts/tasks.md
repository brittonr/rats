## Phase 1: Inventory and gate

- [x] [serial] r[renderer_parity_matrix.shared_core_candidate_inventory] Add shared-core candidate rows for behavior that appears in both Subwayrat and Meteorite or has a clear pure `ratcore` owner.
- [x] [serial] r[ratcore_invariants.shared_contract_extraction_gate] Define the acceptance checklist for moving behavior into `ratcore`: pure inputs/outputs, no renderer/I/O dependencies, stable diagnostics, and testable invariants.
- [x] [parallel] r[renderer_parity_matrix.shared_core_candidate_inventory.scenario] Classify candidates as extract-now, renderer-owned, blocked, intentionally divergent, or needs evidence.

## Phase 2: Extraction pattern

- [x] [serial] r[ratcore_invariants.shared_contract_tests] For each accepted extraction candidate, add positive and negative pure tests before or alongside moving logic into `ratcore`.
- [x] [parallel] r[ratcore_invariants.renderer_adapter_shells] Keep Subwayrat and Meteorite adapters as thin renderer-owned translation shells over the shared contract.
- [x] [parallel] r[ratcore_invariants.shared_contract_extraction_gate.scenario] Reject candidate extractions that require ratatui, Dioxus, DOM, terminal, filesystem, process, clock, environment, or async runtime dependencies in `ratcore`.

## Phase 3: Parity evidence and verification

- [x] [serial] r[renderer_parity_matrix.shared_core_candidate_inventory.validation] Validate inventory rows for duplicate feature IDs, missing renderer status, missing proposed owner, complete extraction without tests, and divergent rows without reasons.
- [x] [parallel] r[ratcore_invariants.renderer_adapter_shells.scenario] Verify renderer adapters preserve shared diagnostics and do not mutate shared state directly.
- [x] [serial] [depends:verification] Run focused ratcore and affected renderer checks plus Cairn validation/gates for `extract-renderer-neutral-contracts`.
