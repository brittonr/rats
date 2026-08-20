# Ratcore Invariants Specification

## Purpose

Defines renderer-neutral invariant and test expectations for shared Ratcore logic.

## Requirements

### Requirement: Ratcore invariant catalog
r[ratcore_invariants.catalog] The system MUST publish a Ratcore invariant catalog that maps shared models and operations to stable invariant IDs, preconditions, postconditions, deterministic diagnostic classes, and renderer consumers.

#### Scenario: Shared behavior has named invariants
r[ratcore_invariants.catalog.scenario]
- GIVEN a shared Ratcore model or operation is consumed by Subwayrat or Meteorite
- WHEN maintainers inspect the invariant catalog
- THEN they can identify the operation's required inputs, accepted outputs, failure diagnostics, and renderer consumers without reading UI shell code.

### Requirement: Pure invariant tests
r[ratcore_invariants.property_tests] The system SHALL test Ratcore invariants through pure deterministic cores with positive cases for valid behavior and negative cases for invalid inputs, boundary conditions, malformed state, duplicate IDs, unsupported operations, and diagnostic stability.

#### Scenario: Invalid state fails through deterministic diagnostics
r[ratcore_invariants.property_tests.scenario]
- GIVEN a Ratcore operation receives malformed state, duplicate identifiers, unsupported input, or a boundary value outside its invariant
- WHEN the pure core validates or applies the operation
- THEN it returns deterministic diagnostics and leaves the previous accepted state unchanged.

### Requirement: Renderer-independent invariant execution
r[ratcore_invariants.renderer_independence] The system MUST keep invariant evaluation independent of ratatui, Dioxus, filesystem traversal, process execution, clocks, environment variables, and renderer-owned geometry or presentation state.

#### Scenario: Core tests run without renderer shells
r[ratcore_invariants.renderer_independence.scenario]
- GIVEN Ratcore invariant tests execute in the workspace
- WHEN the tests construct inputs and apply shared operations
- THEN they complete using only pure in-memory data and do not require terminal, browser, filesystem, process, clock, or renderer setup.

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
