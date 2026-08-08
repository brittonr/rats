## Why

Rats has extensive repository-specific replay and runtime evidence. Application authors do not have one small API for headless messages, logical input, controlled effects, waits, or snapshot failures.

The new Linux starter provides a bounded first consumer. The existing `rat-showcase` provides a second application consumer for the same test concepts.

## What Changes

- Add a consumer-facing test kit for typed Rats application transitions.
- Drive logical input, resize, explicit ticks, effect outcomes, and shutdown without a terminal or browser.
- Add bounded waits over caller-supplied projections without sleeping or polling ambient state.
- Add typed assertions for state, effects, diagnostics, invalidation, focus, and semantic projections.
- Add deterministic state, semantic, Ratatui-cell, and Meteorite-projection snapshots through renderer-owned adapters.
- Add readable failure reports with the failing step, expected fact, observed typed summary, and snapshot diff.
- Adopt the test kit in the Linux starter and `rat-showcase` before it becomes the preferred public path.

## Out of Scope

- A live component inspector, reflection system, property bag, or arbitrary state serializer.
- CSS-selector control, browser automation replacement, or a universal DOM abstraction.
- Real effect execution, filesystem access, subprocesses, clipboard access, network access, or ambient clocks.
- Windows or macOS test support.
- Replacing existing exact Chromium, Linux PTY, or specialized evidence harnesses.

## Impact

- **Files**: a test-only reusable package or Ratcore test module, starter and showcase tests, renderer snapshot adapters, docs, and validation tools.
- **API**: a bounded test driver and typed assertion interfaces. Production application runtime contracts stay unchanged.
- **Dependencies**: test dependencies remain outside reusable production defaults.
- **Testing**: self-tests, starter adoption, showcase adoption, malformed scripts, bounded waits, snapshot diffs, and Cairn gates.
