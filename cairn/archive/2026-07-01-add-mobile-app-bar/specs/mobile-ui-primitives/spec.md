# Mobile App Bar Specification Delta

## Purpose

Adds mobile UI behavior for `MobileAppBar` / `TopAppBar` with renderer-neutral projection logic, thin Meteorite shells, touch-friendly accessibility, and deterministic failure modes.

## Requirements

### Requirement: Projection model
r[mobile_app_bar.projection_model] The system MUST provide pure renderer-neutral projection helpers for `MobileAppBar` / `TopAppBar` that derive title/subtitle labels, navigation slot, trailing action slots, overflow actions, optional search state, safe-top inset, and typed navigation/action intents from pure input data without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Projection reflects mobile state
r[mobile_app_bar.projection_model.scenario]
- GIVEN a route supplies a back affordance, title, subtitle, primary action, secondary actions, and safe-area inset
- WHEN the `MobileAppBar` / `TopAppBar` projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Projection rejects invalid state safely
r[mobile_app_bar.projection_model.validation]
- GIVEN the title is missing, action identifiers are duplicated, the active route cannot go back, the viewport is too narrow, or an action is disabled
- WHEN the `MobileAppBar` / `TopAppBar` projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Component shell
r[mobile_app_bar.component_shell] The system SHALL provide a Meteorite shell for `MobileAppBar` / `TopAppBar` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state. Meteorite shall render a safe-area-aware MobileAppBar with leading navigation, title text, trailing actions, optional search affordance, overflow behavior, and accessible touch targets wired only through emitted intents.

#### Scenario: Component shell renders and emits intents
r[mobile_app_bar.component_shell.scenario]
- GIVEN a valid projection for `MobileAppBar` / `TopAppBar` and callbacks supplied by the application shell
- WHEN the user performs the primary mobile interaction
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Component shell fails safely
r[mobile_app_bar.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the component shell handles render or input
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Showcase evidence
r[mobile_app_bar.showcase_evidence] The system SHOULD include `met-showcase` coverage for `MobileAppBar` / `TopAppBar` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Showcase demonstrates mobile behavior
r[mobile_app_bar.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the operator exercises `MobileAppBar` / `TopAppBar` across normal and edge states
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.
