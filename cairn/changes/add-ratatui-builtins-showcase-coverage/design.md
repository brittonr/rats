## Context

Subwayrat already includes domain widgets such as spreadsheet, tree, agenda, markdown, fuzzy finder, chrome, image, spinner, and terminal IDE shell. Ratatui's built-ins are lower-level but valuable, especially for charts, gauges, canvas shapes, decorations, and primitive widgets. The goal is not to wrap everything; it is to make the decision visible.

## Decisions

### 1. Prefer showcase evidence before wrappers

**Choice:** Add direct showcase examples for Ratatui built-ins before creating Subwayrat wrappers.

**Rationale:** Many built-ins are already useful as pass-through APIs. A wrapper should only exist when it adds shared state, theme integration, domain behavior, or cross-renderer evidence.

### 2. Group built-ins by behavior family

**Choice:** Classify built-ins into data visualization, canvas/drawing, calendar/date, layout decoration, scrolling/progress, and branding/demo families.

**Rationale:** Family-level rows keep the matrix maintainable and align with user-facing decisions.

### 3. Keep demo data deterministic

**Choice:** Showcase examples should use fixed data and explicit edge states instead of random or time-dependent values.

**Rationale:** Deterministic data makes snapshots, documentation, and future parity checks stable.

### 4. Treat tiny and empty states as first-class evidence

**Choice:** Add negative states for empty datasets, invalid ranges, missing labels, and tiny viewports wherever a built-in is showcased or wrapped.

**Rationale:** Built-ins often degrade differently under tight terminal geometry. Safe behavior needs explicit evidence.

## Risks / Trade-offs

- A broad showcase tab can become visual clutter. Prefer grouped sections or a dedicated Ratatui built-ins tab.
- Some built-ins, such as maps or mascots, may be demonstration-only. Mark them as showcase-only rather than product dependencies.
- Wrappers around charts/canvas can become large. Defer domain-specific visualization APIs to separate Cairn changes if needed.
