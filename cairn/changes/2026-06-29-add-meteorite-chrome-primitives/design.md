## Context

`rat-chrome` already owns terminal structural chrome. Meteorite currently wraps many Dioxus primitives and has layout/overlay crates, but does not provide desktop-style chrome components that can be composed into an IDE or OS-like shell.

## Decisions

### 1. Start with a Meteorite chrome adapter layer

**Choice:** Add Meteorite-facing chrome models and Dioxus components instead of trying to reuse ratatui rendering types directly.

**Rationale:** The semantics should converge, but DOM rendering and terminal cell rendering are different shells. A narrow adapter keeps shared behavior testable while letting Meteorite own CSS and ARIA details.

### 2. Keep content regions caller-owned

**Choice:** Frame components return or expose body slots for caller content rather than rendering application content themselves.

**Rationale:** This matches `rat-chrome` and prevents chrome from becoming an application framework.

### 3. Use typed intents for interaction

**Choice:** Menu, toolbar, breadcrumb, and dialog controls emit typed intents or action IDs; reducers validate state elsewhere.

**Rationale:** Components remain render shells and do not mutate shared state directly.

### 4. Treat parity as semantic, not pixel-identical

**Choice:** Parity evidence compares shared labels, disabled states, truncation decisions, action IDs, and diagnostics, while DOM/CSS presentation may differ from TUI cells.

**Rationale:** Desktop web chrome should look native to Meteorite while preserving shared behavior.

## Risks / Trade-offs

- Adding a new crate may increase workspace surface area. Keep APIs small and mirror existing Meteorite crate boundaries.
- Dioxus primitives do not supply all desktop chrome semantics. Use pure adapters for the missing behavior.
- Avoid coupling Meteorite to ratatui `Rect`; use renderer-neutral geometry or slot/view-model data where layout must be shared.
