# Notification Activity Center Specification

## Purpose

Defines the `notification-activity-center` capability for shared desktop notifications, persistent activity history, and status rollups.

## Requirements

### Requirement: Notification and activity model
r[notification_activity_center.model] The system MUST provide a renderer-neutral notification and activity model with stable IDs, severity, title, body, source, lifecycle state, unread state, grouping key, caller-supplied timestamps, actions, expiry metadata, and deterministic diagnostics without reading clocks, files, processes, or browser APIs.

#### Scenario: Malformed notification remains diagnostic
r[notification_activity_center.model.scenario]
- GIVEN supplied notification records contain duplicate IDs, empty required titles, invalid actions, expired entries, unsupported severity, or malformed grouping metadata
- WHEN the model is validated
- THEN it returns deterministic diagnostics and a safe projection that does not silently drop unrelated valid entries.

### Requirement: Notification lifecycle reducer
r[notification_activity_center.lifecycle_reducer] The system MUST apply acknowledge, dismiss, clear, group-expand, and action-invoke commands as pure deterministic transforms over supplied notification/activity state.

#### Scenario: Stale notification command fails closed
r[notification_activity_center.lifecycle_reducer.scenario]
- GIVEN a lifecycle command targets a notification ID that is absent, stale, already dismissed, or disabled
- WHEN the reducer evaluates the command
- THEN it reports a deterministic diagnostic and preserves the previous accepted notification state.

### Requirement: Notification surface projections
r[notification_activity_center.surface_projections] The system SHALL project the shared model into toast stack items, persistent inbox rows, activity tray summaries, status bar badges, unread counts, and action targets without duplicating notification state per surface.

#### Scenario: One alert appears across surfaces
r[notification_activity_center.surface_projections.scenario]
- GIVEN an unread warning notification has a toast presentation, inbox row, activity source, and action target
- WHEN surface projections are built
- THEN the toast, inbox, activity tray, status badge, unread count, and action target all reference the same notification ID and lifecycle state.

### Requirement: Notification renderer adapters
r[notification_activity_center.renderer_adapters] The system SHOULD provide Meteorite and Subwayrat adapters that render toast stacks, activity trays, notification inboxes, status badges, and lifecycle actions from shared projections.

#### Scenario: Renderers preserve notification lifecycle semantics
r[notification_activity_center.renderer_adapters.scenario]
- GIVEN equivalent shared notification projections are rendered by Meteorite and Subwayrat
- WHEN a notification is acknowledged, dismissed, grouped, or acted on
- THEN both renderers emit equivalent typed commands and display equivalent lifecycle, unread, action, and diagnostic state while styling locally.

### Requirement: Notification expiry deadline projection

r[notification_activity_center.next_deadline] The system SHALL project the earliest future expiry from accepted active notification state and explicit caller-supplied time without reading a clock or starting a timer.

#### Scenario: Only future visible expiry schedules work

r[notification_activity_center.next_deadline.scenario]
- GIVEN empty, persistent, dismissed, expired, and future-expiring notifications
- WHEN `next_notification_deadline` is projected
- THEN it MUST return the earliest future visible expiry or `None` without mutating or pruning state.

### Requirement: One notification semantic source

r[notification_activity_center.paint_source] Renderer paint adapters MUST consume notification surface projections keyed by `NotificationId` and MUST NOT create a second authoritative lifecycle model.

#### Scenario: Paint state cannot diverge from inbox state

r[notification_activity_center.paint_source.scenario]
- GIVEN one notification appears in toast, inbox, activity, and status projections
- WHEN a renderer builds paint input
- THEN the paint input MUST retain the shared identity and lifecycle facts without allocating a renderer-owned replacement identity.

### Requirement: Toast live status nodes

r[notification_activity_center.toast_status_nodes] The system SHALL project every visible toast as one `SemanticRole::Status` node over a stable notification status surface. The node name and announcement message SHALL be the supplied toast title, or a non-empty severity label when the title is blank. `Error` severity SHALL select assertive politeness; every other severity SHALL select polite politeness. The projection SHALL read accepted toast items only and SHALL NOT read a clock, focus handle, or renderer state.

#### Scenario: Visible toasts project matching announcements

r[notification_activity_center.toast_status_nodes.scenario]
- GIVEN accepted notification state with one error toast and one success toast
- WHEN the state projects status nodes at a supplied timeline instant
- THEN each visible toast MUST have one status node
- AND the error announcement MUST be assertive while the success announcement MUST be polite
- AND the Meteorite adapter MUST publish `role="status"` with polite live behavior for non-errors and `role="alert"` with assertive live behavior for errors
- AND a caller-supplied focused-control rect MUST move the terminal toast stack below that rect
