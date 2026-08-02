# Headless Component Contracts Specification

## Purpose

Defines a repeatable cross-renderer behavioral contract and a bounded tabs pilot without introducing a universal widget framework.

## ADDED Requirements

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
