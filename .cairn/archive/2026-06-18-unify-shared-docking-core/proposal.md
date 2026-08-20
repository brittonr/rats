## Why

The workspace has shared `ratcore` layout concepts and richer Meteorite docking behavior, but docking semantics are not yet fully converged around one renderer-neutral source of truth. That makes parity between web drag/drop and TUI keyboard shells harder to prove and risks duplicated layout validation rules.

## What Changes

- Make `ratcore` the shared deterministic docking core for panel IDs, split/tab/focus state, constraints, operations, and diagnostics.
- Adapt Meteorite docking and Subwayrat workspace surfaces to the shared logical model while keeping hit-testing and visuals renderer-owned.
- Add compatibility or migration diagnostics for existing Meteorite presets and persisted layouts.

## Impact

- **Files**: `ratcore/src/arrange/*`, `meteorite/crates/met-docking/*`, Subwayrat docking/split/scroll workspace crates as needed, persistence fixtures/tests, `docs/*` if layout behavior is documented, `cairn/specs/docking-layout/spec.md`.
- **Testing**: baseline Meteorite docking tests, shared core positive/negative operation tests, adapter parity tests, persistence migration tests, focused package checks, and Cairn validation/gates.
