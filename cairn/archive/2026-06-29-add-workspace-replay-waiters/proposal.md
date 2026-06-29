## Why

Herdr's `wait output` and `wait agent-status` workflow is valuable for automation, but Rats should adapt it as deterministic replay and state-wait contracts instead of real-time terminal scraping. Workspace shell behavior needs replay evidence for no-focus operations, stale IDs, disabled commands, status rollups, and layout transitions.

## What Changes

- Extend interaction replay with deterministic wait conditions over workspace shell state, pane content snapshots, status changes, layout changes, and command diagnostics.
- Add positive and negative workspace shell replay fixtures covering split, focus, preserve-focus, status updates, disabled commands, and stale live IDs.
- Make wait failures stable diagnostics that do not mutate accepted state or update snapshots.
- Publish replay evidence for terminal IDE/workspace shell scenarios.

## Impact

- **Files**: `ratcore/src/interaction_replay/*`, workspace shell reducer tests, fixture files under the replay or docs tree, showcase evidence docs, and Cairn specs for `interaction-replay` and `terminal-ide-kit`.
- **Testing**: deterministic wait-condition tests, timeout/missing-target/unsupported-predicate negative tests, workspace shell replay fixtures, snapshot hash checks, focused `ratcore` checks, and Cairn validation/gates.
