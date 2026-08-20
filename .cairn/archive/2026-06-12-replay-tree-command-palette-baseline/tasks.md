## Phase 1: Replay adapters

- [x] [serial] r[interaction_replay.widget_baseline] Add pure replay adapter helpers for tree navigation and command palette state.
- [x] [parallel] r[interaction_replay.widget_baseline.scenario] Add positive tree replay fixtures for expand, collapse, move, select, and cancel behavior.
- [x] [parallel] r[interaction_replay.widget_baseline.scenario] Add positive command palette replay fixtures for filter, move, select, and cancel behavior.

## Phase 2: Diagnostics and snapshots

- [x] [serial] r[interaction_replay.widget_baseline_diagnostics] Add negative replay fixtures for stale focus, out-of-bounds movement, unknown commands, malformed text input, disabled actions, and unsupported events.
- [x] [parallel] r[interaction_replay.widget_baseline_snapshots] Bind accepted replay outcomes to deterministic state snapshots and BLAKE3 hashes.
- [x] [parallel] r[interaction_replay.widget_baseline_diagnostics.scenario] Assert diagnostics name the failing script step, widget surface, and rejected input.

## Phase 3: Adoption docs

- [x] [serial] r[interaction_replay.widget_baseline] Document how future widget crates add replay fixtures without depending on terminal or browser I/O.
