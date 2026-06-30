## Phase 1: Pure replay adapter

- [x] [serial] r[interaction_replay.leader_key_fixtures] Add a pure leader-key replay target that wraps `ratcore::leaderkey` state transitions.
- [x] [serial] r[interaction_replay.leader_key_fixtures] Add positive replay script coverage for submenu navigation and action activation.
- [x] [serial] r[interaction_replay.leader_key_fixtures] Add negative replay script coverage for disabled actions, stale focus, and unsupported keys.

## Phase 2: Evidence and docs

- [x] [parallel] r[interaction_replay.leader_key_fixtures.scenario] Update replay adoption matrix evidence with fixture IDs, assertions, hashes, and remaining renderer artifact status.
- [x] [parallel] [depends:interaction_replay.negative_replay_pack] Keep positive and negative leader-key coverage paired in tests.

## Phase 3: Validation

- [x] [serial] [depends:verification] Run baseline/focused ratcore checks, quality/pre-commit, Cairn validation/gates, and archive the completed change.
