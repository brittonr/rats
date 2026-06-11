## Phase 1: Query core

- [ ] [serial] r[query_core.model] Define query predicates, sort keys, grouping, facets, search terms, date ranges, and result metadata.
- [ ] [serial] r[query_core.evaluation] Implement pure schema-driven query evaluation and deterministic ordering.
- [ ] [parallel] r[query_core.model.scenario] Add positive fixtures for simple predicates, compound predicates, sorting, grouping, and facets.
- [ ] [parallel] r[query_core.errors.scenario] Add negative fixtures for unknown fields, invalid ranges, type mismatches, and unsupported operators.

## Phase 2: Adapters

- [ ] [serial] r[query_core.adapters] Add adapters for agenda, table, tags, backlinks, branches, fuzzy, and command-palette data surfaces where appropriate.
- [ ] [parallel] r[query_core.adapters.scenario] Add positive adapter tests proving shared query behavior across multiple crates.
- [ ] [parallel] r[query_core.errors.scenario] Add negative adapter tests for renderer-provided invalid fields or unsupported operations.

## Phase 3: Documentation

- [ ] [serial] r[query_core.model] Document structured query construction and optional text parser boundaries.
