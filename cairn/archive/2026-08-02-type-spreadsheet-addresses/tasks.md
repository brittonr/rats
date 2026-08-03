## Phase 1: Coordinate inventory and baseline

- [x] [serial] r[spreadsheet_address_types.inventory] Inventory logical row/column indexes, counts, addresses, ranges, validator/width/frozen keys, cursor/selection state, formula dependencies, paste offsets, header targets, public `u64`, internal `usize`, and renderer `u16` conversion points.
- [x] [serial] r[spreadsheet_address_types.index_types] Define zero-based opaque row/column indexes and counts, checked primitive conversion, host representation, traits, errors, and explicit exceptions for local render/vector indexes.
- [x] [parallel] r[spreadsheet_address_types.compatibility] Capture public constructors/fields, A1 behavior, accepted header commands, out-of-range diagnostics, formula/range behavior, and downstream examples before migration.

## Phase 2: Address and range core

- [x] [serial] r[spreadsheet_address_types.cell_address] Migrate `CellAddr` to typed private components with constructors/accessors and update grid/formula consumers without changing zero-based operational semantics.
- [x] [parallel] r[spreadsheet_address_types.cell_address.scenario] Add type-separation, equality/hash, checked construction, grid get/set/growth, and row/column swap evidence.
- [x] [serial] r[spreadsheet_address_types.a1] Implement checked general A1 parsing/display for arbitrary supported multi-letter columns and typed malformed/overflow errors.
- [x] [parallel] r[spreadsheet_address_types.a1.scenario] Add known, malformed, one-based row, large-column, overflow, and parse/display round-trip tests.
- [x] [serial] r[spreadsheet_address_types.range] Add explicit normalized/ordered `CellRange` construction and migrate formula, selection, summary, and iteration paths.
- [x] [parallel] r[spreadsheet_address_types.range.scenario] Test reversed axes, single-cell, row-major order, empty-grid use, representational overflow, and operation-level out-of-grid handling.

## Phase 3: State and chrome migration

- [x] [serial] r[spreadsheet_address_types.state_keys] Migrate grid/state dimensions, cursor and selection coordinates, validators, column-width keys, frozen extents, formula dependencies, and paste offsets to typed indexes/counts where they cross module or public boundaries.
- [x] [parallel] r[spreadsheet_address_types.state_keys.scenario] Test validator routing, width updates, frozen rows/columns, navigation, paste, dependency recalculation, and checked external/internal conversion.
- [x] [serial] r[spreadsheet_address_types.header_target] Replace header kind/index request and intent pairs with `HeaderTarget::Row` or `HeaderTarget::Column` and derive renderer labels from the typed target.
- [x] [parallel] r[spreadsheet_address_types.header_target.scenario] Test row/column select, column-only resize, insert/delete/clear/freeze/unfreeze, out-of-grid targets, unsupported command/axis pairs, and unchanged-state rejection.

## Phase 4: Compatibility and verification

- [x] [serial] r[spreadsheet_address_types.compatibility] Add named checked primitive migration helpers and deprecations, update examples/docs, and avoid broad conversions that make rows, columns, counts, and indexes interchangeable again.
- [x] [parallel] r[spreadsheet_address_types.boundary] Audit remaining public and cross-module raw spreadsheet coordinates and classify renderer geometry/local iteration exceptions.
- [x] [serial] r[spreadsheet_address_types.verification] Run focused formatting, `rat-spreadsheet`, formula/navigation/event/render/chrome tests, `rat-showcase`, metadata, hygiene/quality, and Cairn checks; publish type-separation, A1, range, conversion, diagnostic, and compatibility evidence.
