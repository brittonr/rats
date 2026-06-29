## Phase 1: Shell model

- [x] [serial] r[docking_layout.window_panel_shell_model] Define renderer-neutral window/panel shell records for frame state, titles, active state, z-order, controls, client slots, and diagnostics.
- [x] [parallel] r[docking_layout.window_panel_shell_model.scenario] Add positive and negative tests for duplicate panel IDs, stale focus, empty titles, invalid controls, and hidden panels.

## Phase 2: Geometry and adapters

- [x] [serial] r[docking_layout.window_panel_shell_geometry] Implement pure frame geometry for header, body, client region, controls, borders, and constrained fallback layouts.
- [x] [parallel] r[docking_layout.window_panel_shell_geometry.scenario] Add geometry tests for tiny, narrow, oversized, and control-overflow cases.
- [x] [serial] r[docking_layout.window_panel_shell_adapters] Add Meteorite and Subwayrat adapters that render shells around caller-owned panel content.

## Phase 3: Evidence

- [x] [parallel] r[docking_layout.window_panel_shell_adapters.scenario] Add showcase coverage for active/inactive panels, floating windows, disabled controls, and invalid shell diagnostics.
- [x] [serial] [depends:verification] Run focused Ratcore, Meteorite/Subwayrat adapter checks, and Cairn validation/gates.
