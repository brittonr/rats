## Why

The current fixture parity baseline still marks `knowledge.workflow` as TUI-only because the Meteorite graph and agenda panels are pending. That leaves one of the most product-facing shared examples unable to prove the cross-renderer story promised by the shared fixture catalog.

## What Changes

- Add a Meteorite projection for the shared `knowledge.workflow` fixture that renders graph, agenda, metadata, and diagnostics from the existing renderer-neutral catalog data.
- Promote the parity row only after checked-in Meteorite documentation and snapshot evidence exist for the fixture.
- Keep unsupported reasons and stale-evidence diagnostics deterministic while the gap is being closed.

## Impact

- **Files**: `ratcore/src/catalog/showcase.rs`, `meteorite/crates/met-showcase/*`, `meteorite/crates/met-*`, `docs/showcase-fixture-coverage.md`, `docs/knowledge-app-kit-showcase.md`, `docs/generated/**/*`, `cairn/specs/showcase-fixtures/spec.md`.
- **Testing**: baseline fixture/parity tests, focused `met-showcase` checks, positive and negative fixture validation tests, generated docs/snapshot evidence assertions, and Cairn validation/gates.
