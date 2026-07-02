# Mobile Floating Action Button and Speed Dial Specification Delta

## Purpose

Adds mobile UI behavior for `FloatingActionButton` and `SpeedDial` with renderer-neutral projection logic, thin Meteorite shells, touch-friendly accessibility, and deterministic failure modes.

## Requirements

### Requirement: Projection model
r[mobile_fab_speed_dial.projection_model] The system MUST provide pure renderer-neutral projection helpers for `FloatingActionButton` and `SpeedDial` that derive FAB anchor, safe-area offsets, visibility, disabled state, expanded speed-dial actions, collision avoidance, labels, and typed primary/secondary action intents from pure layout inputs without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Projection reflects mobile state
r[mobile_fab_speed_dial.projection_model.scenario]
- GIVEN a primary create action is anchored above bottom navigation and expands into secondary actions without overlapping the safe area
- WHEN the `FloatingActionButton` and `SpeedDial` projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Projection rejects invalid state safely
r[mobile_fab_speed_dial.projection_model.validation]
- GIVEN the primary action is disabled, secondary action identifiers are duplicated, the expanded state has no visible actions, the anchor is offscreen, or a bottom sheet occupies the requested position
- WHEN the `FloatingActionButton` and `SpeedDial` projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Component shell
r[mobile_fab_speed_dial.component_shell] The system SHALL provide a Meteorite shell for `FloatingActionButton` and `SpeedDial` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state. Meteorite shall render FloatingActionButton and SpeedDial shells with safe placement, accessible labels, expansion/collapse, action slots, and collision-aware positioning driven by projection output.

#### Scenario: Component shell renders and emits intents
r[mobile_fab_speed_dial.component_shell.scenario]
- GIVEN a valid projection for `FloatingActionButton` and `SpeedDial` and callbacks supplied by the application shell
- WHEN the user performs the primary mobile interaction
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Component shell fails safely
r[mobile_fab_speed_dial.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the component shell handles render or input
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Showcase evidence
r[mobile_fab_speed_dial.showcase_evidence] The system SHOULD include `met-showcase` coverage for `FloatingActionButton` and `SpeedDial` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Showcase demonstrates mobile behavior
r[mobile_fab_speed_dial.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the operator exercises `FloatingActionButton` and `SpeedDial` across normal and edge states
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.
