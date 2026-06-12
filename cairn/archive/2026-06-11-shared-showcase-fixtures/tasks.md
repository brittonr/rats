## Phase 1: Fixture schema

- [x] [serial] r[showcase_fixtures.schema] Define renderer-neutral showcase fixture source for components, states, controls, and renderer support metadata.
- [x] [serial] r[showcase_fixtures.validation] Implement validation for malformed fixtures, duplicate IDs, unsupported component families, and missing state data.
- [x] [parallel] r[showcase_fixtures.schema.scenario] Add positive fixtures for representative shared widgets and structural components.
- [x] [parallel] r[showcase_fixtures.validation.scenario] Add negative fixtures for duplicate IDs, invalid props, and unsupported renderer declarations.

## Phase 2: Showcase integration

- [x] [serial] r[showcase_fixtures.renderer_support] Generate fixture data consumed by `rat-showcase` and `met-showcase`.
- [x] [parallel] r[showcase_fixtures.renderer_support.scenario] Add positive integration tests for fixture-backed examples in each renderer.
- [x] [parallel] r[showcase_fixtures.validation.scenario] Add negative integration tests proving unsupported fixtures are reported rather than silently skipped.

## Phase 3: Coverage report

- [x] [serial] r[showcase_fixtures.coverage] Add a fixture coverage summary for shared, TUI-only, and Meteorite-only examples.

## Drain Resolution

Resolved by approving Rust-owned generated fixture data in `ratcore` for this slice, with renderer support and coverage documented in `docs/showcase-fixture-coverage.md`.
