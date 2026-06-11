## Context

The current `rat-chrome` crate documents overlay frame intent and migration targets, but broader chrome primitives are still only captured in legacy OpenSpec material. This Cairn package makes the native lifecycle source for completing that crate.

## Decisions

### 1. Split models from renderers

**Choice:** Put navigation, focus, truncation, placement, and split calculations in pure functions and small state structs; keep ratatui `Widget`/`StatefulWidget` rendering as a thin shell.

**Rationale:** Chrome behavior has many boundary cases and should be testable without terminal buffers unless the test is specifically about rendering.

### 2. Share menu item shape across menus

**Choice:** Use a shared menu item model for menu bars and context menus, including separators, disabled items, submenus, accelerators, and activation IDs.

**Rationale:** Context menus and menu bars are the same interaction model with different anchors.

### 3. Return layout regions explicitly

**Choice:** Composite chrome renderers return content or child regions when caller-owned body widgets need to render inside them.

**Rationale:** `rat-chrome` should compose around arbitrary application content instead of owning the whole app frame.

## Risks / Trade-offs

- Full mouse hit-testing can expand scope. Keep initial support focused on deterministic geometry and keyboard-driven model transitions.
- Existing popup implementations in other crates should migrate incrementally after primitives are stable.
