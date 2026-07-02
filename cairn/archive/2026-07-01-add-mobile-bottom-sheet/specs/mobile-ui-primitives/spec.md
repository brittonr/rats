# Mobile Bottom Sheet Specification Delta

## Purpose

Adds mobile UI behavior for `BottomSheet` with renderer-neutral projection logic, thin Meteorite shells, touch-friendly accessibility, and deterministic failure modes.

## Requirements

### Requirement: Projection model
r[mobile_bottom_sheet.projection_model] The system MUST provide pure renderer-neutral projection helpers for `BottomSheet` that derive sheet detents, current detent, drag progress, scrim visibility, panel bounds, scroll handoff state, dismissal affordances, and typed drag/dismiss intents from pure geometry and pointer inputs without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Projection reflects mobile state
r[mobile_bottom_sheet.projection_model.scenario]
- GIVEN a modal sheet opens with configured collapsed, intermediate, and expanded detents while the user drags between detents
- WHEN the `BottomSheet` projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Projection rejects invalid state safely
r[mobile_bottom_sheet.projection_model.validation]
- GIVEN detents are unordered, outside the viewport, duplicated, incompatible with content minimums, paired with a stale pointer capture, or applied to a tiny viewport
- WHEN the `BottomSheet` projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Component shell
r[mobile_bottom_sheet.component_shell] The system SHALL provide a Meteorite shell for `BottomSheet` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state. Meteorite shall render modal and persistent bottom sheets with safe-bottom padding, focus containment, drag handles, detent snapping, scrim dismissal, and scroll handoff while delegating state transitions to the projection core.

#### Scenario: Component shell renders and emits intents
r[mobile_bottom_sheet.component_shell.scenario]
- GIVEN a valid projection for `BottomSheet` and callbacks supplied by the application shell
- WHEN the user performs the primary mobile interaction
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Component shell fails safely
r[mobile_bottom_sheet.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the component shell handles render or input
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Showcase evidence
r[mobile_bottom_sheet.showcase_evidence] The system SHOULD include `met-showcase` coverage for `BottomSheet` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Showcase demonstrates mobile behavior
r[mobile_bottom_sheet.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the operator exercises `BottomSheet` across normal and edge states
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.
