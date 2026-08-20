## Why

Mobile layouts need first-class handling for notches, home indicators, browser viewport insets, and virtual keyboards. Without a shared model, each component guesses at padding and keyboard overlap, which makes bottom bars, forms, and sheets hide content on real devices.

## What Changes

- Add renderer-neutral mobile projection logic for `SafeArea` and `KeyboardAvoidingView` so layout, state, and intents are testable without DOM or browser setup.
- Add Meteorite component shells that render the projected state, apply safe-area/touch-friendly styling where relevant, and emit typed intents instead of mutating application data directly.
- Add positive and negative tests for normal mobile states, invalid inputs, tiny viewports, disabled interactions, stale gesture data, and deterministic diagnostics.
- Add showcase coverage and user-facing documentation for the mobile behavior and degraded states.

## Impact

- **Files**: `ratcore/src/mobile/safe_area.rs`, `meteorite/crates/met-layout/src/safe_area.rs`, `meteorite/crates/met-showcase/*`, and generated docs/snapshots for mobile layout states.
- **Testing**: pure projection tests, component shell rendering checks, pointer/touch replay where the component handles gestures, accessibility assertions, and focused `met-showcase` validation.
