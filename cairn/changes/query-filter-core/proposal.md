## Why

Agenda filters, tag views, table sorting, fuzzy search, backlinks, branch lists, and command palettes all need deterministic filtering, sorting, grouping, and match explanation. Each crate currently solves a slice locally, which makes query behavior inconsistent and hard to compose.

## What Changes

- Add a pure `ratcore::query` model for predicates, sort keys, grouping, facets, search terms, date ranges, and match metadata.
- Provide adapters for agenda, table, tags, backlinks, branches, fuzzy, and command palette surfaces.
- Define deterministic query errors for unknown fields, invalid ranges, unsupported operators, and type mismatches.
- Add positive and negative fixtures for query parsing, evaluation, ordering, and grouping.

## Impact

- **Files**: `ratcore/src/query.rs`, optional adapters in relevant Subwayrat/Meteorite crates, fixtures.
- **Testing**: pure query tests plus adapter coverage for common data surfaces.
