## Why

`rat-showcase` and `met-showcase` demonstrate similar component ideas, but examples, state matrices, and edge cases are not guaranteed to match. Shared fixture definitions would make TUI and web showcase coverage comparable and would give documentation, visual snapshots, and regression tests a single source of example truth.

## What Changes

- Add a renderer-neutral showcase fixture model for component examples, states, controls, and expected capabilities.
- Store shared fixture data in typed source files and expose generated Rust data for both showcases.
- Update TUI and Meteorite showcases to render fixture-backed examples where components overlap.
- Add coverage reports showing which fixtures each renderer supports.

## Impact

- **Files**: shared fixture source, generated fixture data, `rat-showcase`, `met-showcase`, docs.
- **Testing**: positive fixture loading/rendering tests and negative tests for malformed or unsupported fixture definitions.
