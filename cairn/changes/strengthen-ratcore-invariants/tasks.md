## Phase 1: Discover and baseline

- [ ] [serial] r[ratcore_invariants.catalog] Inventory ratcore modules and shared behaviors already consumed by Subwayrat and Meteorite.
- [ ] [serial] r[ratcore_invariants.property_tests] Run the existing ratcore test baseline and record any pre-existing failures or missing toolchain blockers.
- [ ] [parallel] r[ratcore_invariants.renderer_independence] Identify renderer, filesystem, process, clock, or ambient-state dependencies that should remain outside invariant cores.

## Phase 2: Implement invariant coverage

- [ ] [serial] r[ratcore_invariants.catalog] Add `docs/ratcore-invariants.md` with stable invariant IDs, preconditions, postconditions, and diagnostic classes.
- [ ] [parallel] r[ratcore_invariants.property_tests] Add positive tests for valid shared operations and negative tests for invalid inputs, boundary conditions, duplicate IDs, malformed state, or unsupported operations.
- [ ] [parallel] r[ratcore_invariants.renderer_independence] Refactor any touched non-trivial logic into functional cores with thin adapter shells.

## Phase 3: Verify and archive

- [ ] [serial] r[ratcore_invariants.property_tests.scenario] Run post-change ratcore tests and any focused adapter smoke checks needed by the touched invariants.
- [ ] [serial] r[ratcore_invariants.renderer_independence.scenario] Verify the invariant tests do not require ratatui, Dioxus, filesystem, process, clock, or renderer setup.
- [ ] [parallel] r[ratcore_invariants.catalog.scenario] Validate Cairn artifacts, sync accepted spec updates, and archive the change with evidence.
