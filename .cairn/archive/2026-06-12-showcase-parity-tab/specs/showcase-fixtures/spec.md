# Showcase Fixtures Specification Delta

## Purpose

Adds visible showcase surfaces for the accepted fixture parity baseline.

## Requirements

### Requirement: Fixture parity showcase surface
r[showcase_fixtures.parity_showcase] The system SHOULD expose fixture parity coverage in both Subwayrat and Meteorite showcases, including fixture IDs, families, renderer support, generated documentation targets, snapshot evidence status, and explicit unsupported reasons from shared parity data.

#### Scenario: Showcases display shared parity facts
r[showcase_fixtures.parity_showcase.scenario]
- GIVEN the shared fixture parity baseline validates
- WHEN a user opens the Subwayrat `Parity` tab or the Meteorite `Fixture Parity` section
- THEN the showcase displays the same fixture IDs, renderer support states, documentation targets, and evidence status using renderer-owned presentation.

### Requirement: Fixture parity showcase diagnostics
r[showcase_fixtures.parity_showcase_diagnostics] The system MUST surface deterministic diagnostics when the parity showcase data contains duplicate rows, missing renderer labels, stale coverage, unknown fixtures, or unsupported renderers without reasons.

#### Scenario: Invalid parity data remains visible
r[showcase_fixtures.parity_showcase_diagnostics.scenario]
- GIVEN invalid parity showcase data is built
- WHEN the summary helper validates the rows
- THEN it returns diagnostics naming the invalid fixture and issue instead of rendering a silently incomplete parity view.
