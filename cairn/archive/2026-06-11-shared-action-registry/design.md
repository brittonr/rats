## Context

Command-like UI elements exist in both frontend stacks, but each crate currently owns its own descriptor shape. The shared piece is pure metadata and deterministic projection; renderer crates should only own event conversion and rendering.

## Decisions

### 1. Keep action metadata in `ratcore`

**Choice:** Introduce a pure `ratcore::action_registry` module with no Dioxus or ratatui dependencies.

**Rationale:** Consumers can test action discovery, filtering, ordering, enablement, and conflicts without standing up either renderer.

### 2. Treat renderers as projection adapters

**Choice:** Renderer crates convert registry snapshots into local UI models instead of owning action truth.

**Rationale:** A single registry can feed command palettes, leader-key menus, keymaps, menus, toolbars, and shortcut help while preserving each renderer's presentation model.

### 3. Fail closed on conflicts

**Choice:** Registry construction returns diagnostics for duplicate IDs, invalid metadata, and shortcut conflicts.

**Rationale:** Silent conflicts make keyboard-driven applications unreliable. Deterministic diagnostics give applications a safe startup check.

## Risks / Trade-offs

- A shared registry can become too broad if it starts owning renderer behavior. Keep it limited to metadata, deterministic projections, conflict checks, and enablement state.
- Existing crates need temporary compatibility adapters so downstream users can migrate incrementally.
