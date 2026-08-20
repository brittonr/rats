## Context

Spreadsheet coordinates currently cross three representations:

- `CellAddr { col: usize, row: usize }` is used by grid and formula logic.
- `SpreadsheetState` exposes `u64` column/row counts, column keys, validators, and frozen counts, converting them with local helpers.
- Renderer geometry uses `u16`, while header command requests combine an enum kind with an untyped `u64` index and apply a separate maximum.

Named struct fields help at field-literal sites but do not protect positional constructors, maps, function arguments, command payloads, or intermediate indexes. The migration should type semantic coordinates without wrapping ordinary internal loop counters.

## Decisions

### 1. Separate indexes from counts and rows from columns

**Choice:** Add four concrete opaque types: `RowIndex`, `ColumnIndex`, `RowCount`, and `ColumnCount`. Indexes are zero-based. Counts represent cardinality and cannot be passed where an index is required. No implicit row/column or count/index conversion is provided.

**Rationale:** `ColumnIndex(3)` and `ColumnCount(3)` have equal numbers but different boundary semantics.

### 2. Use host indexes operationally and check external conversion once

**Choice:** Operational index/count wrappers privately store `usize`, matching vectors and slices. Checked `TryFrom<u64>` and renderer-coordinate conversions return a stable conversion error. Persisted or protocol DTOs, if added, encode a documented fixed-width integer and convert explicitly. Oversized values are not saturated into another valid coordinate.

**Rationale:** This removes repeated conversions from hot paths while making platform limits explicit at ingestion.

### 3. Make `CellAddr` the typed coordinate aggregate

**Choice:** `CellAddr` stores `ColumnIndex` and `RowIndex`, exposes `new(column, row)`, `column()`, and `row()`, and retains `Copy`, equality, hashing, parsing, and display. Direct primitive fields become private after a compatibility period.

**Rationale:** A semantic aggregate plus distinct components prevents swaps both inside and outside field literals.

### 4. Preserve and complete A1 conversion

**Choice:** A1 parsing/display supports the full index range accepted by the host representation, uses checked base-26 arithmetic, preserves one-based row text and zero-based operational values, and returns a typed parse error for malformed or overflowing input. It must not remain limited to one- or two-letter columns.

**Rationale:** The current display logic is safe only for a small column range; the type migration is the right boundary to centralize correct conversion.

### 5. Use a typed header target sum

**Choice:** Replace `(HeaderAffordanceKind, index)` in command request/intent paths with `HeaderTarget::Row(RowIndex)` and `HeaderTarget::Column(ColumnIndex)`. Commands valid only for columns, such as resize, pattern-match on the target and reject row targets deterministically.

Renderer affordance kind can remain a projection label derived from `HeaderTarget`; it is not an independent source of coordinate truth.

**Rationale:** A kind/index pair can be internally inconsistent and forces every consumer to reinterpret the number.

### 6. Type coordinate-keyed state

**Choice:** Validator maps use `ColumnIndex`; grid dimensions and count accessors use typed counts; frozen extents use counts; cursor, selection, ranges, dependencies, paste offsets, and header intents use row/column types when they represent logical spreadsheet coordinates. Render-loop positions and vector enumeration remain primitive local variables.

**Rationale:** Newtyping only `CellAddr` would leave most cross-module APIs unprotected.

### 7. Define range ordering explicitly

**Choice:** A `CellRange` constructor accepts two addresses and normalizes both axes into top-left and bottom-right corners, or exposes separate `from_ordered` validation if any formula behavior requires preserving input order. Iteration is row-major and checked against representational overflow. Grid bounds remain an operation-level concern so ranges can describe future/growing cells.

**Rationale:** Existing iteration assumes ordered corners but public fields allow reversed ranges.

### 8. Stage source compatibility without restoring ambiguity

**Choice:** Add clearly named primitive adapters such as checked `from_zero_based_u64` or deprecated `*_at_u64` methods only where needed for downstream migration. Do not implement broad `From<u64>` if conversion can fail, and do not add a generic index type that both rows and columns accept.

**Rationale:** Compatibility should make units and failure visible, not bypass the new type system.

## Validation strategy

- Compile-fail or signature tests proving rows/columns and indexes/counts cannot be exchanged.
- Checked conversion tests at `usize`, `u64`, and `u16` boundaries, including 32-bit-relevant overflow logic where testable.
- A1 known cases, malformed cases, arbitrary multi-letter columns, maximum accepted values, and parse/display round trips.
- Range normalization, single-cell, reversed-axis, row-major, and overflow cases.
- Grid growth/get/set, cursor/selection, formula dependency, paste, validator, width, frozen-header, and header-command tests with typed coordinates.
- Existing spreadsheet UI chrome/showcase behavior and diagnostics at projection boundaries.
- Static audit distinguishing logical spreadsheet coordinates from renderer/local loop indexes.

## Risks / Trade-offs

- The migration touches many field literals and tests. Mechanical conversion must not obscure behavioral changes; land by module and keep range/A1 fixes separately visible in tests.
- `usize` backing makes operational values target-sized. Explicit DTO conversion is required for stable persisted formats.
- Private `CellAddr` fields are a source break. Accessors and migration examples should precede removal where external consumers exist.
- Generic helpers over both axes may need a private trait, but public APIs should retain concrete row/column types.
- Some header code legitimately handles either axis. Use `HeaderTarget` or a local match rather than erasing back to `u64`.
