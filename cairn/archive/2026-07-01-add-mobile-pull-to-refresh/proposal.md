## Why

Touch users expect scrollable feeds and lists to expose a pull-to-refresh gesture. Current loaders and progress widgets show loading state, but they do not own the drag-to-arm state machine, nested scroll handoff, or refresh intent emission.

## What Changes

- Add renderer-neutral mobile projection logic for `PullToRefresh` so layout, state, and intents are testable without DOM or browser setup.
- Add Meteorite component shells that render the projected state, apply safe-area/touch-friendly styling where relevant, and emit typed intents instead of mutating application data directly.
- Add positive and negative tests for normal mobile states, invalid inputs, tiny viewports, disabled interactions, stale gesture data, and deterministic diagnostics.
- Add showcase coverage and user-facing documentation for the mobile behavior and degraded states.

## Impact

- **Files**: `ratcore/src/mobile/pull_to_refresh.rs`, `meteorite/crates/met-widgets/src/pull_to_refresh.rs`, interaction replay fixtures, `meteorite/crates/met-showcase/*`, and refresh docs.
- **Testing**: pure projection tests, component shell rendering checks, pointer/touch replay where the component handles gestures, accessibility assertions, and focused `met-showcase` validation.
