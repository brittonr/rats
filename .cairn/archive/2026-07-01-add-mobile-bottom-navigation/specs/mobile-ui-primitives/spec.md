# Mobile Bottom Navigation Specification Delta

## Purpose

Adds mobile UI behavior for `BottomNavigation` / `MobileTabBar` with renderer-neutral projection logic, thin Meteorite shells, touch-friendly accessibility, and deterministic failure modes.

## Requirements

### Requirement: Projection model
r[mobile_bottom_navigation.projection_model] The system MUST provide pure renderer-neutral projection helpers for `BottomNavigation` / `MobileTabBar` that derive visible nav items, selected route, labels, icons, badges, safe-bottom inset, overflow diagnostics, and route-change intents from an immutable route model without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Projection reflects mobile state
r[mobile_bottom_navigation.projection_model.scenario]
- GIVEN a route set includes visible tabs with icons, labels, notification badges, a selected route, and a bottom safe-area inset
- WHEN the `BottomNavigation` / `MobileTabBar` projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Projection rejects invalid state safely
r[mobile_bottom_navigation.projection_model.validation]
- GIVEN the route set is empty, route identifiers are duplicated, the selected route is missing, a hidden route is selected, or a label cannot fit the available width
- WHEN the `BottomNavigation` / `MobileTabBar` projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Component shell
r[mobile_bottom_navigation.component_shell] The system SHALL provide a Meteorite shell for `BottomNavigation` / `MobileTabBar` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state. Meteorite shall render a bottom navigation bar that applies safe-bottom padding, highlights the active route, emits route-change intents, and degrades deterministically when item data is invalid or too dense.

#### Scenario: Component shell renders and emits intents
r[mobile_bottom_navigation.component_shell.scenario]
- GIVEN a valid projection for `BottomNavigation` / `MobileTabBar` and callbacks supplied by the application shell
- WHEN the user performs the primary mobile interaction
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Component shell fails safely
r[mobile_bottom_navigation.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the component shell handles render or input
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Showcase evidence
r[mobile_bottom_navigation.showcase_evidence] The system SHOULD include `met-showcase` coverage for `BottomNavigation` / `MobileTabBar` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Showcase demonstrates mobile behavior
r[mobile_bottom_navigation.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the operator exercises `BottomNavigation` / `MobileTabBar` across normal and edge states
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.
