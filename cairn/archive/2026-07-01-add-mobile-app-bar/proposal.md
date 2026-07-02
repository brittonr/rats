## Why

Mobile screens need a compact, safe-area-aware header for back navigation, route titles, contextual actions, and search entry. Existing desktop chrome primitives are too dense and do not model mobile overflow, safe-top padding, or touch-sized action slots.

## What Changes

- Add renderer-neutral mobile projection logic for `MobileAppBar` / `TopAppBar` so layout, state, and intents are testable without DOM or browser setup.
- Add Meteorite component shells that render the projected state, apply safe-area/touch-friendly styling where relevant, and emit typed intents instead of mutating application data directly.
- Add positive and negative tests for normal mobile states, invalid inputs, tiny viewports, disabled interactions, stale gesture data, and deterministic diagnostics.
- Add showcase coverage and user-facing documentation for the mobile behavior and degraded states.

## Impact

- **Files**: `ratcore/src/mobile/app_bar.rs`, `meteorite/crates/met-widgets/src/mobile_app_bar.rs`, `meteorite/crates/met-showcase/*`, and mobile chrome docs.
- **Testing**: pure projection tests, component shell rendering checks, pointer/touch replay where the component handles gestures, accessibility assertions, and focused `met-showcase` validation.
