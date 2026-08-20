# Ratcore Invariants Specification Delta

## Purpose

Defines acceptance criteria for extracting renderer-neutral contracts into `ratcore` without leaking renderer or I/O dependencies.

## Requirements

### Requirement: Shared contract extraction gate
r[ratcore_invariants.shared_contract_extraction_gate] The system MUST move behavior into `ratcore` only when the behavior can be represented as pure deterministic data, validation, reducers, projections, or layout helpers with stable diagnostics and without renderer, filesystem, process, network, clock, environment, or async runtime dependencies.

#### Scenario: Renderer-specific behavior stays out of ratcore
r[ratcore_invariants.shared_contract_extraction_gate.scenario]
- GIVEN a candidate shared behavior requires ratatui buffers, Dioxus scopes, DOM nodes, terminal handles, browser handles, filesystem reads, process execution, clocks, environment variables, or async runtime access
- WHEN maintainers evaluate the extraction gate
- THEN the behavior remains in renderer-owned adapters or shells and only renderer-neutral data contracts may move into `ratcore`.

### Requirement: Shared contract tests
r[ratcore_invariants.shared_contract_tests] The system SHALL pair every accepted shared contract extraction with positive tests for valid behavior and negative tests for malformed data, duplicate identifiers, unsupported operations, empty collections, boundary geometry, missing adapters, or invalid state as applicable.

#### Scenario: Shared contract fails consistently
r[ratcore_invariants.shared_contract_tests.scenario]
- GIVEN an extracted shared contract receives malformed input, duplicate IDs, unsupported actions, empty required collections, or boundary geometry outside its invariant
- WHEN the pure `ratcore` function validates or applies the input
- THEN it returns deterministic diagnostics or a safe no-op and leaves accepted state unchanged.

### Requirement: Thin renderer adapter shells
r[ratcore_invariants.renderer_adapter_shells] The system MUST keep Subwayrat and Meteorite renderer adapters as thin shells that translate renderer events, geometry, and component lifecycles into shared `ratcore` inputs and translate shared outputs back into renderer-owned effects without mutating shared state directly.

#### Scenario: Renderer adapter delegates shared behavior
r[ratcore_invariants.renderer_adapter_shells.scenario]
- GIVEN a Subwayrat or Meteorite adapter receives a renderer-specific event for a feature with an extracted shared contract
- WHEN the adapter handles the event
- THEN it converts the event into shared inputs, delegates validation or reduction to `ratcore`, and applies only renderer-owned presentation effects from the returned shared result.
