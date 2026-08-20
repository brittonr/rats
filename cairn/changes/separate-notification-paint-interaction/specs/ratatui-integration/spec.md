# Ratatui Integration Specification Delta

## Purpose

Defines a paint-only notification widget and a separate typed interaction adapter as a bounded Ratatui pilot.

## ADDED Requirements

### Requirement: Paint-only notification widget

r[ratatui_integration.notification_paint_widget] Subwayrat SHALL provide a notification-stack widget that renders immutable shared projection, explicit theme, viewport, and renderer options through `Widget` for a reusable reference.

#### Scenario: Reference rendering is repeatable

r[ratatui_integration.notification_paint_widget.scenario]
- GIVEN one immutable notification projection and one widget reference
- WHEN multiple buffers render it
- THEN output MUST be deterministic and rendering MUST NOT change notification, focus, timer, application, or renderer state.

### Requirement: Notification paint and interaction boundary

r[ratatui_integration.notification_interaction_boundary] Dismissal, action invocation, time observation, scheduling, focus, and effects MUST remain in typed adapters or application shells outside the paint widget.

#### Scenario: Paint cannot execute an action

r[ratatui_integration.notification_interaction_boundary.scenario]
- GIVEN a toast has dismiss and action targets
- WHEN the widget renders it
- THEN it MUST expose paint only, while hit-tested input MUST become a typed command for current application validation.

### Requirement: Renderer-owned notification layout

r[ratatui_integration.notification_layout] Subwayrat MUST own terminal-cell stacking, width, wrapping, clipping, borders, and styles while consuming shared semantic notification facts.

#### Scenario: Narrow stack remains bounded

r[ratatui_integration.notification_layout.scenario]
- GIVEN multiple Unicode notifications and a zero, narrow, or short viewport
- WHEN the stack renders
- THEN all rectangles and wrapped rows MUST remain bounded without panic, grapheme splitting, or mutation of shared state.

### Requirement: Notification render compatibility

r[ratatui_integration.notification_compatibility] Existing Subwayrat notification constructors and render methods MUST delegate through documented compatibility wrappers until removal has a separate migration.

#### Scenario: Compatibility wrapper matches direct widget output

r[ratatui_integration.notification_compatibility.scenario]
- GIVEN equivalent legacy and shared projection inputs
- WHEN both render paths draw the same viewport and theme
- THEN their buffers MUST match except for documented stack or Unicode corrections.

### Requirement: Public notification consumer fixture

r[ratatui_integration.notification_consumer] A non-publishable consumer MUST compile the paint widget and deadline projection through public APIs without private imports or copied source.

#### Scenario: Consumer proves public composition

r[ratatui_integration.notification_consumer.scenario]
- GIVEN an external-style Cargo package with Ratcore, `rat-widgets`, and Ratatui dependencies
- WHEN it compiles a repeated reference render and typed dismissal flow
- THEN compilation MUST succeed without a component runtime, terminal backend feature, or source synchronization script.

### Requirement: Notification paint source adoption and verification

r[ratatui_integration.notification_paint_verification] The change MUST record source adoption and provide deadline, render, mutation, Unicode, compatibility, consumer, adapter, dependency, and focused-package evidence.

#### Scenario: Paint snapshots do not prove lifecycle ownership

r[ratatui_integration.notification_paint_verification.scenario]
- GIVEN all Ratatui buffers match expected output
- WHEN completion is evaluated
- THEN typed command, deadline, no-clock, no-callback, and shared-identity boundary checks MUST also pass.
