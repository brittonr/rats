## Phase 1: Pointer event and hit-map core

- [x] [serial] r[pointer_input_routing.pointer_event_model] Define shared pointer event, coordinate, button, modifier, phase, source, and diagnostic types.
- [x] [serial] r[pointer_input_routing.hit_maps] Define immutable hit regions with target IDs, z-order, enabled state, visibility, capture/pass-through policy, and action metadata.
- [x] [parallel] r[pointer_input_routing.hit_maps.scenario] Add positive and negative tests for overlapping regions, hidden regions, disabled regions, stale targets, and empty hit maps.

## Phase 2: Routing and adapters

- [x] [serial] r[pointer_input_routing.route_selection] Implement pure route selection from pointer events and hit maps.
- [x] [parallel] r[pointer_input_routing.route_selection.scenario] Add routing tests for modal capture, transparent pass-through, disabled no-op, and unsupported pointer kinds.
- [x] [serial] r[pointer_input_routing.renderer_adapters] Add Meteorite and Subwayrat event adapters that normalize platform events without mutating shared state.

## Phase 3: Replay and evidence

- [x] [parallel] r[pointer_input_routing.renderer_adapters.scenario] Add interaction replay fixtures for menu, toolbar, window frame, overlay, and splitter pointer routes.
- [x] [serial] [depends:verification] Run focused Ratcore checks, renderer adapter checks, replay validation, and Cairn validation/gates.
