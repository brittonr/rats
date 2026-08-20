# Spreadsheet Address Types Specification Delta

## Purpose

Defines compiler-distinct row/column indexes and counts, typed cell addresses/ranges, and typed header targets across spreadsheet core and chrome boundaries.

## ADDED Requirements

### Requirement: Spreadsheet coordinate inventory

r[spreadsheet_address_types.inventory] The system MUST inventory logical row and column indexes, counts, addresses, ranges, coordinate-keyed state, command targets, and public/internal/renderer integer conversions before migration and distinguish them from local iteration or screen geometry.

#### Scenario: Logical and renderer coordinates are classified

r[spreadsheet_address_types.inventory.scenario]
- GIVEN spreadsheet code contains `u64`, `usize`, and `u16` row, column, index, count, and geometry values
- WHEN the inventory is reviewed
- THEN each cross-module value MUST be classified as logical row, logical column, count, address/range, renderer coordinate, local iteration index, or explicit raw compatibility boundary.

### Requirement: Distinct row/column index and count types

r[spreadsheet_address_types.index_types] Logical `RowIndex`, `ColumnIndex`, `RowCount`, and `ColumnCount` values MUST be opaque, zero-based where they are indexes, checked when converted from wider external integers, and not implicitly interchangeable across axis or index/count role.

#### Scenario: Axis and cardinality swaps fail

r[spreadsheet_address_types.index_types.scenario]
- GIVEN an API requires a column index, row index, column count, and row count
- WHEN a caller exchanges any two roles or supplies a value wider than the host representation
- THEN the role exchange MUST fail at compile time and the width conversion MUST fail deterministically rather than saturating into another valid coordinate.

### Requirement: Typed cell address

r[spreadsheet_address_types.cell_address] `CellAddr` MUST aggregate one typed column index and one typed row index with explicit construction/access, equality, hashing, and copy semantics required by grid, formula, dependency, selection, and rendering logic.

#### Scenario: Cell access preserves axis identity

r[spreadsheet_address_types.cell_address.scenario]
- GIVEN a grid operation reads, writes, grows, styles, validates, or recalculates one cell
- WHEN it consumes a `CellAddr`
- THEN the column and row MUST retain their typed roles throughout the operation and constructing the address with exchanged role types MUST not compile.

### Requirement: Complete checked A1 conversion

r[spreadsheet_address_types.a1] Cell address parsing and display MUST preserve one-based A1 text and zero-based typed operational indexes, support the full accepted multi-letter column range, and return typed malformed or overflow errors.

#### Scenario: A1 conversion round-trips beyond two letters

r[spreadsheet_address_types.a1.scenario]
- GIVEN a valid address uses one, two, or more column letters and a positive row number
- WHEN it is parsed, displayed, and parsed again
- THEN the typed address MUST round-trip exactly, while missing letters, zero rows, trailing junk, arithmetic overflow, and unsupported host indexes MUST fail deterministically.

### Requirement: Explicit cell range ordering

r[spreadsheet_address_types.range] Cell ranges MUST be constructed through an explicit normalized or ordered API, iterate deterministically in row-major order, and keep grid-bounds validation separate from representational validity.

#### Scenario: Reversed range has deterministic meaning

r[spreadsheet_address_types.range.scenario]
- GIVEN two range corners are reversed on one or both axes
- WHEN a normalized range is constructed and iterated
- THEN it MUST produce the documented top-left to bottom-right row-major cells without panic, underflow, or accidental empty iteration, while representational overflow fails deterministically.

### Requirement: Typed spreadsheet state keys

r[spreadsheet_address_types.state_keys] Grid dimensions, public row/column counts, cursor and selection coordinates, validator keys, column-width keys, frozen extents, formula dependencies, and paste offsets MUST use typed indexes or counts when they cross public or module boundaries.

#### Scenario: Column metadata cannot target a row

r[spreadsheet_address_types.state_keys.scenario]
- GIVEN a validator, custom width, frozen extent, formula dependency, or paste operation targets spreadsheet state
- WHEN the state is queried or updated
- THEN column-only metadata MUST require a column type, row-only state MUST require a row type, counts MUST not be accepted as indexes, and failed conversion or out-of-grid access MUST preserve accepted state.

### Requirement: Typed header target

r[spreadsheet_address_types.header_target] Header command requests and intents MUST identify their target as `Row(RowIndex)` or `Column(ColumnIndex)` rather than an independently supplied kind and primitive index, and axis-specific commands MUST validate against that target before mutation.

#### Scenario: Column resize cannot target a row

r[spreadsheet_address_types.header_target.scenario]
- GIVEN a header command selects, resizes, inserts, deletes, clears, freezes, or unfreezes a target
- WHEN projection validates the typed target
- THEN row and column operations MUST preserve axis identity, a resize targeting a row MUST be rejected deterministically, and out-of-grid or unsupported operations MUST leave spreadsheet state unchanged.

### Requirement: Spreadsheet address compatibility

r[spreadsheet_address_types.compatibility] The migration MUST preserve accepted zero-based semantics, A1 text, formula references, and header-command behavior, provide named checked primitive adapters where source migration requires them, and avoid blanket conversions that erase axis or count/index distinctions.

#### Scenario: Existing valid address remains equivalent

r[spreadsheet_address_types.compatibility.scenario]
- GIVEN an existing valid primitive address, range, validator key, or header target
- WHEN it is converted through the migration API
- THEN it MUST identify the same logical cells and commands, while oversized or ambiguous values MUST return explicit errors and direct primitive field construction MUST have documented replacement syntax.

### Requirement: Spreadsheet coordinate boundary audit

r[spreadsheet_address_types.boundary] Public and cross-module logical spreadsheet coordinates MUST use typed address/index/count/target values, while remaining primitive indexes MUST be documented as renderer geometry, local iteration, storage representation, or compatibility ingestion.

#### Scenario: Primitive coordinate exception is explicit

r[spreadsheet_address_types.boundary.scenario]
- GIVEN a closeout audit finds a raw row, column, index, or count primitive
- WHEN evidence is reviewed
- THEN the value MUST be migrated or classified with owner, conversion point, bounds policy, and reason it is not a logical spreadsheet coordinate.

### Requirement: Spreadsheet address verification

r[spreadsheet_address_types.verification] The change MUST publish type-separation, conversion-boundary, A1, range, state-key, header-command, compatibility, focused package, lint, and Cairn evidence.

#### Scenario: Verification proves typed coordinates end to end

r[spreadsheet_address_types.verification.scenario]
- GIVEN spreadsheet core, formula, navigation, event, render, and chrome paths have migrated
- WHEN closeout validation runs
- THEN evidence MUST show row/column and index/count swaps are prevented, conversions fail explicitly, A1 and ranges are correct, existing accepted behavior remains equivalent, and every remaining raw coordinate boundary is classified.
