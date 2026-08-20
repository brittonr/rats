## Context

Widget crates need the same deterministic answer to questions like which rows are visible, where the cursor lands after page movement, and how selections clamp when the data size changes. Those answers do not depend on ratatui or Dioxus.

## Decisions

### 1. Model viewport state as pure data

**Choice:** Store cursor index, scroll offset, viewport extent, item count, optional anchor, and optional selection range in `ratcore` types.

**Rationale:** Pure data makes scrolling behavior easy to test with plain assertions and reusable across renderers.

### 2. Keep renderer measurement outside the core

**Choice:** The core accepts already-computed item extents and viewport size; renderers own text measurement and DOM or terminal layout details.

**Rationale:** This preserves the functional-core boundary while still sharing the complex movement and clamping logic.

### 3. Prefer explicit failure for invalid ranges

**Choice:** Constructors and update functions return deterministic errors for malformed selection ranges or impossible geometry.

**Rationale:** Silent correction can hide application bugs. Fail-closed errors make edge cases visible during tests.

## Risks / Trade-offs

- Variable-height content can complicate the core. Start with line/row extents and expose an extension point for measured item heights.
- Some existing widgets may need compatibility wrappers to avoid breaking downstream state structs immediately.
