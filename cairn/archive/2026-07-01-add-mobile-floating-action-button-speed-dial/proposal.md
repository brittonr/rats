## Why

Mobile screens need a prominent primary action that stays thumb reachable and can expand into a short action set. Existing buttons and toolbars do not model safe-area anchoring, collision with bottom navigation/sheets, or expanded speed-dial action placement.

## What Changes

- Add renderer-neutral mobile projection logic for `FloatingActionButton` and `SpeedDial` so layout, state, and intents are testable without DOM or browser setup.
- Add Meteorite component shells that render the projected state, apply safe-area/touch-friendly styling where relevant, and emit typed intents instead of mutating application data directly.
- Add positive and negative tests for normal mobile states, invalid inputs, tiny viewports, disabled interactions, stale gesture data, and deterministic diagnostics.
- Add showcase coverage and user-facing documentation for the mobile behavior and degraded states.

## Impact

- **Files**: `ratcore/src/mobile/fab.rs`, `meteorite/crates/met-widgets/src/floating_action_button.rs`, `meteorite/crates/met-showcase/*`, and FAB/speed-dial docs.
- **Testing**: pure projection tests, component shell rendering checks, pointer/touch replay where the component handles gestures, accessibility assertions, and focused `met-showcase` validation.
