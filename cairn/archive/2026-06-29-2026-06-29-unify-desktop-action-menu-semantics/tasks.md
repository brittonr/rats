## Phase 1: Shared menu schema

- [x] [serial] r[action_registry.desktop_menu_schema] Extend action/menu projection data with hierarchy, separators, accelerators, mnemonics, checked/radio state, and disabled diagnostics.
- [x] [parallel] r[action_registry.desktop_menu_schema.scenario] Add positive and negative tests for nested menus, empty labels, duplicate IDs, separators, checked items, and radio groups.

## Phase 2: Validation and focus semantics

- [x] [serial] r[action_registry.desktop_menu_validation] Add deterministic diagnostics for malformed hierarchy, duplicate mnemonics, invalid checked/radio groups, and shortcut conflicts.
- [x] [serial] r[action_registry.desktop_menu_focus_projection] Project menu entries into shared focus/accessibility metadata for active, disabled, shortcut, and role state.
- [x] [parallel] r[action_registry.desktop_menu_validation.scenario] Add negative tests proving invalid menu structures fail closed before renderer projection.

## Phase 3: Renderer projections and evidence

- [x] [serial] r[action_registry.desktop_menu_renderer_projection] Add Meteorite and Subwayrat projections for menu bars, context menus, toolbars, and shortcut help.
- [x] [parallel] r[action_registry.desktop_menu_renderer_projection.scenario] Add showcase/replay evidence for enabled, disabled, nested, checked, radio, separator, and conflict states.
- [x] [serial] [depends:verification] Run focused Ratcore, renderer adapter, replay, and Cairn validation/gates.
