## Phase 1: Replay model

- [x] [serial] r[interaction_replay.script] Define logical interaction script events, expected-state assertions, and fixture metadata.
- [x] [serial] r[interaction_replay.runner] Implement pure replay runner helpers for model transitions.
- [x] [parallel] r[interaction_replay.script.scenario] Add positive replay scripts for tree navigation, leader-key activation, and command palette selection.
- [x] [parallel] r[interaction_replay.runner.scenario] Add negative replay scripts for invalid keys, disabled actions, stale focus, and out-of-bounds mouse inputs.

## Phase 2: Snapshot evidence

- [x] [serial] r[interaction_replay.snapshots] Add deterministic state and optional render snapshot hashing with BLAKE3.
- [x] [parallel] r[interaction_replay.snapshots.scenario] Add positive snapshot tests with stable expected state and snapshot hashes.
- [x] [parallel] r[interaction_replay.runner.scenario] Add negative tests proving malformed scripts fail with deterministic diagnostics.

## Phase 3: Widget adoption

- [x] [serial] r[interaction_replay.adoption] Add replay fixtures for spreadsheet, nodegraph, tree, chrome menu, and leader-key interactions.
- [x] [serial] r[interaction_replay.adoption.scenario] Document how new widgets add replay coverage.

## Drain Resolution

Resolved by approving `ratcore` as the fixture schema location and adding BLAKE3 to `ratcore` for replay state/render snapshot evidence. Adoption targets are documented in `docs/interaction-replay-fixtures.md`.
