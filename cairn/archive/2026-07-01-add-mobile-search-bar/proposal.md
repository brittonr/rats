## Why

Mobile search needs a prominent focused surface with cancel, clear, recent queries, suggestions, and keyboard-aware layout. Existing text inputs and command palette cover input and desktop command search, but they do not model mobile search focus, suggestion ownership, or stale-result rejection.

## What Changes

- Add renderer-neutral mobile projection logic for `MobileSearchBar` so layout, state, and intents are testable without DOM or browser setup.
- Add Meteorite component shells that render the projected state, apply safe-area/touch-friendly styling where relevant, and emit typed intents instead of mutating application data directly.
- Add positive and negative tests for normal mobile states, invalid inputs, tiny viewports, disabled interactions, stale gesture data, and deterministic diagnostics.
- Add showcase coverage and user-facing documentation for the mobile behavior and degraded states.

## Impact

- **Files**: `ratcore/src/mobile/search.rs`, `meteorite/crates/met-widgets/src/mobile_search_bar.rs`, `meteorite/crates/met-showcase/*`, and search-bar docs.
- **Testing**: pure projection tests, component shell rendering checks, pointer/touch replay where the component handles gestures, accessibility assertions, and focused `met-showcase` validation.
