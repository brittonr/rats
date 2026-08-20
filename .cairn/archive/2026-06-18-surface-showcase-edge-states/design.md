## Context

`docs/showcase-edge-coverage.md` and `ratcore::showcase_fixtures` define the edge-case contract. Current showcase parity surfaces already render shared fixture facts, so the narrowest useful follow-up is to project edge-case summaries into those existing surfaces instead of creating new renderer-specific demos.

## Decisions

### 1. Ratcore owns the edge summary

**Choice:** Add a pure Ratcore summary builder over validated edge-case fixtures.

**Rationale:** Both renderers can consume the same stable state IDs, labels, diagnostics, and unsupported reasons without duplicating validation rules.

### 2. Existing parity surfaces get the first projection

**Choice:** Extend the current `rat-showcase` Parity tab and `met-showcase` Fixture Parity section with edge-state summaries.

**Rationale:** These surfaces already communicate fixture support and are covered by focused checks. Extending them keeps the shell thin and avoids a broad UI redesign.

### 3. Unsupported remains visible

**Choice:** Renderer projections must display unsupported or hidden edge states with reasons instead of filtering them out.

**Rationale:** The goal is regression evidence, not just new happy-path examples.

## Risks / Trade-offs

- Adding too much UI detail can clutter parity views. Keep the first projection compact: state label, kind, renderer visibility, diagnostics, and reasons.
- Some edge states remain catalog-level evidence rather than full screenshots. Record follow-up needs explicitly in docs.
