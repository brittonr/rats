## Why

The interaction replay specs define deterministic scripts, runners, snapshots, and adoption targets, but the repo still needs broader fixture coverage for the widgets most likely to regress through multi-step input. Replay adoption should move from capability baseline to a visible matrix that guides fixture additions and evidence gaps.

## What Changes

- Publish a replay adoption matrix for high-interaction widgets, including supported fixtures, pure model adapters, state assertions, renderer snapshot status, and unsupported reasons.
- Add a regression pack for additional complex interactions such as outline editing, docking/tree movement, chrome menus, and command palette edge cases.
- Require positive and negative replay scripts for each adopted widget surface.

## Impact

- **Files**: `ratcore/src/evidence/*`, `ratcore/src/action/*`, relevant `subwayrat/crates/rat-*` model adapters/tests, `docs/interaction-replay-fixtures.md`, generated snapshot evidence, `cairn/specs/interaction-replay/spec.md`.
- **Testing**: replay validation tests for happy paths and malformed scripts, widget model assertion tests, snapshot hash assertions, focused package checks, and Cairn validation/gates.
