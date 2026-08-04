## Phase 1: Inventory and role definitions

- [x] [serial] r[value_role_types.inventory] Inventory the distinct semantic roles sharing a primitive in `rat-outline`, `ratcore::search`, `rat-table`, `met-table`, `rat-agenda`, `rat-tags`, and `rat-nodegraph`, and classify renderer/local, DTO, and ingestion boundaries.
- [x] [serial] r[value_role_types.roles] Define the thin opaque nominal types, named primitive adapters, and fallible constructors only where an invariant exists (`HeadingLevel`, `SourceLine`); confirm no blanket or generic cross-role conversion is introduced.
- [x] [parallel] r[value_role_types.boundary] Capture accepted behavior (outline structure, fuzzy ordering, table edits, agenda items, nodegraph interactions) and downstream call sites before migration.

## Phase 2: rat-outline roles

- [x] [serial] r[value_role_types.outline] Migrate `HeadingInfo` to `OutlineLine`/`HeadingLevel` and replace `heading_idx` with `HeadingIndex` across index build, promote/demote/move, fold, and state/scroll APIs without changing buffer text or structure.
- [x] [parallel] r[value_role_types.outline.scenario] Add role-separation, promote-at-level-one rejection, move range arithmetic, fold cycle, and scroll/state round-trip evidence.

## Phase 3: Scored-match roles

- [x] [serial] r[value_role_types.scored_match] Split `ScoredMatch::index` into `CandidateIndex` and `positions` into `Vec<MatchOffset>` through the fuzzy/completion/palette/prompt paths, preserving score order and the committed `i32` score.
- [x] [parallel] r[value_role_types.scored_match.scenario] Add candidate-ordering, grouped-ranking, offset-rendering, and candidate-index-vs-text-offset routing evidence.

## Phase 4: Table row/column roles

- [x] [serial] r[value_role_types.table] Migrate `rat-table` and `met-table` selection, counts, and edit targets to distinct typed row/column roles, replacing the raw `(row, col)` edit tuple.
- [x] [parallel] r[value_role_types.table.scenario] Add row-vs-column edit routing, typed edit target, count/position argument, and checked conversion evidence across both renderer stacks.

## Phase 5: Agenda and priority ingestion

- [x] [serial] r[value_role_types.agenda] Add `AgendaItemId`, shared nonzero-aware `Priority` (replacing `Option<char>` and the tag `Cycler` cookie vector), and nonzero `SourceLine`, typed only at ingestion with the source boundary left raw and unwritten.
- [x] [parallel] r[value_role_types.agenda.scenario] Add empty-id, zero-source-line, and invalid-priority rejection evidence confirming the source item is unchanged and nothing is shadow-persisted.

## Phase 6: Nodegraph coordinate roles

- [x] [serial] r[value_role_types.nodegraph] Wrap canvas and screen coordinates in drag, bounds, hit-test, and snap paths with distinct typed coordinates, leaving renderer-local paint/layout arithmetic primitive.
- [x] [parallel] r[value_role_types.nodegraph.scenario] Add hit-test, drag-snap, bounds, and canvas-vs-screen separation evidence preserving existing results.

## Phase 7: Compatibility, audit, and verification

- [x] [serial] r[value_role_types.boundary] Add named checked primitive adapters and update docs/examples; avoid broad conversions that re-merge roles.
- [x] [parallel] r[value_role_types.inventory] Audit remaining primitive coordinates, identities, and offsets and classify renderer geometry, local iteration, raw DTO compatibility, or documented ingestion conversion.
- [x] [serial] r[value_role_types.verification] Run focused per-package formatting/tests, strict package lint, downstream showcase compilation, metadata/hygiene, and Cairn gates; publish role-separation, conversion, per-domain behavior, compatibility, and audit evidence.
