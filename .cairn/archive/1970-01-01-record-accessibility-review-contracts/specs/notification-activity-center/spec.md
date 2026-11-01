# Notification Activity Center Specification Delta

## ADDED Requirements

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
