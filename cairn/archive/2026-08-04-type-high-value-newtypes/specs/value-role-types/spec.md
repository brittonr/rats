# High-value value-type roles specification delta

## Purpose

Defines distinct nominal types for the remaining reusable-crate roles that currently share a primitive: `rat-outline` line/level/index, `ratcore::search` candidate-index/text-offset, `rat-table`/`met-table` row/column, agenda/priority identity, and nodegraph canvas/screen coordinates.

## ADDED Requirements

### Requirement: Value-role inventory

r[value_role_types.inventory] The change MUST inventory the distinct semantic roles currently sharing a primitive in `rat-outline`, `ratcore::search`, `rat-table`, `met-table`, `rat-agenda`, `rat-tags`, and `rat-nodegraph`, and classify each as a logical role to type, a renderer/local value, a storage/wire DTO field, or a named ingestion conversion.

#### Scenario: Roles are classified before migration

r[value_role_types.inventory.scenario]
- GIVEN the target crates contain shared `usize`, `u64`, `char`, `String`, `i32`, and `u16` values
- WHEN the inventory is reviewed
- THEN each cross-module value MUST be classified as a distinct logical role to type, local/renderer geometry, raw DTO wire field, or explicit ingestion conversion, with owner and conversion point recorded.

### Requirement: Nominal role separation with explicit conversion

r[value_role_types.roles] Distinct logical roles MUST be represented by opaque nominal types with no blanket cross-role conversion, no single generic index type, and named primitive adapters that spell out the role or scale at the boundary.

#### Scenario: Role swaps fail to compile

r[value_role_types.roles.scenario]
- GIVEN an API requires a typed role value
- WHEN a caller supplies a value in a different role or relies on an implicit generic index
- THEN the role exchange MUST fail at compile time and only named, scale-labeled adapters MUST expose the raw backing value.

### Requirement: Outline line, level, and index roles

r[value_role_types.outline] `rat-outline` MUST represent a buffer line as `OutlineLine`, a 1-based heading depth as `HeadingLevel`, and a position in the heading vector as `HeadingIndex`, and thread these through index build, promote/demote, move, fold, and state/scroll APIs without changing buffer text or displayed structure.

#### Scenario: Outline roles cannot be interchanged

r[value_role_types.outline.scenario]
- GIVEN heading promote, demote, move, fold, and current-heading operations
- WHEN they consume a line, a level, or a heading index
- THEN the typed role MUST be preserved throughout, promoting a level already at 1 MUST fail deterministically, and feeding a level where a buffer line is expected MUST not compile.

### Requirement: Scored-match candidate index vs text offset

r[value_role_types.scored_match] `ratcore::search::ScoredMatch` MUST expose the candidate-list position as `CandidateIndex` and the byte/character offsets within the matched text as `Vec<MatchOffset>`, with scoring order and the committed `i32` score representation unchanged.

#### Scenario: Offsets cannot index candidates

r[value_role_types.scored_match.scenario]
- GIVEN a fuzzy completion, palette, or prompt path consumes a scored match
- WHEN it orders candidates, groups matches, or highlights matched spans
- THEN candidate ordering MUST consume `CandidateIndex`, text highlighting MUST consume `MatchOffset`, and using a text offset where a candidate-list position is required MUST not compile.

### Requirement: Table row and column roles

r[value_role_types.table] `rat-table` and `met-table` MUST use distinct typed row and column roles for selection, counts, and edit targets across public and state boundaries, replacing the raw `(row, col)` edit tuple while leaving local vector iteration primitive.

#### Scenario: Table edits cannot target the wrong axis

r[value_role_types.table.scenario]
- GIVEN a table cell edit, selection update, or count/position argument
- WHEN the operation routes an edit or selection by coordinate
- THEN row and column roles MUST remain distinct, a column value passed where a row is required MUST not compile, and accepted edits MUST preserve the same logical cells as before.

### Requirement: Agenda and priority identity at ingestion

r[value_role_types.agenda] Agenda and tag roles MUST type identity and priority on ingestion only: `AgendaItemId` for item identity, a shared nonzero-aware `Priority` replacing `Option<char>` and the tag `Cycler` cookie vector, and a nonzero `SourceLine`; source-shaped items MUST remain raw at the data-source boundary and MUST NOT be written back or shadow-persisted.

#### Scenario: Invalid agenda identity is rejected without source mutation

r[value_role_types.agenda.scenario]
- GIVEN a downstream agenda or tag consumer supplies an item id, priority cookie, or source line
- WHEN the value is converted into typed state
- THEN empty ids, zero source lines, and unsupported priority cookies MUST fail validation, the source item MUST be left unchanged, and no repaired or derived identity MUST be persisted to the authoritative source.

### Requirement: Nodegraph canvas and screen coordinate roles

r[value_role_types.nodegraph] `rat-nodegraph` MUST represent canvas and screen coordinates in drag, bounds, hit-test, and snap paths with distinct typed coordinates while leaving renderer-local paint and layout arithmetic primitive.

#### Scenario: Canvas and screen coordinates stay distinct

r[value_role_types.nodegraph.scenario]
- GIVEN node drag, bounds, hit-test, and snap operations
- WHEN a coordinate crosses a public or event boundary
- THEN canvas and screen coordinates MUST retain their typed roles, a screen coordinate used as a canvas coordinate MUST not compile, and existing hit-test and snap results MUST remain equivalent.

### Requirement: Value-role boundary audit and compatibility

r[value_role_types.boundary] The migration MUST preserve accepted behavior, provide named checked adapters where source migration requires them, and produce a closeout audit classifying every remaining primitive coordinate, identity, or offset as renderer geometry, local iteration, raw DTO compatibility, or a documented ingestion conversion.

#### Scenario: Accepted values remain equivalent and exceptions are explicit

r[value_role_types.boundary.scenario]
- GIVEN existing valid outline structure, fuzzy ordering, table edits, agenda items, and nodegraph interactions
- WHEN converted through the migration API
- THEN they MUST identify the same logical structure and results, broad implicit conversions MUST be absent, and every remaining raw value MUST be classified with owner, conversion point, bounds policy, and reason it is not a logical role.

### Requirement: Value-role verification

r[value_role_types.verification] The change MUST publish role-separation, conversion-boundary, per-domain behavior, compatibility, focused package, lint, downstream showcase, and Cairn evidence.

#### Scenario: Verification proves typed roles end to end

r[value_role_types.verification.scenario]
- GIVEN outline, search, table, agenda/tag, and nodegraph paths have migrated
- WHEN closeout validation runs
- THEN evidence MUST show role swaps are prevented, conversions fail explicitly, accepted behavior remains equivalent across both renderer stacks, raw exceptions are classified, and the focused package/lint/showcase/Cairn profiles pass.
