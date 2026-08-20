## Why

Mobile filtering needs compact, touch-friendly choice controls. Existing tabs, radios, selects, and badges cover related desktop patterns, but they do not provide segmented single-choice controls, horizontally wrapping filter chips, or shared selected-chip projection.

## What Changes

- Add renderer-neutral mobile projection logic for `SegmentedControl` and `FilterChips` so layout, state, and intents are testable without DOM or browser setup.
- Add Meteorite component shells that render the projected state, apply safe-area/touch-friendly styling where relevant, and emit typed intents instead of mutating application data directly.
- Add positive and negative tests for normal mobile states, invalid inputs, tiny viewports, disabled interactions, stale gesture data, and deterministic diagnostics.
- Add showcase coverage and user-facing documentation for the mobile behavior and degraded states.

## Impact

- **Files**: `ratcore/src/mobile/selection_controls.rs`, `meteorite/crates/met-widgets/src/segmented_control.rs`, `meteorite/crates/met-widgets/src/filter_chips.rs`, `meteorite/crates/met-showcase/*`, and selection-control docs.
- **Testing**: pure projection tests, component shell rendering checks, pointer/touch replay where the component handles gestures, accessibility assertions, and focused `met-showcase` validation.
