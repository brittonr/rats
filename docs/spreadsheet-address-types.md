# Typed spreadsheet addresses

`rat-spreadsheet` uses nominal logical coordinates. `ColumnIndex` and `RowIndex` are zero-based positions; `ColumnCount` and `RowCount` are cardinalities. They are opaque, host-index backed, and intentionally have no cross-axis or index/count conversions.

```rust
use rat_spreadsheet::{CellAddr, ColumnCount, ColumnIndex, Grid, RowCount, RowIndex};

let column = ColumnIndex::try_from(2_u64)?;
let row = RowIndex::try_from(4_u64)?;
let address = CellAddr::new(column, row); // C5
let columns = ColumnCount::try_from(8_u64)?;
let rows = RowCount::try_from(20_u64)?;
let grid = Grid::new(columns, rows);
assert_eq!(address.to_string(), "C5");
assert_eq!(grid.col_count(), columns);
```

## Boundaries

- `TryFrom<u64>` and `CellAddr::from_zero_based_u64` return `CoordinateError`; they never clamp an oversized external integer into another coordinate.
- `to_renderer_u16` returns `RendererOverflow` rather than saturating logical identity. Terminal paint helpers may clip local screen geometry, which is not retained as a spreadsheet address.
- `CellAddr` components are private and available through `column()` and `row()`. Stable external values enter through `TryFrom<u64>`; host-sized backing values never enter a public API. The address remains copyable, hashable, and comparable.
- `CellRange::new` normalizes both axes. `from_ordered` rejects reversed corners. Iteration is inclusive and row-major; grid bounds are checked by the consuming operation.
- A1 parsing returns `A1ParseError`, accepts arbitrary supported letter depth, preserves one-based row text, and rejects zero rows, trailing junk and arithmetic overflow.

## Typed state and commands

Grid dimensions and count accessors, scrolling, frozen extents, validators, width keys, formula/dependency addresses and clipboard offsets retain their axis/count roles. Header requests and intents carry `HeaderTarget::Row(RowIndex)` or `HeaderTarget::Column(ColumnIndex)`. Column resize against a row target rejects before mutation.

The renderer may use `usize` for local vector enumeration and `u16` for terminal geometry. Those values are wrapped before crossing a logical API and do not become coordinate identity.

## Migration

| Old | Replacement |
| --- | --- |
| `CellAddr { col, row }` | checked `TryFrom<u64>` for each role, then `CellAddr::new(column, row)` |
| primitive host address | convert each role with `TryFrom<u64>`, then use `CellAddr::new` |
| external `u64` address | checked `CellAddr::from_zero_based_u64(column, row)` |
| `CellRange { start, end }` | `CellRange::new(start, end)` |
| `Grid::new(cols, rows)` | checked counts, then `Grid::new(columns, rows)` |
| `SpreadsheetState::new(u64, u64)` | typed `new`, or checked `from_zero_based_u64` at ingestion |
| `(HeaderAffordanceKind, u64)` | `HeaderTarget`, or checked request `from_zero_based_u64` |

Accepted zero-based cells, formulas, A1 text and header commands keep their meaning. The migration deliberately breaks ambiguous literals and raw state keys.

## Evidence and limits

`docs/generated/spreadsheet-addresses/inventory.tsv` classifies logical, storage, local-loop, renderer and compatibility values. `compatibility.tsv` records old/new behavior. The validation profile compiles negative role-swap fixtures, runs all crate features and targets, checks strict Clippy, verifies the showcase, and checks artifact hashes.

Checked receipt:

- inventory SHA-256: `d4fede77e8569d329562c77165bab712a87b84126612c1252ce5f0cff160178c`
- compatibility SHA-256: `de16a7bc892f024ba58ee47ec4181b4c4349fafb68df664afc8faf7293c3ecc1`
- coordinate source SHA-256: `21f83b9e8822e6bcc2fe01b4f00dced0141bbee535fd645b6ea1e5202c572e79`
- compile-fail fixtures: 4

The focused profile passes 84 all-feature unit tests, one doc test, strict all-target Clippy, downstream showcase compilation, compile-fail role swaps and checked evidence freshness. Root metadata, hygiene, maintained `all`, and strict Cairn validation pass. The final fail-closed workspace quality run names no `rat-spreadsheet` or touched `rat-showcase` path; it remains blocked only by existing stable IDs absent from the workspace baseline.

Accepted requirements are in `.cairn/specs/spreadsheet-address-types/spec.md`; completed planning and task evidence is archived under `.cairn/archive/2026-08-02-type-spreadsheet-addresses/`.

This is coordinate type and conversion evidence. It does not change grid storage, add insertion/deletion semantics, define persistence DTOs, remove operation-level grid bounds, or claim that terminal geometry is logical spreadsheet state.
