## Why

Several Subwayrat popup and overlay surfaces still compute popup geometry, clearing, borders, titles, and constrained placement independently. `rat-chrome` now owns the shared overlay primitives, so continuing to duplicate shell behavior makes tiny-view, overflow, theme, and hidden-state regressions more likely.

## What Changes

- Use the accepted popup overlay migration inventory to drive crate-by-crate migration to the `rat-chrome` overlay shell.
- Preserve public APIs and model ownership while moving shell geometry, clearing, border/title chrome, and returned content rectangles into shared chrome primitives.
- Add a regression matrix for visible, hidden, empty, themed, tiny, and overflow cases across migrated popup surfaces.

## Impact

- **Files**: `subwayrat/crates/rat-chrome/*`, popup-owning `subwayrat/crates/rat-*` crates, `subwayrat/crates/rat-showcase/*`, regression tests, docs/inventory if present, `cairn/specs/popup-overlay-chrome-migration/spec.md`.
- **Testing**: baseline current popup rendering tests, crate-scoped positive/negative overlay tests, `rat-showcase` compile/integration checks, tiny viewport regression tests, and Cairn validation/gates.
