# Showcase Fixtures Specification Delta

## Purpose

Adds a release-facing cross-renderer fixture parity baseline.

## Requirements

### Requirement: Fixture parity baseline
r[showcase_fixtures.parity_baseline] The system MUST publish a deterministic cross-renderer fixture parity baseline that names each selected fixture ID, component family, supported renderer labels, generated documentation target, snapshot evidence status, and explicit unsupported reasons.

#### Scenario: Parity matrix explains renderer support
r[showcase_fixtures.parity_baseline.scenario]
- GIVEN the shared fixture catalog contains representative Subwayrat and Meteorite examples
- WHEN the parity baseline is generated or validated
- THEN the output lists stable rows for shared, TUI-only, Meteorite-only, and intentionally unsupported fixture coverage without silently dropping gaps.

### Requirement: Fixture parity diagnostics
r[showcase_fixtures.parity_diagnostics] The system MUST reject parity baselines with duplicate fixture IDs, missing renderer labels, missing unsupported reasons, stale coverage rows, or references to fixtures that catalog validation rejects.

#### Scenario: Invalid parity row fails deterministically
r[showcase_fixtures.parity_diagnostics.scenario]
- GIVEN a parity baseline row references an unsupported renderer without an explanation
- WHEN parity validation runs
- THEN validation fails with a deterministic diagnostic naming the fixture ID, renderer label, and missing reason.
