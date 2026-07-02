# Mobile Safe Area and Keyboard Avoidance Specification Delta

## Purpose

Adds mobile UI behavior for `SafeArea` and `KeyboardAvoidingView` with renderer-neutral projection logic, thin Meteorite shells, touch-friendly accessibility, and deterministic failure modes.

## Requirements

### Requirement: Projection model
r[mobile_safe_area.projection_model] The system MUST provide pure renderer-neutral projection helpers for `SafeArea` and `KeyboardAvoidingView` that combine viewport bounds, configured safe-area insets, keyboard occlusion, requested protected edges, and avoidance mode into deterministic content bounds, padding variables, and diagnostics without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Projection reflects mobile state
r[mobile_safe_area.projection_model.scenario]
- GIVEN a mobile viewport has top and bottom safe insets and the virtual keyboard opens while a focused form field remains visible
- WHEN the `SafeArea` and `KeyboardAvoidingView` projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Projection rejects invalid state safely
r[mobile_safe_area.projection_model.validation]
- GIVEN safe-area inputs are negative, inverted, larger than the viewport, disabled for requested edges, or paired with a zero-sized viewport
- WHEN the `SafeArea` and `KeyboardAvoidingView` projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Component shell
r[mobile_safe_area.component_shell] The system SHALL provide a Meteorite shell for `SafeArea` and `KeyboardAvoidingView` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state. Meteorite shall provide SafeArea and KeyboardAvoidingView shells that expose CSS custom properties, apply padding or resize behavior, and keep focused content above keyboard occlusion without mutating caller state.

#### Scenario: Component shell renders and emits intents
r[mobile_safe_area.component_shell.scenario]
- GIVEN a valid projection for `SafeArea` and `KeyboardAvoidingView` and callbacks supplied by the application shell
- WHEN the user performs the primary mobile interaction
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Component shell fails safely
r[mobile_safe_area.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the component shell handles render or input
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Showcase evidence
r[mobile_safe_area.showcase_evidence] The system SHOULD include `met-showcase` coverage for `SafeArea` and `KeyboardAvoidingView` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Showcase demonstrates mobile behavior
r[mobile_safe_area.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the operator exercises `SafeArea` and `KeyboardAvoidingView` across normal and edge states
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.
