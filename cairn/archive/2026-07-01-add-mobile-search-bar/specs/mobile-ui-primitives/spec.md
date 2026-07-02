# Mobile Search Bar Specification Delta

## Purpose

Adds mobile UI behavior for `MobileSearchBar` with renderer-neutral projection logic, thin Meteorite shells, touch-friendly accessibility, and deterministic failure modes.

## Requirements

### Requirement: Projection model
r[mobile_search_bar.projection_model] The system MUST provide pure renderer-neutral projection helpers for `MobileSearchBar` that derive query text, normalized query, focus state, clear/cancel visibility, suggestion groups, recent-query rows, keyboard avoidance, stale-result diagnostics, and typed submit/select/cancel intents from pure search state without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Projection reflects mobile state
r[mobile_search_bar.projection_model.scenario]
- GIVEN the user focuses search, types a query, receives suggestions for that query, selects one suggestion, and then cancels back to the previous route
- WHEN the `MobileSearchBar` projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Projection rejects invalid state safely
r[mobile_search_bar.projection_model.validation]
- GIVEN suggestions belong to an older query, result identifiers are duplicated, the query violates configured length or character policy, empty submit is disallowed, or the keyboard covers the suggestion list
- WHEN the `MobileSearchBar` projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Component shell
r[mobile_search_bar.component_shell] The system SHALL provide a Meteorite shell for `MobileSearchBar` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state. Meteorite shall render MobileSearchBar with focused/collapsed states, clear and cancel actions, suggestion/recent slots, keyboard-aware overlay placement, and typed query/selection intents without owning search storage.

#### Scenario: Component shell renders and emits intents
r[mobile_search_bar.component_shell.scenario]
- GIVEN a valid projection for `MobileSearchBar` and callbacks supplied by the application shell
- WHEN the user performs the primary mobile interaction
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Component shell fails safely
r[mobile_search_bar.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the component shell handles render or input
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Showcase evidence
r[mobile_search_bar.showcase_evidence] The system SHOULD include `met-showcase` coverage for `MobileSearchBar` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Showcase demonstrates mobile behavior
r[mobile_search_bar.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the operator exercises `MobileSearchBar` across normal and edge states
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.
