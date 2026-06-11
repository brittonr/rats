## Context

Docking is mostly data structure and geometry, not rendering. The shared core should produce panel regions and state transitions; renderers should own drag visuals, hit-testing shells, and component content.

## Decisions

### 1. Use a panel tree with explicit node IDs

**Choice:** Represent docks as a tree of split nodes, tab groups, leaves, and floating panel records with stable IDs.

**Rationale:** A tree can express IDE layouts, terminal split panes, and browser docking without committing to one renderer.

### 2. Model drag/drop as intent

**Choice:** Renderer shells translate pointer or keyboard interactions into pure docking intents such as split, tab, float, reorder, or reject.

**Rationale:** Hit-testing differs by renderer, but the operation semantics and validation can be shared.

### 3. Version persisted layouts

**Choice:** Persist layout snapshots with schema version, panel IDs, geometry constraints, and validation diagnostics.

**Rationale:** Applications need stable workspace restore behavior and safe failure when layouts are stale or corrupted.

## Risks / Trade-offs

- Existing `met-docking` APIs may not align exactly with a shared core. Add adapters before removing old public types.
- Drag/drop visuals are intentionally out of core scope and must remain renderer-owned.
