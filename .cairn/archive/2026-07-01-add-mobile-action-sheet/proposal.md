## Why

Mobile destructive and contextual actions should appear as a thumb-reachable action sheet rather than a desktop context menu. The repo has context menus and dialogs, but lacks grouped mobile action roles, cancel rows, destructive styling, and safe-bottom presentation.

## What Changes

- Add renderer-neutral mobile projection logic for `ActionSheet` so layout, state, and intents are testable without DOM or browser setup.
- Add Meteorite component shells that render the projected state, apply safe-area/touch-friendly styling where relevant, and emit typed intents instead of mutating application data directly.
- Add positive and negative tests for normal mobile states, invalid inputs, tiny viewports, disabled interactions, stale gesture data, and deterministic diagnostics.
- Add showcase coverage and user-facing documentation for the mobile behavior and degraded states.

## Impact

- **Files**: `ratcore/src/mobile/action_sheet.rs`, `meteorite/crates/met-overlay/src/action_sheet.rs`, `meteorite/crates/met-showcase/*`, and action-sheet docs.
- **Testing**: pure projection tests, component shell rendering checks, pointer/touch replay where the component handles gestures, accessibility assertions, and focused `met-showcase` validation.
