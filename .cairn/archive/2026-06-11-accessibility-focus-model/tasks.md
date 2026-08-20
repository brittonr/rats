## Phase 1: Focus core

- [x] [serial] r[focus_accessibility.graph] Define focus scopes, nodes, order edges, roles, labels, disabled/hidden flags, and active focus state.
- [x] [serial] r[focus_accessibility.traversal] Implement pure traversal, roving focus, modal traps, and focus restoration.
- [x] [parallel] r[focus_accessibility.graph.scenario] Add positive tests for nested scopes, ordered traversal, roles, labels, and active focus.
- [x] [parallel] r[focus_accessibility.traversal.scenario] Add negative tests for missing labels, hidden active nodes, disabled controls, and broken focus restoration.

## Phase 2: Renderer adapters

- [x] [serial] r[focus_accessibility.adapters] Add Meteorite ARIA/live-region adapters and Subwayrat focus/status announcement adapters.
- [x] [parallel] r[focus_accessibility.adapters.scenario] Add positive adapter tests for dialog traps, menu roving focus, list navigation, and shortcut help.
- [x] [parallel] r[focus_accessibility.traversal.scenario] Add negative adapter tests for focus escaping modals and activating disabled controls.

## Phase 3: Widget adoption

- [x] [serial] r[focus_accessibility.integration] Integrate focus metadata into command palette, leader key, chrome menus, dialogs, tables, trees, and forms.
