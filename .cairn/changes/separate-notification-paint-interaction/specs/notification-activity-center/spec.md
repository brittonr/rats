# Notification Activity Center Specification Delta

## Purpose

Defines a pure next-expiry projection and preserves one shared notification source for renderer paint adapters.

## ADDED Requirements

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
