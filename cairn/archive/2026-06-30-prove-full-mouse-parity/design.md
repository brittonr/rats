## Context

The support question needs an evidence-backed answer. Current evidence says the shared pointer routing core exists, but shell coverage is partial. The proof layer must show:

- which event kinds are fully supported;
- which surfaces consume shared routes;
- which renderer/backend capabilities are unavailable or intentionally divergent;
- which negative cases fail closed without mutating state;
- which validation commands were run.

## Decisions

### 1. Use renderer-neutral replay as primary proof

**Choice:** Define mouse replay fixtures in logical pointer terms, then project outcomes into DOM/TUI artifacts where useful.

**Rationale:** Replay validates shared semantics without requiring a live terminal or browser runtime for every assertion. Renderer smoke tests remain focused boundary checks.

### 2. Matrix rows own the phrase “full support”

**Choice:** Publish a parity matrix that lists every required mouse capability and each renderer/surface status.

**Rationale:** A single pass/fail statement hides partial support. Matrix evidence lets maintainers see complete, partial, unsupported, blocked, and intentionally divergent rows.

### 3. Negative evidence is mandatory

**Choice:** Every mouse replay group includes valid and invalid/boundary scripts.

**Rationale:** Full support includes safe failure for stale captures, unsupported events, disabled targets, missing starts, impossible geometry, and out-of-bounds coordinates.

### 4. Smoke tests prove shell event extraction only

**Choice:** Browser and terminal smoke tests dispatch representative backend events and assert adapter outcomes, not pixel-perfect visuals.

**Rationale:** Exact rendering differs by browser, font, and terminal. The required invariant is that backend events become deterministic shared outcomes.

## Risks / Trade-offs

- Terminal mouse capabilities vary by emulator. The matrix must distinguish unavailable backend capabilities from missing repository code.
- Browser/Ratzilla event synthesis can differ from native browser DOM events. Smoke tests should state the backend and event generator explicitly.
- Replay snapshot volume can grow quickly. Keep fixtures focused on capability classes and high-interaction surfaces.
