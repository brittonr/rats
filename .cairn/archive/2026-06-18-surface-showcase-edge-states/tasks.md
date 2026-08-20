## Phase 1: Shared projection

- [x] [serial] r[showcase_fixtures.edge_case_showcase_projection] Add a pure Ratcore edge summary builder that validates edge cases and preserves diagnostics, renderer visibility, and unsupported reasons.
- [x] [parallel] r[showcase_fixtures.edge_case_showcase_projection] Add positive summary tests for valid selected edge states and negative tests for malformed/unsupported edge states.

## Phase 2: Showcase surfaces

- [x] [serial] r[showcase_fixtures.edge_case_showcase_projection] Extend `rat-showcase` fixture parity output with selected edge states and visible diagnostics/reasons.
- [x] [serial] r[showcase_fixtures.edge_case_showcase_projection] Extend `met-showcase` fixture parity output with the same shared edge facts.
- [x] [parallel] r[showcase_fixtures.edge_case_showcase_projection] Update docs with renderer smoke evidence and remaining follow-up needs.

## Phase 3: Verify and archive

- [x] [serial] r[showcase_fixtures.edge_case_showcase_projection.scenario] Run focused Ratcore and showcase checks.
- [x] [parallel] r[showcase_fixtures.edge_case_showcase_projection.scenario] Run the static quality gate or record exact blockers.
- [x] [serial] r[showcase_fixtures.edge_case_showcase_projection.scenario] Validate Cairn artifacts, sync accepted specs, and archive the change.
