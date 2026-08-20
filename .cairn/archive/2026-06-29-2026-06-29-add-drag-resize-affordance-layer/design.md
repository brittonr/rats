## Context

The shared docking core already validates logical split, dock, undock, tab, reorder, focus, resize, and restore operations. This change adds the interaction layer that turns pointer or keyboard drag/resize affordances into those existing logical intents.

## Decisions

### 1. Model drag sessions explicitly

**Choice:** Represent drag start, update, preview, commit, and cancel as pure state transitions over a drag session record.

**Rationale:** Long-running pointer interactions need deterministic intermediate state that replay tests can inspect.

### 2. Keep accepted outcomes as docking intents

**Choice:** Dragging a panel, tab, splitter, or frame handle resolves to existing docking/window-shell commands when committed.

**Rationale:** The drag layer should not fork the source of truth for layout mutation.

### 3. Use hit maps as an input, not an owner

**Choice:** The drag layer consumes route outcomes and hit-region metadata from the pointer-routing capability but does not generate platform pointer events itself.

**Rationale:** This keeps dependencies explicit and allows keyboard-driven resize to use the same reducer.

### 4. Preview is declarative

**Choice:** Ghosts, drop indicators, and resize previews are model records with target IDs, bounds, allowed state, and diagnostics.

**Rationale:** Renderers can draw appropriate visuals while tests compare deterministic preview data.

## Risks / Trade-offs

- Drag affordances can be renderer-heavy. Keep the pure core focused on session state, constraints, preview metadata, and emitted intents.
- Terminal mouse drag support may be partial. Unsupported phases should be explicit diagnostics, not hidden feature gaps.
- Drop-zone scoring can be subjective. Define stable ordering and tie-breakers before renderer polish.
