## Why

`ratcore` is the shared pure-logic crate for both UI stacks, so unrecorded invariants become hidden coupling. Before adding more shared behavior, the workspace should name the core assumptions, test them without renderer shells, and make invalid inputs fail through deterministic diagnostics rather than panics or renderer-specific fallbacks.

## What Changes

- Add a Ratcore invariant catalog covering shared models, operations, preconditions, postconditions, and error classes.
- Strengthen pure-core tests with happy-path, boundary, invalid-input, and property-style cases.
- Keep renderer adapters thin and prove that invariant checks do not depend on ratatui, Dioxus, filesystem, or process state.

## Impact

- **Files**: `ratcore/`, `ratcore/AGENTS.md`, relevant `subwayrat` and `meteorite` adapter tests, `docs/ratcore-invariants.md`, `cairn/specs/ratcore-invariants/spec.md`.
- **Testing**: baseline ratcore tests before edits, post-change ratcore tests, positive invariant cases, negative invalid-input cases, and adapter smoke checks where shared behavior is consumed.
