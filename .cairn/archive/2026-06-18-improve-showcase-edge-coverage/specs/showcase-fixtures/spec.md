# Showcase Fixtures Specification Delta

## Purpose

Extends showcase fixtures with first-class edge-case coverage and smoke evidence expectations.

## Requirements

### Requirement: Showcase edge-case catalog
r[showcase_fixtures.edge_case_catalog] The system SHOULD include named edge-case fixture states for selected high-value components, including happy path, empty data, boundary data, disabled actions, invalid input, malformed data, oversized content, and unsupported renderer capabilities where applicable.

#### Scenario: Component exposes normal and edge states
r[showcase_fixtures.edge_case_catalog.scenario]
- GIVEN a selected component has meaningful empty, boundary, disabled, invalid, malformed, oversized, or unsupported states
- WHEN its showcase fixture is authored
- THEN the fixture records stable state IDs, labels, input data, controls, expected diagnostics, renderer support metadata, and unsupported reasons for those states.

### Requirement: Showcase edge-case diagnostics
r[showcase_fixtures.edge_case_diagnostics] The system MUST reject edge-case fixtures with duplicate state IDs, missing expected diagnostics for invalid states, missing renderer support metadata, stale parity references, or unsupported renderer declarations without reasons.

#### Scenario: Invalid edge fixture fails before rendering
r[showcase_fixtures.edge_case_diagnostics.scenario]
- GIVEN an edge-case fixture declares malformed input or an unsupported renderer without the required diagnostic metadata
- WHEN fixture validation runs
- THEN validation fails with deterministic diagnostics naming the fixture ID, state ID, renderer label, and missing or invalid field.

### Requirement: Showcase edge smoke evidence
r[showcase_fixtures.showcase_smoke_evidence] The system SHALL record focused smoke evidence that `rat-showcase` and `met-showcase` expose selected valid edge states and keep invalid or unsupported states visible through deterministic diagnostics or unsupported reasons.

#### Scenario: Showcase smoke proves edge visibility
r[showcase_fixtures.showcase_smoke_evidence.scenario]
- GIVEN selected edge-case fixtures validate
- WHEN focused showcase checks or smoke paths run
- THEN the evidence names which valid edge states are visible, which invalid states fail closed, and which unsupported renderer states remain visible with reasons.
