## Phase 1: Adoption matrix

- [ ] [serial] r[interaction_replay.adoption_matrix.scenario] Inventory high-interaction widget candidates, current replay fixtures, pure model adapter availability, and missing unsupported reasons.
- [ ] [serial] r[interaction_replay.adoption_matrix] Publish the adoption matrix with fixture IDs, assertion coverage, renderer snapshot status, and blockers.
- [ ] [parallel] r[interaction_replay.negative_replay_pack] Select the first widget group for paired positive and negative replay fixtures.

## Phase 2: Replay fixture expansion

- [ ] [serial] r[interaction_replay.negative_replay_pack] Add happy-path replay scripts for the selected widget group against pure model adapters.
- [ ] [serial] r[interaction_replay.negative_replay_pack.scenario] Add negative replay scripts for stale focus, disabled action, malformed input, out-of-bounds movement, or unsupported event behavior.
- [ ] [parallel] r[interaction_replay.adoption_matrix] Bind accepted replay outcomes to deterministic state snapshots and BLAKE3 artifact hashes where renderer evidence exists.

## Phase 3: Verification and archive

- [ ] [serial] r[interaction_replay.negative_replay_pack.scenario] Verify malformed replay scripts fail with deterministic issue details and leave prior state unchanged.
- [ ] [parallel] r[interaction_replay.adoption_matrix.scenario] Run focused replay/model checks and update `docs/interaction-replay-fixtures.md`.
- [ ] [serial] r[interaction_replay.adoption_matrix] Sync accepted spec updates, archive the change, and commit the completed work.
