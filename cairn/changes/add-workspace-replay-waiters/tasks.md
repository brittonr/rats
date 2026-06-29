## Phase 1: Wait predicate core

- [x] [serial] r[interaction_replay.wait_conditions] Define deterministic wait predicates for workspace status, pane content snapshots, layout shape, focus target, and diagnostic presence.
- [x] [serial] r[interaction_replay.wait_diagnostics] Add negative tests for missing targets, unsupported predicates, unmet predicates, stale focus, disabled commands, and impossible geometry.
- [x] [parallel] r[interaction_replay.wait_conditions.scenario] Document how imperative harnesses feed events into the pure replay runner without adding wall-clock behavior to `ratcore`.

## Phase 2: Workspace shell fixtures

- [x] [serial] r[interaction_replay.workspace_shell_fixtures] Add positive replay fixtures for split, focus, preserve-focus background pane creation, status update, and layout transition scenarios.
- [x] [serial] r[interaction_replay.workspace_shell_fixtures] Add negative replay fixtures for stale live IDs, disabled actions, missing status adapters, unsupported predicates, and impossible layout targets.
- [x] [parallel] r[terminal_ide_kit.workspace_shell_replay_evidence] Bind fixture outcomes to deterministic state snapshots and BLAKE3 hashes where snapshot artifacts are emitted.

## Phase 3: Evidence and validation

- [x] [serial] r[interaction_replay.workspace_shell_fixtures.scenario] Publish a workspace shell replay evidence row in docs or fixture coverage output.
- [x] [parallel] r[interaction_replay.wait_diagnostics.scenario] Verify failed waits preserve the last accepted state and emit stable diagnostics.
- [x] [serial] [depends:verification] Run focused replay/ratcore checks, pre-commit or documented blocker, and Cairn validation/gates.
