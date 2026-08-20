## Why

Mobile list workflows depend on horizontal swipe affordances for archive, delete, pin, complete, and reveal-more actions. Existing pointer routing covers mouse/touch taxonomy, but Meteorite lacks a reusable row-level gesture model with safe reveal, commit, and cancel behavior.

## What Changes

- Add renderer-neutral mobile projection logic for `SwipeableListItem` / `SwipeActions` so layout, state, and intents are testable without DOM or browser setup.
- Add Meteorite component shells that render the projected state, apply safe-area/touch-friendly styling where relevant, and emit typed intents instead of mutating application data directly.
- Add positive and negative tests for normal mobile states, invalid inputs, tiny viewports, disabled interactions, stale gesture data, and deterministic diagnostics.
- Add showcase coverage and user-facing documentation for the mobile behavior and degraded states.

## Impact

- **Files**: `ratcore/src/mobile/swipe.rs`, `meteorite/crates/met-widgets/src/swipeable_list_item.rs`, pointer replay fixtures, `meteorite/crates/met-showcase/*`, and swipe interaction docs.
- **Testing**: pure projection tests, component shell rendering checks, pointer/touch replay where the component handles gestures, accessibility assertions, and focused `met-showcase` validation.
