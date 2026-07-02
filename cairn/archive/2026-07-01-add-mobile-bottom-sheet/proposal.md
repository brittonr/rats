## Why

Bottom sheets are the central mobile surface for contextual details, pickers, and progressive disclosure. Current popovers/dialogs are desktop-oriented and do not model detents, drag gestures, scrims, or scroll handoff from a bottom-anchored panel.

## What Changes

- Add renderer-neutral mobile projection logic for `BottomSheet` so layout, state, and intents are testable without DOM or browser setup.
- Add Meteorite component shells that render the projected state, apply safe-area/touch-friendly styling where relevant, and emit typed intents instead of mutating application data directly.
- Add positive and negative tests for normal mobile states, invalid inputs, tiny viewports, disabled interactions, stale gesture data, and deterministic diagnostics.
- Add showcase coverage and user-facing documentation for the mobile behavior and degraded states.

## Impact

- **Files**: `ratcore/src/mobile/bottom_sheet.rs`, `meteorite/crates/met-overlay/src/bottom_sheet.rs`, `meteorite/crates/met-showcase/*`, and bottom-sheet interaction docs.
- **Testing**: pure projection tests, component shell rendering checks, pointer/touch replay where the component handles gestures, accessibility assertions, and focused `met-showcase` validation.
