## Context

`docs/showcase-fixture-coverage.md` currently identifies `knowledge.workflow` as supported by Subwayrat and explicitly unsupported by Meteorite because the graph and agenda panels are pending. The shared fixture schema and parity baseline already provide the neutral data contract; the missing work is a Meteorite-owned renderer projection plus evidence that the projection is complete.

## Decisions

### 1. Keep the fixture source renderer-neutral

**Choice:** Continue sourcing the workflow from the shared `ratcore` catalog and add only Meteorite projection code in Meteorite crates.

**Rationale:** The fixture catalog is the functional core. Meteorite should adapt the data into Dioxus components without forking fixture state, labels, controls, or diagnostics.

### 2. Render the workflow as composed Meteorite panels

**Choice:** Represent the workflow with a graph panel, agenda panel, metadata summary, and validation diagnostics section in `met-showcase`.

**Rationale:** The TUI showcase already demonstrates the logical workflow. A composed web projection proves parity while keeping visual layout renderer-owned.

### 3. Gate parity promotion on evidence

**Choice:** Leave the unsupported reason in place until generated docs and checked-in Meteorite snapshot evidence exist for the fixture/renderer pair.

**Rationale:** The parity baseline should not claim cross-renderer completion from code paths alone. Evidence must include deterministic artifact hashes and generated documentation rows.

### 4. Fail stale declarations deterministically

**Choice:** Add negative validation coverage for rows that mark Meteorite complete without required evidence, omit unsupported reasons, or reference stale fixture metadata.

**Rationale:** The gap should close once and stay closed. Bad parity rows must fail with actionable diagnostics instead of silently weakening the baseline.

## Risks / Trade-offs

- Meteorite components may not map one-to-one with TUI panels. The shared contract should compare logical fixture facts, not pixel-perfect layout.
- Snapshot evidence generation can increase check time. Keep focused evidence checks package-scoped and use existing generated-doc workflows where possible.
