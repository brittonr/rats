# Ratcore Invariants Specification Delta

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
