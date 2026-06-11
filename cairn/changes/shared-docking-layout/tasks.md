## Phase 1: Core layout engine

- [ ] [serial] r[docking_layout.model] Define panel IDs, split nodes, tab groups, floating panels, focus state, and geometry constraints.
- [ ] [serial] r[docking_layout.operations] Implement pure split, dock, undock, tab, reorder, focus, resize, and restore operations.
- [ ] [parallel] r[docking_layout.model.scenario] Add positive fixtures for split trees, tab groups, floating panels, and focused panels.
- [ ] [parallel] r[docking_layout.operations.scenario] Add negative fixtures for unknown IDs, impossible drops, cyclic trees, and conflicting constraints.

## Phase 2: Persistence and adapters

- [ ] [serial] r[docking_layout.persistence] Add versioned persistence and validation for layout snapshots.
- [ ] [serial] r[docking_layout.adapters] Add adapters for `met-docking`, Subwayrat split/chrome surfaces, and `rat-scrolltile` where feasible.
- [ ] [parallel] r[docking_layout.persistence.scenario] Add positive and negative persistence fixtures.
- [ ] [parallel] r[docking_layout.adapters.scenario] Add adapter tests proving equivalent logical layout results.

## Phase 3: Showcase

- [ ] [serial] r[docking_layout.adapters] Add TUI and web showcase examples for restoring, splitting, tabbing, and floating panels.
