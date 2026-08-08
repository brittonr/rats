## Context

`ratcore::knowledge_kit` owns application-supplied document identities, topology, navigation, search, and typed intents. Meteorite consumes this contract in a read-only knowledge graph.

Subwayrat has specialized agenda, backlink, capture, markdown, outline, tag, fuzzy, and nodegraph crates. These components do not form one read-only adapter for the shared knowledge fixture.

Ratzilla renders Ratatui buffers in a browser. It is a delivery path for the Subwayrat adapter, not an independent graphics renderer.

## Decisions

### 1. Build one read-only Subwayrat adapter

The adapter consumes an immutable shared knowledge projection. It owns selected panel, local viewport, focus, layout, and hit-region state.

It emits typed knowledge navigation or activation intents. It cannot mutate documents or execute effects.

### 2. Compose existing components where contracts match

The adapter uses existing Subwayrat components for outline, tags, backlinks, agenda, markdown, and fuzzy search where their inputs fit.

A thin package-owned view renders unmatched shared facts. It does not change the meaning of existing editable components.

### 3. Keep geometry local

Terminal node positions, graph summaries, panel bounds, wrapping, truncation, and pointer hit regions remain in Subwayrat.

Ratcore supplies topology and intents only. This change does not reopen the deferred scene-intent decision.

### 4. Use one typed interaction path

Keyboard and pointer events normalize into backend-neutral actions before they reach the adapter. The adapter uses current fixture and measurement generations.

Stale, disabled, missing, malformed, and out-of-bounds actions preserve accepted state and return diagnostics.

### 5. Prove real fixture behavior

The Ratzilla registry maps `knowledge.workflow` to the real Subwayrat adapter. Catalog labels alone cannot satisfy the row.

Native buffer tests prove implementation content. Exact Chromium tests prove mounted render, focus, keyboard, pointer, resize, accepted intent, rejection, and cleanup.

### 6. Preserve application authority

The fixture uses application-supplied synthetic documents. Accepted navigation and activation produce intents only.

The browser shell records zero authorized document, filesystem, network, clipboard, or URI effects.

## Validation Strategy

- Test adapter construction from valid shared knowledge fixtures.
- Test empty, narrow, stale, disabled, missing-target, duplicate, and malformed inputs.
- Render implementation-specific content through a native Ratatui test backend.
- Build and mount the exact Ratzilla bundle in maintained Chromium.
- Drive keyboard, pointer, resize, invalid action, and unmount scenarios.
- Check registry, catalog, portal, parity, authority, and dependency boundaries.

## Risks

- Existing knowledge widgets have different state models. Adapt only matching behavior and keep conversion explicit.
- The fixture can become a second knowledge application. Keep it read-only and fixture-bound.
- Graph rendering can pressure a shared scene abstraction. Use a terminal-local summary until a second maintained geometry consumer exists.
