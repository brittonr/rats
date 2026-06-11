## Phase 1: Core model

- [x] [serial] r[action_registry.descriptors] Define `ratcore::action_registry` descriptor, shortcut, category, source, and enablement types.
- [x] [serial] r[action_registry.conflicts] Implement deterministic registry validation for duplicate IDs, invalid descriptors, and shortcut conflicts.
- [x] [parallel] r[action_registry.descriptors.scenario] Add positive core tests for valid action descriptors and registry snapshots.
- [x] [parallel] r[action_registry.conflicts.scenario] Add negative core tests for duplicate IDs, malformed descriptors, and conflicting shortcuts.

## Phase 2: Renderer projections

- [x] [serial] r[action_registry.projections] Add projection helpers for keymaps, leader-key menus, command palettes, menus, toolbars, and shortcut help.
- [x] [parallel] r[action_registry.projections.scenario] Add positive adapter tests proving stable ordering and metadata preservation.
- [x] [parallel] r[action_registry.conflicts.scenario] Add negative adapter tests proving disabled or conflicting actions do not become active bindings.

## Phase 3: Showcase and docs

- [x] [serial] r[action_registry.projections] Add shared examples that feed at least one TUI and one Meteorite command surface from the same registry.
- [x] [serial] r[action_registry.descriptors] Document migration guidance for existing direct command descriptors.
