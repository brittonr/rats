# Mobile Swipeable List Item Specification Delta

## Purpose

Adds mobile UI behavior for `SwipeableListItem` / `SwipeActions` with renderer-neutral projection logic, thin Meteorite shells, touch-friendly accessibility, and deterministic failure modes.

## Requirements

### Requirement: Projection model
r[mobile_swipeable_list_item.projection_model] The system MUST provide pure renderer-neutral projection helpers for `SwipeableListItem` / `SwipeActions` that derive swipe phase, active pointer, travel distance, revealed side, action reveal widths, commit threshold state, cancel state, and typed action intents from pointer events and row configuration without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Projection reflects mobile state
r[mobile_swipeable_list_item.projection_model.scenario]
- GIVEN a list row has leading and trailing actions and the user swipes far enough to reveal then commit one trailing action
- WHEN the `SwipeableListItem` / `SwipeActions` projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Projection rejects invalid state safely
r[mobile_swipeable_list_item.projection_model.validation]
- GIVEN the row is disabled, pointer capture is stale, the swipe reverses direction without actions on that side, travel exceeds configured bounds, or an action disappears before commit
- WHEN the `SwipeableListItem` / `SwipeActions` projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Component shell
r[mobile_swipeable_list_item.component_shell] The system SHALL provide a Meteorite shell for `SwipeableListItem` / `SwipeActions` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state. Meteorite shall render SwipeableListItem with leading/trailing action slots, drag reveal, snap-back, commit animation state, and deterministic intents while keeping mutation decisions in the caller.

#### Scenario: Component shell renders and emits intents
r[mobile_swipeable_list_item.component_shell.scenario]
- GIVEN a valid projection for `SwipeableListItem` / `SwipeActions` and callbacks supplied by the application shell
- WHEN the user performs the primary mobile interaction
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Component shell fails safely
r[mobile_swipeable_list_item.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the component shell handles render or input
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Showcase evidence
r[mobile_swipeable_list_item.showcase_evidence] The system SHOULD include `met-showcase` coverage for `SwipeableListItem` / `SwipeActions` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Showcase demonstrates mobile behavior
r[mobile_swipeable_list_item.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the operator exercises `SwipeableListItem` / `SwipeActions` across normal and edge states
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.
