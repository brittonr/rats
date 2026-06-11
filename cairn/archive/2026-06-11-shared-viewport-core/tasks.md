## Phase 1: Core viewport model

- [x] [serial] r[viewport_core.state] Define cursor, scroll offset, visible range, anchor, and selection types in `ratcore::viewport`.
- [x] [serial] r[viewport_core.navigation] Implement deterministic movement, paging, clamping, and scroll anchoring.
- [x] [parallel] r[viewport_core.state.scenario] Add positive tests for empty, single-item, normal, and oversized viewport states.
- [x] [parallel] r[viewport_core.navigation.scenario] Add negative tests for malformed ranges, impossible geometry, and item-count shrinkage.

## Phase 2: Widget adoption

- [x] [serial] r[viewport_core.adapters] Add adapters for list, table, tree, fuzzy, and command-palette style widgets.
- [x] [parallel] r[viewport_core.adapters.scenario] Add positive renderer tests proving stable visible ranges across TUI and Meteorite adapters.
- [x] [parallel] r[viewport_core.navigation.scenario] Add negative adapter tests for disabled movement, stale selection, and zero-sized viewport inputs.

## Phase 3: Migration docs

- [x] [serial] r[viewport_core.adapters] Document compatibility wrappers for existing widget state types.
