## Why

`rat-spreadsheet` has a useful `CellAddr`, but its row and column components are both public `usize` values while public configuration and chrome commands also use raw `u64` indexes. Grid construction accepts `(cols, rows)` as equal primitives, validators are keyed by `u64`, header commands encode `kind + index`, and helper functions repeatedly convert between `u64`, `usize`, and a smaller public geometry bound. Row and column values can be swapped without a compiler error, oversized public indexes are inconsistently ignored or saturated, and the representation policy is spread across model, render, navigation, event, and formula modules.

Typed row/column indexes and counts would centralize conversion and make header, range, validator, and grid APIs state their coordinate role directly.

## What Changes

- Introduce opaque `RowIndex`, `ColumnIndex`, `RowCount`, and `ColumnCount` types with checked conversion to the host indexing representation.
- Rebuild `CellAddr` from typed row/column components with explicit constructors/accessors while preserving A1 parsing and display.
- Replace `HeaderAffordanceKind + u64 index` request pairs with a typed `HeaderTarget` that contains either a row or column index.
- Type grid dimensions, validator keys, column-width lookup keys, frozen row/column counts, cursor/selection boundaries, formula dependencies, and public chrome intents where they represent spreadsheet coordinates.
- Centralize external `u64`, internal `usize`, and renderer `u16` conversion with deterministic overflow/out-of-bounds diagnostics instead of saturation or silent return.
- Define normalized cell-range construction and iteration so reversed corners, empty grids, and oversized ranges have explicit behavior.
- Preserve A1 syntax and existing accepted command behavior through staged compatibility helpers and focused migration notes.

## Out of Scope

- Rewriting the two-dimensional grid storage layout or formula evaluation architecture.
- Introducing generic type-level matrix dimensions or const-generic spreadsheet sizes.
- New row/column insertion and deletion behavior beyond typing existing intents and boundaries.
- Wrapping local render-loop coordinates, terminal cell positions, or every `usize` used solely for slice iteration.
- Column width unit/range policy, which may be handled by the validated-value change if it proves valuable.
- Changing A1 to one-based internal indexing.

## Impact

- **Files**: `rat-spreadsheet` cell, grid, formula, dependency, navigation, selection, event, render model, chrome/header command, org-table, tests, examples, and spreadsheet chrome documentation.
- **API compatibility**: `CellAddr` field literals, `Grid::new`, `SpreadsheetState::new`, width/validator methods, header requests/intents, and row/column count accessors gain typed arguments or returns. Staged primitive helpers receive explicit names and deprecation guidance.
- **Behavior**: accepted A1 addresses and zero-based semantics remain stable; overflow and reversed-range behavior become explicit and diagnostic rather than silently saturated or assumed.
- **Testing**: compile-time row/column separation, conversions, A1 round trips beyond two-letter columns, range normalization/iteration, validator routing, header target commands, frozen counts, formula dependencies, focused package/showcase checks, and Cairn gates.
