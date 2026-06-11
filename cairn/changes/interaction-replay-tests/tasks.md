## Phase 1: Replay model

- [ ] [serial] r[interaction_replay.script] Define logical interaction script events, expected-state assertions, and fixture metadata.
- [ ] [serial] r[interaction_replay.runner] Implement pure replay runner helpers for model transitions.
- [ ] [parallel] r[interaction_replay.script.scenario] Add positive replay scripts for tree navigation, leader-key activation, and command palette selection.
- [ ] [parallel] r[interaction_replay.runner.scenario] Add negative replay scripts for invalid keys, disabled actions, stale focus, and out-of-bounds mouse inputs.

## Phase 2: Snapshot evidence

- [ ] [serial] r[interaction_replay.snapshots] Add deterministic state and optional render snapshot hashing with BLAKE3.
- [ ] [parallel] r[interaction_replay.snapshots.scenario] Add positive snapshot tests with stable expected state and snapshot hashes.
- [ ] [parallel] r[interaction_replay.runner.scenario] Add negative tests proving malformed scripts fail with deterministic diagnostics.

## Phase 3: Widget adoption

- [ ] [serial] r[interaction_replay.adoption] Add replay fixtures for spreadsheet, nodegraph, tree, chrome menu, and leader-key interactions.
- [ ] [serial] r[interaction_replay.adoption.scenario] Document how new widgets add replay coverage.

## Drain Blocker

Blocked pending a fixture/evidence decision: replay snapshots require a stable fixture storage format plus a BLAKE3-backed artifact manifest and workspace dependency policy. Next best step: approve the replay fixture schema location and whether BLAKE3 is added to `ratcore` or kept in a renderer/test harness crate.
