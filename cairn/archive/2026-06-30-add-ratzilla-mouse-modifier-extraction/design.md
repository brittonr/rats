## Context

`ratcore::subwayrat_web_renderer::RatzillaMouseInput` already stores `PointerModifiers`, and `normalize_ratzilla_mouse_input` preserves that metadata in shared `PointerEvent` values. The remaining gap is the renderer shell: `rat-ratzilla` builds `RatzillaMouseInput` from concrete `ratzilla::event::MouseEvent` but currently does not populate the modifier field.

The upstream Ratzilla 0.3.1 event record contains `ctrl`, `alt`, and `shift` booleans. It does not expose `meta` on mouse events, even though browser `MouseEvent` has `metaKey`.

## Decisions

### 1. Extract modifiers at the renderer boundary

**Choice:** Add a small pure helper that converts Ratzilla mouse modifier booleans into `PointerModifiers`, then call it from the `wasm32` event adapter.

**Rationale:** Browser and Ratzilla event lifetimes remain in the imperative shell; Ratcore continues receiving renderer-neutral data.

### 2. Publish smoke-visible modifier evidence

**Choice:** Carry successful pointer modifier metadata in `WebInputOutcome` and render it in the Ratzilla showcase footer so the browser smoke can assert modifier dispatch through the live Ratzilla grid.

**Rationale:** Unit tests prove the pure adapter; browser smoke proves the real shell path uses the modifier extraction.

### 3. Keep missing `meta` explicit

**Choice:** Preserve `meta: false` in the helper and document that Ratzilla 0.3.1 does not expose a mouse meta field.

**Rationale:** The parity matrix should not claim unsupported backend data is complete. The next action becomes a precise backend exposure/upgrade decision rather than an ambiguous shell-adapter gap.

## Risks / Trade-offs

- Adding modifier metadata to `WebInputOutcome` changes an internal workspace-facing data contract, but it remains renderer-neutral and optional for non-pointer inputs.
- Browser smoke can prove `ctrl`/`alt`/`shift`; it cannot prove `meta` until the Ratzilla event type exposes it.
