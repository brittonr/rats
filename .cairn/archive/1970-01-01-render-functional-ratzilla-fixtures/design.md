## Context

`WebShowcaseModel` derives browser fixture rows and widget IDs from the Ratcore catalog. `render_selected_widget` returns early to `render_shared_fixture_context` whenever a catalog row exists, so the current browser catalog is a metadata browser rather than a functional fixture gallery. This change preserves the useful catalog route but adds a renderer-owned implementation registry.

## Decisions

### 1. Registry entries are explicit and fixture-specific

A Ratzilla fixture entry names the stable fixture ID, supported state variant, renderer function/adapter, local reducer or accepted shared projection, supported interaction classes, diagnostics, and evidence label. Registry validation rejects duplicate IDs, a catalog-supported row without an implementation, an implementation not present in the selected catalog scope, native-only dependencies, and complete evidence without render and interaction proof.

No callback registry enters Ratcore. Function pointers or renderer closures remain private, static shell implementation details; checked catalog/evidence data remains plain values.

### 2. Render real components from accepted state

Each first-wave fixture uses the existing Subwayrat widget/chrome implementation or a thin package-owned adapter. Shared Ratcore fixture data may supply identity, labels, actions, tokens, and logical state, but `rat-ratzilla` owns layout, cell geometry, styles, and Ratatui buffers.

The body separates a navigable fixture list, the actual fixture viewport, and bounded evidence/help. Catalog context no longer replaces the widget viewport. Zero/tiny areas return deterministic clipped/unsupported output without panic.

### 3. Input reaches a reducer before rendering

Navigation and fixture interactions become typed messages. Enter, Escape, arrows, activation, and supported pointer routes update local shell state or call an accepted shared reducer. The shell records diagnostics and invalidation; event delivery alone is not an accepted transition. Disabled, unknown, stale, unsupported, and out-of-bounds inputs preserve the complete prior fixture state.

### 4. Evidence proves implementation, not labels

Native tests inspect rendered buffer content unique to each fixture and post-transition state. Browser smoke selects each maintained fixture, waits for redraw, dispatches representative input, and observes finite state markers and rendered cell text. A catalog label alone cannot satisfy the proof. Unsupported native-only paths and non-admitted fixtures remain visible.

## Validation Strategy

- Validate registry/catalog agreement and reject duplicate, missing, unknown, native-only, or unsupported-complete rows.
- Render every admitted fixture through `TestBackend` at normal, empty/tiny, and malformed-state boundaries.
- Replay typed navigation and interaction messages and compare complete pre/post state for rejection.
- Build/link/bundle the Ratzilla app and run one mounted render plus representative interaction per admitted fixture.
- Seed label-only output and prove it fails functional evidence validation.
- Keep existing browser catalog, input adapter, unsupported path, package profile, and native showcase checks passing.
