# Mobile Action Sheet Specification Delta

## Purpose

Adds mobile UI behavior for `ActionSheet` with renderer-neutral projection logic, thin Meteorite shells, touch-friendly accessibility, and deterministic failure modes.

## Requirements

### Requirement: Projection model
r[mobile_action_sheet.projection_model] The system MUST provide pure renderer-neutral projection helpers for `ActionSheet` that derive grouped actions, action roles, disabled reasons, destructive/cancel ordering, preferred focus, safe-bottom inset, and typed selection/cancel intents from immutable action data without reading DOM state, browser globals, clocks, or mutating application data.

#### Scenario: Projection reflects mobile state
r[mobile_action_sheet.projection_model.scenario]
- GIVEN an action sheet opens with grouped normal actions, one destructive action, disabled actions with reasons, and a cancel affordance
- WHEN the `ActionSheet` projection is computed
- THEN it returns deterministic display state, layout data, accessibility metadata, and typed intents without requiring a Dioxus runtime.

#### Scenario: Projection rejects invalid state safely
r[mobile_action_sheet.projection_model.validation]
- GIVEN action identifiers are duplicated, every action is disabled, a required cancel action is missing, a destructive action lacks explicit role metadata, or a selected action is no longer present
- WHEN the `ActionSheet` projection is computed
- THEN it returns a deterministic diagnostic, hidden affordance, clamp, or no-op intent and leaves accepted application state unchanged.

### Requirement: Component shell
r[mobile_action_sheet.component_shell] The system SHALL provide a Meteorite shell for `ActionSheet` that renders projection output, uses theme tokens and CSS custom properties, preserves accessibility semantics, and emits typed intents rather than directly mutating application state. Meteorite shall render an ActionSheet as a bottom-presented overlay with grouped rows, role styling, cancel/dismiss behavior, accessible labels, and typed action intents without directly mutating application state.

#### Scenario: Component shell renders and emits intents
r[mobile_action_sheet.component_shell.scenario]
- GIVEN a valid projection for `ActionSheet` and callbacks supplied by the application shell
- WHEN the user performs the primary mobile interaction
- THEN the component renders the expected visual state, exposes accessible labels and roles, and emits the expected typed intent to the caller.

#### Scenario: Component shell fails safely
r[mobile_action_sheet.component_shell.validation]
- GIVEN disabled state, stale interaction data, malformed props, unsupported platform input, or a viewport too small for the requested layout
- WHEN the component shell handles render or input
- THEN it renders a safe fallback or diagnostic, suppresses unsupported intents, and does not panic or mutate caller-owned state.

### Requirement: Showcase evidence
r[mobile_action_sheet.showcase_evidence] The system SHOULD include `met-showcase` coverage for `ActionSheet` demonstrating ready, active, disabled, invalid, tiny-viewport, and accessibility states using the same projection data as tests.

#### Scenario: Showcase demonstrates mobile behavior
r[mobile_action_sheet.showcase_evidence.scenario]
- GIVEN the Meteorite showcase opens the mobile UI section
- WHEN the operator exercises `ActionSheet` across normal and edge states
- THEN the showcase visibly demonstrates the mobile behavior, emitted intents, and safe diagnostics with enough evidence for future renderer comparisons.
