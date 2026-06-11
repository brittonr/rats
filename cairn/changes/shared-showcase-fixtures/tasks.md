## Phase 1: Fixture schema

- [ ] [serial] r[showcase_fixtures.schema] Define renderer-neutral showcase fixture source for components, states, controls, and renderer support metadata.
- [ ] [serial] r[showcase_fixtures.validation] Implement validation for malformed fixtures, duplicate IDs, unsupported component families, and missing state data.
- [ ] [parallel] r[showcase_fixtures.schema.scenario] Add positive fixtures for representative shared widgets and structural components.
- [ ] [parallel] r[showcase_fixtures.validation.scenario] Add negative fixtures for duplicate IDs, invalid props, and unsupported renderer declarations.

## Phase 2: Showcase integration

- [ ] [serial] r[showcase_fixtures.renderer_support] Generate fixture data consumed by `rat-showcase` and `met-showcase`.
- [ ] [parallel] r[showcase_fixtures.renderer_support.scenario] Add positive integration tests for fixture-backed examples in each renderer.
- [ ] [parallel] r[showcase_fixtures.validation.scenario] Add negative integration tests proving unsupported fixtures are reported rather than silently skipped.

## Phase 3: Coverage report

- [ ] [serial] r[showcase_fixtures.coverage] Add a fixture coverage summary for shared, TUI-only, and Meteorite-only examples.

## Drain Blocker

Blocked pending a fixture source-of-truth decision for shared examples. Next best step: approve whether fixtures are authored as typed Nickel source with generated Rust data, or as Rust-owned fixtures inside `ratcore`/showcase crates.
