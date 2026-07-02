## Why

Mobile applications need persistent thumb-reachable route switching. Existing tabs and desktop status bars do not provide safe-bottom layout, route badges, selected-route projection, or touch-first navigation semantics.

## What Changes

- Add renderer-neutral mobile projection logic for `BottomNavigation` / `MobileTabBar` so layout, state, and intents are testable without DOM or browser setup.
- Add Meteorite component shells that render the projected state, apply safe-area/touch-friendly styling where relevant, and emit typed intents instead of mutating application data directly.
- Add positive and negative tests for normal mobile states, invalid inputs, tiny viewports, disabled interactions, stale gesture data, and deterministic diagnostics.
- Add showcase coverage and user-facing documentation for the mobile behavior and degraded states.

## Impact

- **Files**: `ratcore/src/mobile/bottom_navigation.rs`, `meteorite/crates/met-widgets/src/bottom_navigation.rs`, `meteorite/crates/met-showcase/*`, and mobile navigation docs.
- **Testing**: pure projection tests, component shell rendering checks, pointer/touch replay where the component handles gestures, accessibility assertions, and focused `met-showcase` validation.
