## Context

Focus behavior is application logic, not just rendering. A shared model can tell renderers which element is active, which scopes trap focus, which items are disabled, and what announcement should be surfaced.

## Decisions

### 1. Model focus as a graph of scopes and nodes

**Choice:** Define focus scopes, focusable nodes, order edges, parent/child relationships, disabled/hidden flags, and active node state.

**Rationale:** Simple linear tab order is not enough for menus, dialogs, split panes, roving lists, and composite widgets.

### 2. Emit semantic announcements from model transitions

**Choice:** Focus transitions and action results may emit labels, role descriptions, shortcut hints, and status messages.

**Rationale:** Meteorite can map them to accessible web attributes or live regions, while Subwayrat can map them to status bars or screen-reader-friendly text.

### 3. Keep renderer-specific attributes in adapters

**Choice:** The core owns roles and semantic metadata; adapters generate ARIA attributes, TUI styles, and status text.

**Rationale:** Accessibility semantics are shared, but platform presentation differs.

## Risks / Trade-offs

- Accessibility can become broad. Start with keyboard focus, labels, roles, disabled/hidden semantics, traps, and announcements.
- Existing widgets may expose incompatible focus state. Add adapters incrementally.
