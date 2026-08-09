# Headless Component Contracts Specification Delta

## Purpose

Defines one renderer-neutral date-picker interaction model for Subwayrat and Meteorite calendar components.

## ADDED Requirements

### Requirement: Date-picker behavior inventory

r[date_picker_model.inventory] The system MUST inventory selected date, active date, displayed month, today, week start, navigation, external synchronization, focus, projection, callbacks, and renderer ownership before migration.

#### Scenario: Calendar scope remains bounded

r[date_picker_model.inventory.scenario]
- GIVEN date picker, time input, date range, recurrence, locale, and timezone features are related
- WHEN the inventory defines the pilot
- THEN it MUST limit the migration to calendar date-picker interaction and keep the other features outside the shared claim.

### Requirement: Explicit date-picker model

r[date_picker_model.model] The shared model MUST use `CalDate` for active, selected, displayed, today, and bounded date facts with explicit week-start, generation, selection ownership, and repair policy.

#### Scenario: Invalid temporal facts preserve state

r[date_picker_model.model.scenario]
- GIVEN bounds are reversed, a date is invalid or out of range, or an update generation is stale
- WHEN the model processes the facts
- THEN it MUST preserve the last accepted state and return deterministic diagnostics without reading host time or locale data.

### Requirement: Pure date-picker reducer

r[date_picker_model.reducer] The reducer MUST process renderer-neutral day, week, month, focus, activation, selection-commit, confirm, cancel, external-value, and policy messages through accepted or preserved transitions with typed intents and diagnostics.

#### Scenario: Navigation does not silently select

r[date_picker_model.reducer.scenario]
- GIVEN active date and caller-controlled selected date differ
- WHEN navigation changes the active date or displayed month
- THEN selected date MUST remain unchanged until activation proposes a date and the caller commits that proposal.

### Requirement: Explicit date-picker policy

r[date_picker_model.policy] The system MUST document selection authority, day and week movement, short-month clamping, bounds, external replacement, display synchronization, confirmation, and cancellation policy before adapters migrate.

#### Scenario: Renderer differences are explicit

r[date_picker_model.policy.scenario]
- GIVEN browser and terminal components differ in selection or display behavior
- WHEN shared policy is selected
- THEN tests and evidence MUST name each compatibility, callback-order, keyboard, accessibility, or visible change.

### Requirement: Date-picker projection and semantics

r[date_picker_model.projection] The shared projection MUST derive month label facts, weekday headers, grid slots, date cells, positions, today, selected, active, disabled, actions, focus facts, and semantic-tree output.

#### Scenario: Calendar views use one grid computation

r[date_picker_model.projection.scenario]
- GIVEN an accepted date-picker model
- WHEN terminal, browser, and semantic adapters build output
- THEN they MUST consume the same date cells, order, active and selected facts, disabled state, and actions without another calendar policy.

### Requirement: Date-picker renderer adapters

r[date_picker_model.adapters] Subwayrat and Meteorite calendar adapters MUST normalize physical input into shared messages and translate projections and intents into local focus, layout, drawing, markup, and callbacks.

#### Scenario: Renderers share calendar behavior

r[date_picker_model.adapters.scenario]
- GIVEN equivalent accepted state and semantic input
- WHEN both adapters process the sequence
- THEN state, intents, calendar projection, semantics, and diagnostics MUST agree while event objects, geometry, focus APIs, and presentation remain local.

### Requirement: Controlled date-picker component boundary

r[date_picker_model.component_boundary] Meteorite MUST preserve controlled value and callback ownership, and Subwayrat MUST preserve documented local compatibility through explicit proposal and commit adaptation.

#### Scenario: Callback order follows accepted transition order

r[date_picker_model.component_boundary.scenario]
- GIVEN activation proposes an eligible date
- WHEN an adapter reports and commits the value
- THEN reducer acceptance MUST occur before callback execution, and rejected dates MUST produce no callback or selected-state mutation.

### Requirement: Date-picker framework and authority boundary

r[date_picker_model.boundary] Shared date-picker logic MUST remain pure and MUST NOT own clocks, locale or timezone discovery, renderer types, callbacks, executors, persistence, I/O, scheduling, or application authorization.

#### Scenario: Date intent is not an application command

r[date_picker_model.boundary.scenario]
- GIVEN the reducer returns a selected or confirmed date intent
- WHEN an application receives the intent
- THEN the application MUST attach current authority before any effect, and Ratcore MUST NOT schedule or execute that effect.

### Requirement: Date-picker model verification

r[date_picker_model.verification] The pilot MUST publish inventory, policy, model, reducer, projection, semantics, adapter, component-boundary, negative-state, focused package, lint, and dependency evidence.

#### Scenario: Calendar arithmetic alone is insufficient

r[date_picker_model.verification.scenario]
- GIVEN shared `CalDate` arithmetic passes
- WHEN date-picker completion is evaluated
- THEN the pilot MUST remain incomplete without transition, selection-authority, adapter, semantic, and negative-state evidence.
