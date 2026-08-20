# Mobile Pull To Refresh Specification Delta

## Purpose

Adds mobile UI behavior for `PullToRefresh` with renderer-neutral projection logic, thin Meteorite shells, touch-friendly accessibility, and deterministic failure modes.

## Requirements

### Requirement: Projection model
r[mobile_pull_to_refresh.projection_model] The system MUST provide pure renderer-neutral projection helpers for `PullToRefresh` that derive refresh phase, pull distance, configured arm threshold, progress ratio, scroll-at-start eligibility, nested-scroll handoff, refresh-in-flight state, and typed refresh/cancel intents from pure gesture inputs without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Projection reflects mobile state
r[mobile_pull_to_refresh.projection_model.scenario]
- GIVEN a scroll container is at its start edge and the user drags past the configured refresh threshold before release
- WHEN the `PullToRefresh` projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Projection rejects invalid state safely
r[mobile_pull_to_refresh.projection_model.validation]
- GIVEN refresh is disabled, the nested scroller is not at its start edge, a non-primary pointer drags, a refresh is already in flight, or the gesture is canceled before arming
- WHEN the `PullToRefresh` projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Component shell
r[mobile_pull_to_refresh.component_shell] The system SHALL provide a Meteorite shell for `PullToRefresh` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state. Meteorite shall render PullToRefresh around scrollable content with an indicator slot, drag progress, armed/releasing states, and refresh intents while the application owns the async refresh operation.

#### Scenario: Component shell renders and emits intents
r[mobile_pull_to_refresh.component_shell.scenario]
- GIVEN a valid projection for `PullToRefresh` and callbacks supplied by the application shell
- WHEN the user performs the primary mobile interaction
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Component shell fails safely
r[mobile_pull_to_refresh.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the component shell handles render or input
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Showcase evidence
r[mobile_pull_to_refresh.showcase_evidence] The system SHOULD include `met-showcase` coverage for `PullToRefresh` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Showcase demonstrates mobile behavior
r[mobile_pull_to_refresh.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the operator exercises `PullToRefresh` across normal and edge states
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.
