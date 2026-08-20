## Context

The existing shared router can only help if renderer shells send it complete normalized events and hit maps. Current gaps include:

- Subwayrat terminal shell: handles `MouseEventKind::Down(MouseButton::Left)` and scroll up/down in the showcase loop; other button, move, drag, release, and horizontal-scroll paths are ignored.
- Ratzilla shell: maps `ButtonDown`, `ButtonUp`, `SingleClick`, and `DoubleClick` buttons but treats `Moved`, `Entered`, `Exited`, and `Unidentified` as unknown-button diagnostics.
- Meteorite DOM stack: click, hover, context menu, selection, and overlay close behavior are mostly component-local Dioxus handlers.
- Docking: shared drag/resize session cores exist, but renderer pointer outcomes need a consistent adapter path into those sessions.

## Decisions

### 1. Adapter crates own backend event extraction

**Choice:** Keep crossterm, Ratzilla, Dioxus, and browser details in renderer adapter modules. The shared core receives already-normalized pointer events and immutable hit maps.

**Rationale:** This preserves the functional-core / imperative-shell split and avoids leaking event-loop lifetimes into ratcore.

### 2. Hit maps are generated from existing geometry outputs

**Choice:** Build renderer hit maps from existing shell, chrome, docking, and widget geometry helpers rather than manually duplicating coordinates.

**Rationale:** Mouse routing must match rendered regions. Deriving hit maps from the same geometry minimizes drift and makes parity tests deterministic.

### 3. Full support includes explicit unsupported diagnostics

**Choice:** If a terminal or browser backend cannot report an event class, the adapter records an unsupported or unavailable diagnostic instead of silently omitting the path.

**Rationale:** Terminal mouse capabilities vary, and some browser/Ratzilla abstractions may not expose every DOM event. Visible diagnostics are required before claiming coverage.

### 4. Drag and resize use shared docking sessions

**Choice:** Renderer mouse adapters route drag phases to shared docking drag/resize session reducers, then render preview metadata locally.

**Rationale:** The logical docking mutation must be shared; DOM and terminal preview rendering can remain renderer-specific.

## Risks / Trade-offs

- Some widgets currently combine event handling and state mutation. They may need pure reducer extraction before wiring hit-map routes cleanly.
- Browser event bubbling and terminal mouse capture differ. Adapters should expose route outcomes, not attempt to emulate one event system inside the other.
- Broad renderer wiring can be large. Land in slices by surface while keeping the shared adapter contract stable.
