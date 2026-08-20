## Why

The shared edge-case catalog now validates normal, empty, invalid, malformed, oversized, and unsupported showcase states, but maintainers still need visible `rat-showcase` and `met-showcase` evidence. Without renderer projection, edge coverage can pass in Ratcore while demos continue to show only happy paths.

## What Changes

- Publish validated edge-case summary data from Ratcore for selected fixtures.
- Surface the selected edge states in `rat-showcase` and `met-showcase` fixture parity views with diagnostics and unsupported reasons.
- Record focused smoke evidence that both showcases expose edge states or visible unsupported reasons.

## Impact

- **Files**: `ratcore/src/catalog/*`, `subwayrat/crates/rat-showcase/*`, `meteorite/crates/met-showcase/*`, `docs/showcase-edge-coverage.md`, `cairn/specs/showcase-fixtures/spec.md`.
- **Testing**: Ratcore positive/negative edge summary tests, focused `rat-showcase` and `met-showcase` checks, quality gate, and Cairn validation/gates.
