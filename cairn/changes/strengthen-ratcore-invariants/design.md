## Context

Ratcore already serves as the pure shared layer, and several accepted specs depend on renderer-neutral models. This change gives that shared layer a general invariant contract so future feature work can move behavior into ratcore without mixing core logic with UI shells.

## Decisions

### Invariant catalog as the entrypoint

**Choice:** Create a human-readable invariant catalog before broad refactors.

**Rationale:** Cataloging preconditions, postconditions, and error classes exposes which behavior is already shared and which behavior is still duplicated in renderer crates.

### Pure tests own correctness

**Choice:** Exercise invariants through ratcore functions with plain inputs and outputs, including positive and negative cases.

**Rationale:** Core behavior should be testable without standing up a terminal, browser, async runtime, filesystem, or mocks.

### Adapters remain imperative shells

**Choice:** Renderer crates may translate events and render state, but shared decisions and validation belong in ratcore.

**Rationale:** Thin shells reduce drift between Subwayrat and Meteorite while preserving renderer-owned presentation.

## Risks / Trade-offs

- Some invariants may reveal duplicated behavior that needs separate Cairn changes to converge safely.
- Property-style tests can become too broad if they mix multiple features. Keep each invariant focused and deterministic.
