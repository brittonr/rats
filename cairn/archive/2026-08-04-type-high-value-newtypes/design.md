# High-value value-type roles design

## Context

Ratcore and the reusable `rat-*`/`met-*` crates have already adopted nominal value types at several boundaries (`PanelId`/`DockNodeId`, spreadsheet `RowIndex`/`ColumnIndex`/counts, selection `VisualRowIndex`/`GraphemeBoundary`, and the `validated-value-types` inventory). Those changes converge on one rule: a value that has a distinct meaning and crosses a public or module boundary must not be represented by the same primitive as a value with a different meaning.

The five gaps in this change all share the same shape: one primitive is doing double (or triple) duty, and the only thing separating the roles is a field name. The roles are consumed by real cross-module logic, so a caller can already feed, for example, a text byte-offset where a candidate-list position is expected, or a heading level where a buffer line is expected. Because each domain is a self-contained, pure-logic slice with no wire format, the thin newtype (rather than a full validated-value framework) is the right tool.

## Decisions

### 1. Prefer thin nominal wrappers; add validation only where an invariant exists

**Choice:** Introduce opaque `Copy`/`Eq`/`Hash`/`Order` wrappers with named primitive accessors and `TryFrom` where a pre-condition exists. Require fallible construction only where a role actually carries an invariant: `HeadingLevel` (nonzero, 1-based), `SourceLine` (nonzero); all remaining roles (candidate position, text offset, row/column index, canvas/screen coordinate) are thin role markers whose backing values enter through named limits or checked conversions.

**Rationale:** The Rust-by-Example newtype idiom's main win here is type safety between roles, not bounds checking. Over-validating every coordinate adds ceremony without protecting an invariant.

### 2. Never reintroduce cross-role conversion

**Choice:** No blanket `From<usize>`/`From<i32>` and no single generic "index" type that both roles accept. Each role supports only the conversions that are already valid (for example a table row index converts to its backing `usize` for checked slice access, but never to a column). Compile-fail fixtures prove role swaps do not compile.

**Rationale:** A generic index type would re-merge the roles this change exists to separate, which is the exact regression the spreadsheet/docking changes guard against.

### 3. `rat-outline` splits three currently-shared roles

**Choice:** `HeadingInfo` carries `OutlineLine` (buffer line), `HeadingLevel` (1-based depth), and `heading_idx` is replaced with `HeadingIndex` (position in the heading vector). Promote/demote/move/fold and `current_heading_idx` consume the typed roles; `subtree_range` derives typed ranges from `OutlineLine`. Buffer text and syntax parsing stay unchanged; parsing feeds `from_parsed` which converts a raw parsed level into a validated `HeadingLevel`.

**Rationale:** `structure.rs` already mixes `headings[heading_idx].level` with `hi.line` and range arithmetic in the same expressions, so the swap risk is real and co-located.

### 4. `ratcore::search::ScoredMatch` separates candidate position from text offset

**Choice:** `ScoredMatch::{index, positions}` become `CandidateIndex` and `Vec<MatchOffset>`. `ratcore::fuzzy::fuzzy_score` computes offsets in character/byte terms and returns them as `MatchOffset` values. Candidate-list indexing and text-offset highlighting therefore consume different types, and conversion to a raw offset for rendering happens only at a named adapter.

**Rationale:** `index` (position among candidates) and `positions` (offsets within one matched string) are conceptually opposite scopes; sharing `usize` invites indexing the candidate list with a text position.

### 5. `rat-table` / `met-table` separate row and column roles

**Choice:** Selection/count and edit coordinates use typed `TableRowIndex`/`TableColumnIndex` (or reuse a shared row/column role type) at public and state boundaries. The raw editing tuple `(row, col)` becomes a typed edit target. Local render-loop indexing of `columns`/`rows` vectors stays `usize`.

**Rationale:** The spreadsheet crate already prevents row/column swaps; the table crates must not remain the exception for the same operation.

### 6. `rat-agenda` / `rat-tags` type only at the ingestion boundary

**Choice:** Add `AgendaItemId`, `Priority` (replacing `Option<char>` and `Cycler`'s `Vec<char>`), and nonzero `SourceLine`. The `AgendaDataSource` trait keeps consuming/returning source-shaped items; Ratcore (or the adapter) validates and wraps source fields into typed items only when entering application state. Empty IDs, unset/lowercase-priority cookies, and zero source lines fail validation instead of entering typed state. No source file/line or priority text is written back or shadow-persisted.

**Rationale:** Agenda is a downstream data-source boundary. Per the downstream-application-authority rule, Ratcore must not own, repair, or persist externally authoritative identity; it consumes a fresh snapshot and types it once inside its own projection.

### 7. `rat-nodegraph` scopes coordinate typing to cross-boundary events/bounds

**Choice:** Wrap canvas and screen coordinates in distinct `CanvasPoint`/axis (or a single nominal canvas coordinate) types for `NodeMoved`, drag state, `NodeBounds`, and hit-testing/snap paths. Renderer-local paint and layout loops continue to use `i32`/`u16` geometry without wrapping.

**Rationale:** Mixing canvas `i32` with screen `u16` is a real bug class in the existing `view.rs` call sites, but every local arithmetic site is out of scope to avoid noise.

### 8. Name conversion adapters and classify raw exceptions

**Choice:** Every wrapper exposes a named adapter that spells out its scale/role (for example `at_text_offset`, `from_zero_based_backing`, `to_canvas_i32`). A closeout audit classifies each remaining primitive as renderer geometry, local iteration, storage/DTO compatibility, or a validated ingestion conversion with explicit unit/bounds policy.

**Rationale:** Raw values are only ever explicit at a named seam; following the `validated-value-types` naming rule prevents silent cross-role recovery via generic conversions.

## Validation strategy

- Compile-fail or signature fixtures proving outline line/level/index, candidate-index/text-offset, table row/column, and canvas/screen roles cannot be exchanged.
- Outline: index build, promote/demote bounds (level cannot move below 1), move range arithmetic, fold cycle, and state/scroll round trips with typed roles.
- Scored match: fuzzy ordering, grouped ranking, offset rendering, and candidate-index vs text-offset routing.
- Tables: row vs column edit routing, typed edit target, selection/count argument typing, and checked conversion boundaries.
- Agenda/priority: empty-id, zero-source-line, and invalid-priority rejection at ingestion; source text unchanged; typed filtering/display.
- Nodegraph: hit-testing, drag snap, and bounds behavior with typed canvas/screen coordinates.
- Focused package tests, downstream showcase compile, strict package lint, metadata/hygiene, and Cairn gates.

## Risks / Trade-offs

- The outline move/promote code is the most arithmetic-heavy consumer; mechanical role typing must not change buffer text or subtree ranges, so behavioral tests must precede the migration.
- `AgendaItemId`/`Priority` wrapping changes public accessor signatures and can be a source break for downstream agenda consumers; provide named ingestion helpers and keep the source boundary raw.
- `ratcore::search` types appear in completion/palette/fuzzy paths used by both renderer stacks; keep the backing `i32` score and stable ordering, and expose named adapters at projection boundaries.
- Table crates already vary between renderer stacks; a shared role type, if added, must stay dependency-light and not pull a sibling renderer into the other stack.
- Over-eager validation on marker-only roles adds noise; validate only where an invariant exists (heading level, source line) and keep the rest thin.
