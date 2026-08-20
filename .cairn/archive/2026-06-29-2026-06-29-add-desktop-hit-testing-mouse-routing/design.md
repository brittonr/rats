## Context

Pointer behavior should not be inferred by each widget independently. A desktop shell needs a deterministic routing layer that can answer which control is under the pointer, whether an overlay captures input, and what typed intent should be emitted. The shared layer must remain independent of DOM APIs and terminal buffers.

## Decisions

### 1. Normalize pointer input before routing

**Choice:** Adapters convert DOM pointer events and terminal mouse events into a shared pointer event enum with explicit coordinates, button, modifiers, phase, and source metadata.

**Rationale:** Pure routing can be tested with in-memory events while renderers keep platform-specific event decoding.

### 2. Use immutable hit maps

**Choice:** Renderers or pure layout helpers produce hit regions with target IDs, z-order, enabled state, visibility, capture policy, and action metadata.

**Rationale:** Routing becomes a deterministic query over explicit data instead of hidden widget state.

### 3. Separate route selection from state mutation

**Choice:** The router returns typed route outcomes or diagnostics; application reducers apply the resulting command.

**Rationale:** This keeps pointer routing as functional core and preserves existing action/docking reducer boundaries.

### 4. Include overlay capture and pass-through policies

**Choice:** Hit maps can mark modal overlays, popovers, transparent regions, and disabled regions with explicit capture/pass-through behavior.

**Rationale:** Desktop shells need predictable layering, especially when menus and dialogs overlap panels.

## Risks / Trade-offs

- Hit-map generation may duplicate renderer layout if not tied to existing pure geometry helpers. Prefer deriving maps from shared geometry outputs.
- DOM has native bubbling and capture. Meteorite adapters should translate native events into shared outcomes without pretending the shared core owns the browser event system.
- Terminal mouse support varies. Unsupported pointer phases must produce visible diagnostics or adapter no-ops rather than partial behavior.
