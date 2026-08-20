## Phase 1: Drag and resize core

- [x] [serial] r[docking_layout.drag_resize_session_model] Define pure drag and resize session state for splitters, panel frames, tabs, dock targets, and floating panels.
- [x] [parallel] r[docking_layout.drag_resize_session_model.scenario] Add positive and negative tests for start, update, commit, cancel, stale target, unsupported phase, and disabled affordance cases.

## Phase 2: Preview and docking integration

- [x] [serial] r[docking_layout.drag_resize_preview] Compute declarative ghost, drop-zone, resize-preview, allowed-state, and diagnostic metadata from explicit hit-map and geometry inputs.
- [x] [serial] r[docking_layout.drag_resize_commit] Convert accepted drag/resize commits into shared docking intents and reject invalid commits without mutating layout.
- [x] [parallel] r[docking_layout.drag_resize_commit.scenario] Add tests for accepted splitter resize, rejected impossible resize, accepted tab reorder, rejected stale panel, and canceled drag.

## Phase 3: Renderer adapters and evidence

- [x] [serial] r[docking_layout.drag_resize_renderer_adapters] Add Meteorite and Subwayrat adapters that wire route outcomes into drag/resize sessions and render declarative preview metadata.
- [x] [parallel] r[docking_layout.drag_resize_renderer_adapters.scenario] Add showcase/replay evidence for valid and invalid drag/resize flows.
- [x] [serial] [depends:pointer_input_routing.route_selection] Verify pointer-routing integration once the shared router exists.
- [x] [serial] [depends:verification] Run focused Ratcore, renderer adapter, replay, and Cairn validation/gates.
