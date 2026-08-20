## Why

Meteorite has toast notifications, and Subwayrat has status/overlay surfaces, but Rats does not have a shared desktop notification/activity center. Applications need a durable place for task progress, failures, background activity, dismissed notifications, and unread counts instead of one-off toasts that disappear without shared semantics.

## What Changes

- Add a renderer-neutral notification and activity model for transient toasts, persistent inbox entries, task/activity rows, unread counts, acknowledgement, dismissal, grouping, and diagnostics.
- Keep event ingestion and persistence application-owned; the shared core validates in-memory notification/activity state and computes projections.
- Add Meteorite and Subwayrat adapters that can render toast stacks, activity trays, notification inboxes, and status rollups from the same model.
- Add positive and negative showcase/replay evidence for empty, unread, dismissed, duplicate, expired, unsupported, and malformed states.

## Impact

- **Files**: new `ratcore` notification/activity modules, Meteorite overlay/status components, Subwayrat status/overlay adapters, docs, showcase/replay fixtures, and Cairn specs under `notification-activity-center`.
- **Testing**: pure model validation tests, projection tests, renderer adapter smoke evidence, replay fixtures, and Cairn validation/gates.
