## Context

Current action descriptors are a good source of command identity, labels, shortcuts, categories, and enablement. Desktop menus add structural requirements that should not be reinvented per renderer: hierarchy, separators, accelerators, mnemonics, check/radio item state, and focus/activation eligibility.

## Decisions

### 1. Keep action identity canonical

**Choice:** Menu entries reference action IDs and optional menu-specific presentation metadata rather than creating a second command registry.

**Rationale:** Menus should stay consistent with command palettes, keymaps, toolbars, and shortcut help.

### 2. Represent menu hierarchy as pure data

**Choice:** Model menu bars, submenus, context menus, separators, groups, checked items, and radio groups as renderer-neutral projections.

**Rationale:** Projection validation can fail before renderer code builds DOM or terminal rows.

### 3. Validate desktop-specific conflicts

**Choice:** Add diagnostics for duplicate menu IDs, malformed parent/child relationships, duplicate mnemonics within a menu scope, radio groups without a selected enabled item, and checked-state actions that cannot run.

**Rationale:** Menu bugs are often silent. Deterministic diagnostics keep disabled/conflicting states visible.

### 4. Reuse focus accessibility for navigation semantics

**Choice:** Menu projection should expose focus roles, labels, disabled state, active item, and shortcut metadata for the shared focus model.

**Rationale:** Keyboard menu navigation and accessibility semantics should not diverge from other composite widgets.

## Risks / Trade-offs

- Native browser menu behavior is not available for custom Dioxus menus. Meteorite components must implement accessible custom menus carefully.
- Terminal menu conventions differ from desktop web. Keep shared requirements semantic and let each renderer style locally.
- Mnemonics and accelerators can collide with existing shortcuts. Treat conflicts as validation diagnostics rather than renderer best effort.
