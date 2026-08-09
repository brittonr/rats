# Headless Component Contracts Specification

## Purpose

Defines the `headless-component-contracts` capability.

## Requirements

### Requirement: Headless component contract
r[headless_component_contracts.contract] A shared headless component family MUST document accepted model invariants, configuration and state ownership, stable identities, typed intents/messages, deterministic transitions, immutable named-part projections, caller-owned slots, focus/semantic output, renderer capability metadata, diagnostics, and positive/negative evidence without requiring a common framework trait.

#### Scenario: Contract keeps behavior separate from rendering
r[headless_component_contracts.contract.scenario]
- GIVEN a component behavior is proposed for sharing
- WHEN it is evaluated against the contract
- THEN shared state, policy, intents, transitions, projections, semantics, and diagnostics MUST be explicit, while markup, buffers, styles, geometry measurement, event objects, lifecycle, and arbitrary child content MUST remain renderer-owned.

### Requirement: Component contract inventory
r[headless_component_contracts.inventory] The system MUST maintain a validated inventory classifying component families as conforming, candidate, renderer-owned, intentionally divergent, or blocked with renderer evidence, reasons for ownership/divergence, and next actions for incomplete work.

#### Scenario: Inventory cannot hide a parity gap
r[headless_component_contracts.inventory.scenario]
- GIVEN an inventory row is duplicated, uses an unknown classification, claims conformance without evidence, declares renderer ownership without a reason, or remains incomplete without a next action
- WHEN inventory validation runs
- THEN deterministic diagnostics MUST reject the row before it authorizes shared extraction or parity completion.

### Requirement: Stable tabs model
r[headless_component_contracts.tabs_model] The tabs pilot MUST define stable tab and panel identities, selected and focused tab distinction, orientation, manual or automatic activation policy, disabled and hidden state, deterministic order, caller-owned panel slots, and atomic catalog validation.

#### Scenario: Dynamic tab catalog repairs by identity
r[headless_component_contracts.tabs_model.scenario]
- GIVEN tabs are inserted, removed, reordered, hidden, or disabled
- WHEN a replacement catalog is validated
- THEN still-valid selected and focused identities MUST be preserved, invalid identities MUST follow the documented eligible-tab repair policy, and duplicate, missing-panel, contradictory, or no-eligible states MUST produce deterministic diagnostics.

### Requirement: Pure tabs reducer
r[headless_component_contracts.tabs_reducer] The tabs pilot MUST process renderer-neutral navigation, focus, activation, selection, policy, and catalog-replacement messages through deterministic transitions that distinguish accepted state, preserved state, typed caller intents, diagnostics, and invalidation where applicable.

#### Scenario: Activation policy is explicit
r[headless_component_contracts.tabs_reducer.scenario]
- GIVEN horizontal or vertical tabs use manual or automatic activation and include disabled or hidden entries
- WHEN previous, next, first, last, focus, or activate messages are applied
- THEN traversal and selection intent MUST follow the configured policy, skip ineligible entries, preserve state on rejected activation, and return deterministic diagnostics.

### Requirement: Named tabs projection
r[headless_component_contracts.tabs_projection] The tabs pilot SHALL project ordered tab-list, tab-trigger, and tab-panel association parts with stable identity, label, selected/focused/disabled/hidden state, orientation, position/set-size, eligible actions, diagnostics, and caller slot identity without renderer markup or geometry.

#### Scenario: Projection feeds renderer and semantics consistently
r[headless_component_contracts.tabs_projection.scenario]
- GIVEN an accepted tabs model
- WHEN visual and accessibility projections are built
- THEN both MUST describe the same identities, ordering, selection, focus, enablement, associations, and actions without independently recomputing behavior in renderer adapters.

### Requirement: Tabs renderer adapters
r[headless_component_contracts.tabs_adapters] The system SHALL provide Meteorite and Subwayrat tabs adapters that normalize physical input into shared messages and translate shared projections/intents into renderer-owned focus, callbacks, markup or cells, and caller content.

#### Scenario: Renderers share tab behavior
r[headless_component_contracts.tabs_adapters.scenario]
- GIVEN equivalent tabs state and semantic keyboard or pointer input
- WHEN Meteorite and Subwayrat adapters process the interaction
- THEN accepted identities, focus movement, selection intents, semantic output, and diagnostics MUST agree while layout, styling, event lifetime, and content rendering remain local.

### Requirement: Tabs fixture evidence
r[headless_component_contracts.tabs_evidence] The tabs pilot SHOULD publish deterministic normal, disabled, hidden, empty, dynamic-replacement, manual, automatic, narrow, and invalid-state fixture/replay evidence with explicit renderer capabilities and unsupported reasons.

#### Scenario: Visual similarity is not behavioral parity
r[headless_component_contracts.tabs_evidence.scenario]
- GIVEN two renderers display visually similar tabs but one lacks evidenced navigation, semantics, replacement, or diagnostics behavior
- WHEN fixture parity is validated
- THEN the missing capability MUST remain partial, missing, or unsupported and MUST NOT be marked complete from a screenshot alone.

### Requirement: Headless source adoption record
r[headless_component_contracts.source_adoption] The system MUST record reviewed Radix UI, React Aria/Stately, and WAI-ARIA APG revisions or dated snapshots, licenses, adapted concepts, rejected framework coupling, copied regions if any, and attribution obligations.

#### Scenario: Framework internals are not copied implicitly
r[headless_component_contracts.source_adoption.scenario]
- GIVEN source-specific behavior or implementation is used
- WHEN provenance is reviewed
- THEN immutable source identity and licensing MUST be recorded and copied code MUST retain required notices; otherwise the Rats implementation MUST be independently expressed from documented behavior.

### Requirement: Headless framework boundary
r[headless_component_contracts.boundary] Shared contract and tabs logic MUST remain pure in-memory data, validation, reduction, projection, and diagnostics without React, Radix, Dioxus, DOM, Ratatui, terminal, CSS, renderer geometry, text measurement, component lifecycle, or executor dependencies.

#### Scenario: Tabs behavior executes without UI setup
r[headless_component_contracts.boundary.scenario]
- GIVEN a tabs model, configuration, and semantic message
- WHEN transition and projection execute
- THEN all accepted state, intents, semantics, and diagnostics MUST be deterministic without mounting a component, opening a terminal, or constructing renderer widgets.

### Requirement: Bounded promotion gate
r[headless_component_contracts.promotion_gate] Closeout MUST record whether the tabs pilot reduced duplicated behavior, preserved renderer strengths, and improved semantic parity before another component family is migrated.

#### Scenario: One pilot does not create a universal framework
r[headless_component_contracts.promotion_gate.scenario]
- GIVEN the tabs pilot passes its checks
- WHEN broader adoption is considered
- THEN each additional family MUST receive a focused inventory decision or Cairn, and tabs success MUST NOT authorize a universal widget trait or wholesale primitive rewrite.

### Requirement: Headless contract verification
r[headless_component_contracts.verification] The tabs pilot MUST have paired model, reducer, projection, semantics, adapter, dynamic-catalog, fixture, boundary, source-adoption, focused package, and dependency-direction evidence before the contract is promoted.

#### Scenario: Verification distinguishes behavior from visuals
r[headless_component_contracts.verification.scenario]
- GIVEN tabs have visual snapshots but lack a pure transition, semantic, negative-state, or adapter-convergence check
- WHEN closeout is evaluated
- THEN the pilot MUST remain incomplete and visual output MUST NOT substitute for the missing behavioral evidence.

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
