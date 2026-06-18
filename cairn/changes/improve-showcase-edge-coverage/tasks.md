## Phase 1: Select coverage slice

- [ ] [serial] r[showcase_fixtures.edge_case_catalog] Inventory showcase entries and select representative high-value components for edge-case expansion.
- [ ] [serial] r[showcase_fixtures.edge_case_catalog] Define state labels for happy path, empty data, boundary data, disabled action, invalid input, malformed data, and unsupported renderer cases where applicable.
- [ ] [parallel] r[showcase_fixtures.edge_case_diagnostics] Identify invalid fixture shapes and unsupported renderer declarations that must fail validation.

## Phase 2: Add fixture and showcase coverage

- [ ] [serial] r[showcase_fixtures.edge_case_catalog] Add edge-case fixture variants with stable IDs, expected data, controls, diagnostics, and renderer support metadata.
- [ ] [parallel] r[showcase_fixtures.edge_case_diagnostics] Add positive validation for valid edge fixtures and negative validation for missing diagnostics, duplicate state IDs, stale coverage, or unsupported renderer declarations without reasons.
- [ ] [parallel] r[showcase_fixtures.showcase_smoke_evidence] Update `rat-showcase` and `met-showcase` surfaces to expose selected edge states or visible unsupported reasons.

## Phase 3: Verify and archive

- [ ] [serial] r[showcase_fixtures.edge_case_diagnostics.scenario] Run fixture validation, including malformed edge-case inputs.
- [ ] [parallel] r[showcase_fixtures.showcase_smoke_evidence.scenario] Run focused `rat-showcase` and `met-showcase` checks or record exact blockers.
- [ ] [serial] r[showcase_fixtures.edge_case_catalog.scenario] Validate Cairn artifacts, sync accepted spec updates, and archive the change.
