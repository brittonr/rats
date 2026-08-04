## Why

Several reusable crates still let one primitive stand in for multiple distinct meanings, so a value can cross a module boundary and be used in the wrong role without a compiler error. The established Ratcore convention (see `type-docking-identities`, `type-spreadsheet-addresses`, `introduce-validated-value-types`, and `make-text-selection-cell-aware`) is to give each semantic role its own nominal type and to keep plain primitives only at named ingestion/projection/local-arithmetic boundaries.

The highest-value gaps today, in the same family but not yet covered:

- `rat-outline` keeps a buffer **line**, a heading **level**, and an **index into the heading vector** as three interchangeable `usize` values in one struct and across promote/demote/move/search operations.
- `ratcore::search::ScoredMatch` returns a candidate **index** and a list of **byte offsets inside the matched text** as the same `usize`, so a text offset can be consumed where a candidate-list position is expected, and vice-versa.
- `rat-table` / `met-table` keep row and column selections and edit coordinates as raw `usize` (including a `(row, col)` tuple), the exact swap the spreadsheet crate already prevents with `ColumnIndex`/`RowIndex`.
- `rat-agenda::AgendaItem` and `rat-tags::priority` expose an untyped `id: String`, `priority: Option<char>`, `tags`, and `source_line: Option<usize>` at a data-source boundary.
- `rat-nodegraph` distinguishes node/port identity, but drag/selection events and bounds still carry canvas `x`/`y` and screen coordinates as interchangeable `i32`/`u16`.

Typing these roles makes mismatches fail at compile time, gives each role explicit conversion and bounds policy, and documents the boundary where raw renderer/local values are intentionally allowed.

## What Changes

- Add thin, opaque nominal types for the distinct roles that currently share a primitive, following the existing `coordinate!`/newtype convention used by `rat-selection` and `rat-spreadsheet`.
- `rat-outline`: separate `OutlineLine`, `HeadingLevel` (1-based, nonzero), and `HeadingIndex` for buffer lines, heading depth, and heading-vector positions; thread them through the index build, promote/demote/move, fold, and state APIs while preserving buffer text and displayed structure.
- `ratcore::search`: split `ScoredMatch::index` (candidate position) and `positions` (byte offsets within matched text) into distinct `CandidateIndex` and `MatchOffset` types; expose them from `ratcore::fuzzy` while keeping the score representation unchanged.
- `rat-table` / `met-table`: give row and column selection/count/edit roles typed identities where they cross public or state boundaries, replacing the raw `(row, col)` edit tuple.
- `rat-agenda` / `rat-tags`: add `AgendaItemId`, a shared `Priority` (replacing `Option<char>` and the `Cycler` `Vec<char>`), and a nonzero `SourceLine`; type these on **ingestion** at the data-source boundary, never shadow-persisting or editing source-owned state.
- `rat-nodegraph`: wrap cross-module canvas and screen coordinates in distinct `CanvasPoint`/axis types in events and bounds; leave renderer-local paint arithmetic primitive.
- Preserve accepted behavior, scope out renderer-local geometry and raw DTO/wire formats, and classify every remaining primitive as a named raw or local boundary.

## Out of Scope

- A generic units or primitive-comprehensiveness framework; this change targets the enumerated high-value roles only.
- Rewriting `rat-outline` folding/subtree semantics, fuzzy scoring math, table storage layout, agenda persistence/wire DTOs, or nodegraph layout algorithms.
- Wrapping renderer-local paint loops, terminal cell geometry, slice-iteration counters, or the existing `rat-editor` cursor arithmetic.
- Changing agenda/table text, outline syntax, A1/JSON wire formats, or the fuzzy/scoring results on the wire.
- New row/column insertion semantics in tables beyond typing existing intents.

## Impact

- **Files**: `rat-outline` (index/structure/state/action/fold/render), `ratcore` (search/fuzzy matching and completion), `rat-table` and `met-table` (grid/state/edit/render), `rat-agenda` and `rat-tags` (types/priority/filter/editor), `rat-nodegraph` (model/view), and the focused showcase/docs.
- **API compatibility**: public accessors gain typed returns/arguments with named primitive adapters (e.g. `from_zero_based_*`, `at_text_offset`); direct primitive field construction is replaced with documented conversion.
- **Behavior**: accepted outline structure, fuzzy ordering, table edits, agenda date/time filtering, and nodegraph operations remain equivalent; mis-role swaps stop compiling; impossible heading levels, text offsets, and canvas/screen mixes fail deterministically.
- **Testing**: compile-fail/role-separation cases, conversion boundaries, outline promote/demote/move/fold round trips, fuzzy ordering with offsets, table row/column edit routing, agenda ingestion, nodegraph hit-test boundaries, focused package/showcase checks, and Cairn gates.
