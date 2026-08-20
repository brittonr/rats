# High-value value-type roles

Closeout evidence for the `type-high-value-newtypes` cairn change.
Accepted requirements are in `.cairn/specs/value-role-types/spec.md`;
completed planning and task evidence is archived under
`.cairn/archive/2026-08-04-type-high-value-newtypes/`.

Each value that crosses a public or module boundary must carry its own
semantic role instead of sharing a plain primitive. This document records the
inventory, the typed roles added, the named adapters, and the final audit of
every remaining primitive coordinate, identity, or offset.

## Inventory (r[value_role_types.inventory])

The following distinct semantic roles shared a single primitive and were split
into nominal types:

| Domain | Previously shared primitive | Roles now distinguished |
| --- | --- | --- |
| `rat-outline` | `usize` for buffer line, heading level, and heading-vector position | `OutlineLine`, `HeadingLevel`, `HeadingIndex` |
| `ratcore::search` | `usize` for candidate-list position and per-text match offset | `CandidateIndex`, `MatchOffset` |
| `rat-table` / `met-table` | `usize`/`u64` for row and column selection/scroll and the `(row, col)` edit tuple | `TableRowIndex`, `TableColumnIndex` |
| `rat-agenda` / `rat-tags` | `String` id, `Option<char>`/`Vec<char>` priority, `Option<usize>` source line | `AgendaItemId`, shared `Priority`, `SourceLine` |
| `rat-nodegraph` | `i32` canvas x/y and screen coordinate in events, bounds, drag, hit-test | `CanvasX`, `CanvasY`, `CanvasPoint` |

Every additional primitive already classified as renderer geometry, local
iteration, storage/DTO, or an ingestion conversion is listed in the audit
section below; the shared `Priority` type is defined once in `ratcore` and
consumed by both `rat-agenda` and `rat-tags`.

## Defined roles (r[value_role_types.roles])

All roles are opaque `Copy`/`Eq`/`Hash`/`Order` newtypes with named, scale- or
role-labeled adapters (`from_zero_based`, `from_scaled`, `new_unchecked`,
`from_parsed`, `as_str`, `cookie`, `get`) and **no** blanket `From` cross-role
conversion. Fallible constructors exist only where a real invariant exists:
`HeadingLevel` (1-based, nonzero), `SourceLine` (nonzero), `Priority`
(uppercase cookie), and `AgendaItemId` (non-empty). Marker-only roles are thin.

- `ratcore::search`: `CandidateIndex`, `MatchOffset` (`ratcore::fuzzy`).
- `rat-outline`: `OutlineLine`, `HeadingLevel`, `HeadingIndex`.
- `rat-table`: `TableRowIndex`, `TableColumnIndex`.
- `met-table`: `TableRowIndex`, `TableColumnIndex`.
- `ratcore::priority`: `Priority` (shared).
- `rat-agenda`: `AgendaItemId`, `SourceLine` (uses shared `Priority`).
- `rat-nodegraph`: `CanvasX`, `CanvasY`, `CanvasPoint`.

## Behavior captured before migration (r[value_role_types.boundary])

Accepted behavior was pinned by the existing per-domain test suites before the
typed migration: outline promote/demote/move/fold round trips, fuzzy ordering
and offsets, table row/column routing, agenda date/time filtering and
priorities, and nodegraph hit-test/drag/bounds/snap. Those suites still pass
unchanged after the migration, confirming behavioral equivalence.

## Per-domain scenario evidence

- **Outline** (`rat-outline`): `promote_at_level_one_rejected_through_state`,
  `fold_cycle_and_scroll_round_trip_preserve_structure`,
  `heading_level_is_nonzero_and_one_based`, plus `compile_fail` doctests proving
  a level cannot stand in for a `OutlineLine` or `HeadingIndex`.
- **Scored match** (`ratcore::search`): `candidate_index_is_set_by_caller_after_scoring`,
  `ordering_consumes_score_not_position_role`, `offsets_route_highlighting_not_candidate_access`,
  plus `compile_fail` doctests proving `MatchOffset` cannot index the candidate
  list.
- **Table** (`rat-table` and `met-table`): `row_and_column_roles_stay_distinct_in_routing`,
  row/column `compile_fail` doctests; `met-table` routes cell edits through
  `TableRowIndex`/`TableColumnIndex` instead of a raw `(row, col)` tuple.
- **Agenda / priority** (`rat-agenda`, `rat-tags`): `agenda_identity_and_source_line_validate_at_ingestion`,
  `unsupported_cookie_fails_before_entering_cycle`; empty ids, zero source
  lines, and unsupported cookies fail validation; the source data-source
  boundary stays raw and is never written back or shadow-persisted.
- **Nodegraph** (`rat-nodegraph`): existing `hit_test_*`, `click_selects_node`,
  `arrow_key_nudge`, bounds, and viewport tests pass; canvas/screen roles stay
  distinct via `CanvasX`/`CanvasY` `compile_fail` doctests.

## Remaining-primitive audit (r[value_role_types.inventory])

Every raw coordinate, identity, or offset that remains after the migration is
explicitly classified:

| Raw value | Classification | Owner / boundary | Reason it is not a logical role |
| --- | --- | --- | --- |
| `rat-outline` scroll offset / visible-line indices | renderer/local iteration | `OutlineState::scroll_offset`, `visible_lines` return | display cell selection only, never routed as a heading role |
| `rat-outline` `subtree_range` line slice inside `structure.rs` | local arithmetic | `structure.rs` splice ranges | consumed immediately against the buffer, not a public role |
| `ratcore` fuzzy score `i32` | committed score representation | `ScoredMatch.score` | ordering value kept stable per spec; not an index or offset |
| `rat-table` `row_count()`/`column_count()` `u64`, `DataTableInfo` counts | storage/DTO count | info bar / rendering | aggregate counts, not cell positions |
| `rat-table` local `row_idx`/`col_idx`/`visible_idx` | local iteration | render loop | temporary vector cursor over already-checked bounds |
| `met-table` render `ri`/`ci` cursor | local iteration | grid render loop | enum cursor over `props.rows`/`row` cells |
| `rat-nodegraph` `Graph::Node.x`/`Node.y` `i32`, `layout.rs` geometry | storage / layout arithmetic | model + `auto_layout` | authoritative canvas storage; surfaced as typed `CanvasX`/`CanvasY` only at crossing seams |
| `rat-nodegraph` `EdgeCoords`, `put_char`, `render_box_select` `i32`/`u16` | renderer-local paint | `view.rs` paint helpers | terminal cell geometry consumed solely by the draw loop |
| `rat-nodegraph` `handle_mouse_*` `u16` screen inputs | renderer input | adapter boundary | normalized to typed canvas `CanvasPoint` before crossing into view logic |
| `rat-agenda` `selected_item`, `scroll_offset` | local iteration | `AgendaState` | display/selection cursor within the projected item list |
| `rat-agenda` `FilterSpec` statuses/tags `String` | storage/display | filter spec | equality-only cookie text, not identity |

Raw values are only ever exposed at a named seam; broad implicit conversions
that would re-merge roles are absent.

## Verification (r[value_role_types.verification])

- `tools/check-workspace.sh ratcore` — **pass** (fuzzy `CandidateIndex`/`MatchOffset`, shared `Priority`, doctests incl. `compile_fail`).
- `tools/check-workspace.sh rat-showcase` — **pass** (downstream Subwayrat showcase compile).
- `cargo test --lib` for `rat-outline`, `rat-table`, `rat-agenda`, `rat-tags`, `rat-nodegraph` — **pass**.
- `cargo build -p met-showcase -p meteorite` and `cargo test -p met-command-palette` — **pass** (downstream Meteorite compile).
- `nodegraph_basic`/`interactive` examples fail to compile on a **pre-existing** `ratatui::backend::CrosstermBackend` import issue unrelated to this change (verified against the baseline via `git stash`); the library and its tests compile and pass.
- No broad implicit conversions introduced; cross-role exchange fails at compile time (see `compile_fail` doctests).
