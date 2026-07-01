## Context

Ratatui primitive APIs sit below application widgets. Some are best taught through direct showcase snippets, while others can improve reusable Subwayrat style/layout code. The existing Ratcore boundary requires any shared behavior to be deterministic data/projection logic, not Ratatui buffer rendering.

## Decisions

### 1. Treat primitives as authoring guidance and evidence

**Choice:** Cover primitives through docs and showcase examples first, with reusable helpers only when multiple widgets need the same pure behavior.

**Rationale:** Ratatui already owns the primitive APIs. Rats should explain how it uses them rather than hide them behind unnecessary wrappers.

### 2. Keep shared geometry pure

**Choice:** If a layout primitive inspires shared behavior, extract pure geometry/projection functions that take explicit sizes and return data, while Ratatui-specific drawing remains in Subwayrat.

**Rationale:** This keeps Ratcore free of Ratatui buffers and follows the workspace's functional-core boundary.

### 3. Require edge-case examples

**Choice:** Primitive coverage must include zero-sized or impossible geometry, invalid colors, masked/empty text, and symbol fallback states where relevant.

**Rationale:** Low-level primitives often fail at boundaries. Showing safe degradation makes widget authoring guidance useful.

### 4. Avoid unstable feature coupling

**Choice:** Do not require unstable Ratatui primitive features for this coverage unless the feature-policy Cairn explicitly approves them.

**Rationale:** Primitive coverage should be stable by default. Unstable APIs need a separate opt-in policy.

## Risks / Trade-offs

- Directly showcasing too many primitives can distract from Subwayrat widgets. Group examples by authoring concern.
- Some primitives are re-exported through the prelude; examples should use explicit paths when that improves diff/readability.
- Pure helper extraction can overfit current examples. Only extract when multiple call sites benefit.
