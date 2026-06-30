## Context

Subwayrat overlay migration evidence is centered on `rat-chrome` terminal shells. Meteorite has two relevant surfaces: shared desktop chrome frames exposed through `ratcore::chrome_primitives`/`met-widgets::chrome`, and web-native Dioxus overlay primitives exposed through `met-overlay` and related crates. Treating those as one implementation status hides the intended boundary.

## Decisions

### 1. Model overlay semantics as evidence, not a forced renderer migration

**Choice:** Add a pure evidence model that classifies each Meteorite overlay surface by semantic role instead of rewriting all Dioxus overlays to use shared chrome frames.

**Rationale:** Browser-native primitives own DOM focus, ARIA, anchoring, portals, and event behavior. Shared parity is useful for frame/action/diagnostic semantics, not for every pixel or DOM primitive.

### 2. Validate rows before claiming parity progress

**Choice:** The pure validator rejects missing surface IDs, owners, evidence, next actions, missing shared chrome kinds for shared rows, unsupported shared kinds, missing reasons for web-native/renderer-owned rows, and duplicate surface IDs.

**Rationale:** The renderer parity row should not move from partial to complete on narrative documentation alone.

### 3. Keep the matrix explicit about intentional divergence

**Choice:** Publish `docs/meteorite-overlay-semantics.md` with rows for shared frames and web-native/renderer-owned surfaces, then update `docs/renderer-parity-matrix.md` to point at that evidence.

**Rationale:** Maintainers can decide future slices from a durable evidence source without inferring intent from scattered component names.

## Risks / Trade-offs

- The evidence model can drift if new Meteorite overlay crates are added without updating the matrix. The next action field and ratcore tests make drift visible for changed rows, but they do not auto-discover crates.
- Marking the parity row complete could imply identical rendering if the docs are vague. The row and evidence matrix must state that parity is semantic and shared only where useful.
