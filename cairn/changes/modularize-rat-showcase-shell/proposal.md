## Why

`rat-showcase/src/main.rs` has grown into a large integration surface that mixes CLI parsing, terminal shell orchestration, tab state initialization, action handling, rendering, fixture views, parity views, and export logic. That makes future showcase work harder to review and increases the risk that a small tab change accidentally changes unrelated behavior.

## What Changes

- Introduce a modular showcase shell with stable tab modules for state, input handling, rendering, and optional export participation.
- Keep the terminal/process shell thin: CLI parsing, terminal lifecycle, event loop wiring, and top-level error handling only.
- Preserve current CLI help, Typst export behavior, tab labels, keybindings, fixture/parity content, and generated evidence outputs.

## Impact

- **Files**: `subwayrat/crates/rat-showcase/src/main.rs`, new `subwayrat/crates/rat-showcase/src/*` modules, `subwayrat/crates/rat-showcase/tests/*`, generated docs/snapshot evidence if module boundaries affect export ordering, `cairn/specs/showcase-shell/spec.md`.
- **Testing**: baseline `rat-showcase` help/export tests, package-scoped check, tab module unit tests, positive/negative action routing tests, and Cairn validation/gates.
