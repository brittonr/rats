# Mobile Segmented Control and Filter Chips Specification Delta

## Purpose

Adds mobile UI behavior for `SegmentedControl` and `FilterChips` with renderer-neutral projection logic, thin Meteorite shells, touch-friendly accessibility, and deterministic failure modes.

## Requirements

### Requirement: Projection model
r[mobile_segmented_filter_chips.projection_model] The system MUST provide pure renderer-neutral projection helpers for `SegmentedControl` and `FilterChips` that derive segment/chip items, selected identifiers, disabled reasons, single-select versus multi-select mode, wrap/overflow state, counts/badges, and typed selection intents from immutable option data without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Projection reflects mobile state
r[mobile_segmented_filter_chips.projection_model.scenario]
- GIVEN a segmented control selects one view mode while filter chips toggle multiple active filters with badges and disabled choices
- WHEN the `SegmentedControl` and `FilterChips` projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Projection rejects invalid state safely
r[mobile_segmented_filter_chips.projection_model.validation]
- GIVEN option identifiers are duplicated, a required selection is cleared, a selected identifier is missing, a disabled option is toggled, or the chip row cannot fit without configured overflow behavior
- WHEN the `SegmentedControl` and `FilterChips` projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Component shell
r[mobile_segmented_filter_chips.component_shell] The system SHALL provide a Meteorite shell for `SegmentedControl` and `FilterChips` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state. Meteorite shall render SegmentedControl and FilterChips with touch-sized options, selected/disabled styling, keyboard and pointer activation, wrapping or scrolling behavior, and typed selection changes.

#### Scenario: Component shell renders and emits intents
r[mobile_segmented_filter_chips.component_shell.scenario]
- GIVEN a valid projection for `SegmentedControl` and `FilterChips` and callbacks supplied by the application shell
- WHEN the user performs the primary mobile interaction
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Component shell fails safely
r[mobile_segmented_filter_chips.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the component shell handles render or input
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Showcase evidence
r[mobile_segmented_filter_chips.showcase_evidence] The system SHOULD include `met-showcase` coverage for `SegmentedControl` and `FilterChips` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Showcase demonstrates mobile behavior
r[mobile_segmented_filter_chips.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the operator exercises `SegmentedControl` and `FilterChips` across normal and edge states
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.
