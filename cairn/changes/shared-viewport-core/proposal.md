## Why

Virtual scrolling, cursor movement, range selection, and scroll anchoring are duplicated across lists, tables, trees, fuzzy results, agenda views, and command palettes. The hard part is pure geometry and selection math; duplicating it in renderer crates makes behavior drift between Subwayrat and Meteorite.

## What Changes

- Add a `ratcore::viewport` module for virtual list/table/tree viewport math.
- Define cursor, scroll offset, page movement, anchoring, visible-range, and selection-range primitives.
- Adapt TUI and Meteorite widgets to consume the shared core instead of reimplementing navigation rules.
- Add positive and negative tests for boundaries, empty collections, oversized viewports, and invalid selection ranges.

## Impact

- **Files**: `ratcore/src/viewport.rs`, adapters in tree/table/fuzzy/list crates, shared fixtures.
- **Testing**: pure core tests plus renderer adapter tests for visible ranges and selection behavior.
