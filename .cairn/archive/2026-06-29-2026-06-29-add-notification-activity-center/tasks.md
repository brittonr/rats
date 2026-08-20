## Phase 1: Shared notification/activity model

- [x] [serial] r[notification_activity_center.model] Define renderer-neutral notification, activity, severity, lifecycle, grouping, unread, action, and diagnostic records.
- [x] [parallel] r[notification_activity_center.model.scenario] Add positive and negative tests for empty, unread, dismissed, duplicate ID, malformed action, expired, unsupported, and grouped states.

## Phase 2: Lifecycle reducer and projections

- [x] [serial] r[notification_activity_center.lifecycle_reducer] Implement pure acknowledge, dismiss, clear, group-expand, and action-invoke command handling without clocks or I/O.
- [x] [parallel] r[notification_activity_center.lifecycle_reducer.scenario] Add negative tests proving stale IDs, disabled actions, and unsupported commands fail closed.
- [x] [serial] r[notification_activity_center.surface_projections] Build toast stack, inbox, activity tray, status badge, and action projection view models from shared state.

## Phase 3: Renderer adapters and evidence

- [x] [serial] r[notification_activity_center.renderer_adapters] Add Meteorite and Subwayrat adapters for toast stacks, activity trays, inbox rows, and status rollups.
- [x] [parallel] r[notification_activity_center.renderer_adapters.scenario] Add showcase/replay evidence for normal, empty, unread, dismissed, duplicate, expired, and diagnostic states.
- [x] [serial] [depends:verification] Run focused Ratcore, renderer adapter, replay, and Cairn validation/gates.
