# Headless Component Contracts Specification Delta

## Purpose

Defines a bounded shared listbox model for Meteorite searchable select and one Subwayrat select-list path.

## ADDED Requirements

### Requirement: Listbox behavior inventory

r[listbox_model.inventory] The system MUST inventory listbox identity, catalog, query, open state, active state, selected-state authority, focus, blur, activation, overlay, replacement, semantics, and adapter ownership before migration.

#### Scenario: Pilot scope remains exact

r[listbox_model.inventory.scenario]
- GIVEN list, menu, palette, select, and completion surfaces have similar behavior
- WHEN the inventory selects pilot consumers
- THEN it MUST name the exact Meteorite and Subwayrat paths and MUST NOT classify unrelated families as migrated.

### Requirement: Stable listbox model

r[listbox_model.model] The shared listbox model MUST use stable option identities, validated catalog generation, active identity, open state, bounded query, disabled and hidden facts, explicit policy, and caller-controlled selected identity.

#### Scenario: Dynamic options repair by identity

r[listbox_model.model.scenario]
- GIVEN options are filtered, inserted, removed, reordered, disabled, hidden, or replaced
- WHEN the model accepts a valid update
- THEN it MUST preserve valid identities or apply documented eligible-option repair without using vector position as durable identity.

### Requirement: Pure listbox reducer

r[listbox_model.reducer] The listbox reducer MUST process open, close, query, traversal, focus, activation, cancellation, selection commit, and catalog replacement through deterministic accepted or preserved transitions with typed intents and diagnostics.

#### Scenario: Activation proposes controlled selection

r[listbox_model.reducer.scenario]
- GIVEN an active eligible option and caller-controlled selection
- WHEN activation occurs
- THEN the reducer MUST return a stable selection proposal, preserve selected state until commit, and reject disabled, hidden, stale, or missing options.

### Requirement: Explicit listbox policy

r[listbox_model.policy] The system MUST document traversal, wrapping, matching, disabled-option, exact-match, query-reset, blur, activation, selection-commit, and replacement policy before adapters migrate.

#### Scenario: Existing differences are resolved before migration

r[listbox_model.policy.scenario]
- GIVEN pilot consumers differ in movement, visibility, selection, or close behavior
- WHEN policy selects shared or configured behavior
- THEN tests and evidence MUST name each compatibility, callback-order, accessibility, or user-visible change.

### Requirement: Listbox projection and semantics

r[listbox_model.projection] The shared projection MUST expose control, popup, option, empty-result, and caller-slot parts with stable identity, active and selected facts, position, set size, disabled state, eligible actions, relationships, and semantic output.

#### Scenario: Visual and semantic output use one source

r[listbox_model.projection.scenario]
- GIVEN an accepted listbox model
- WHEN adapters build visual and accessibility output
- THEN both MUST consume the same option order, active identity, selected identity, disabled facts, actions, and relationships.

### Requirement: Listbox renderer adapters

r[listbox_model.adapters] Meteorite searchable select and one Subwayrat select-list adapter MUST normalize physical input into shared messages and translate shared projections and intents into local focus, scrolling, overlay, drawing, markup, and callbacks.

#### Scenario: Pilot adapters share listbox behavior

r[listbox_model.adapters.scenario]
- GIVEN equivalent model state, policy, and semantic input
- WHEN both adapters process the sequence
- THEN state, intents, projections, semantics, and diagnostics MUST agree while text controls, geometry, event objects, and presentation remain local.

### Requirement: Browser listbox event ordering

r[listbox_model.browser_ordering] The Meteorite adapter MUST define focus, blur, pointer, composition, dispatch, callback, selection-commit, and close order without moving browser event timing into the reducer.

#### Scenario: Blur does not lose pointer selection

r[listbox_model.browser_ordering.scenario]
- GIVEN pointer activation and blur occur in the same browser interaction
- WHEN the adapter normalizes the events
- THEN one eligible selection proposal MUST remain observable and blur MUST NOT commit an unaccepted or stale option.

### Requirement: Listbox framework and authority boundary

r[listbox_model.boundary] Shared listbox logic MUST remain pure and MUST NOT own text-control mechanics, focus APIs, overlay geometry, callbacks, providers, executors, clocks, I/O, payload lookup, or application authorization.

#### Scenario: Option payload stays caller-owned

r[listbox_model.boundary.scenario]
- GIVEN activation returns an option identity
- WHEN a caller receives the proposal
- THEN the caller MUST resolve current payload and authority before any effect, and the reducer MUST NOT store or execute a callback.

### Requirement: Listbox model verification

r[listbox_model.verification] The pilot MUST publish inventory, policy, model, reducer, projection, semantics, adapter, browser-ordering, boundary, mounted, focused package, lint, and dependency evidence.

#### Scenario: One adapter cannot establish shared status

r[listbox_model.verification.scenario]
- GIVEN pure tests or one mounted adapter passes
- WHEN shared status is evaluated
- THEN the family MUST remain incomplete until both named adapters and their negative behavior have direct evidence.
