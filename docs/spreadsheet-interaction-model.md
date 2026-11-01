# Spreadsheet interaction model

`rat-spreadsheet` now provides a local, pure interaction reducer. It does not create a Ratcore spreadsheet contract or claim Meteorite parity.

## Ownership inventory

| Current fact or branch | Canonical owner | Migration action | Compatibility impact | Evidence |
|---|---|---|---|---|
| `grid` values | Spreadsheet domain | Apply typed proposals after validation | Existing `SpreadsheetState` keeps the grid during migration | Proposal and current event tests |
| Formula dependency graph | Spreadsheet domain | Update only during atomic domain proposal handling | No formula language change | Formula and rejection tests |
| Function registry callbacks | Spreadsheet domain | Keep outside `SpreadsheetInteraction` | Existing registry API remains | Source and dependency checks |
| Column validator callbacks | Spreadsheet domain or application | Validate a commit proposal before returning `DomainProposalResult` | Existing validators remain in compatibility state | Validation and rejected-result tests |
| `last_undo` history | Spreadsheet domain | Resolve `Undo` through current history policy | One-level undo remains | Undo proposal and current undo tests |
| Cursor | `SpreadsheetInteraction` | Use typed navigation messages | Current `CursorState` remains for old callers | Navigation tests |
| Selection anchor and range | `SpreadsheetInteraction` | Use `CellAddr` and `CellRange` only | Current selection API remains | Selection and range-bound tests |
| Edit target, text, and cursor | `SpreadsheetInteraction` | Use a bounded `EditDraft` | Current `EditState` remains for old callers | Draft, UTF-8, commit, and cancel tests |
| Formula-bar target and text | `SpreadsheetInteraction` | Use formula-bar edit source and typed target messages | Current formula bar actions remain | Formula-bar tests |
| Pending validation or mutation | `SpreadsheetInteraction` | Match `ProposalId` and `DomainRevision` in result messages | New typed path exposes pending work | Result and stale tests |
| In-memory compatibility clipboard | Existing event adapter | Keep only for existing callers | New code uses clipboard intents and supplied results | Existing clipboard tests |
| System clipboard and permission | Application | Resolve `ClipboardRead` and `ClipboardWrite` intents | No system mechanism enters the crate model | Permission and bounds tests |
| Scroll and visible measurements | Renderer | Store in `SpreadsheetRendererState` | Compatibility render can still update its renderer-only scroll fields | Repeated render test |
| Widths and frozen extents | Renderer | Store beside the interaction model | Existing fields remain during migration | Renderer-state API review |
| Style callback and theme | Renderer | Keep in `SpreadsheetRendererState` or widget style | No callback enters the pure model | Source scan and Clippy |
| Terminal geometry and hit maps | Renderer | Store `SpreadsheetHitTarget` values outside interaction | No geometry enters interaction messages | Source scan |
| Persistence and external commands | Application | Attach current identity, capability, and authorization after intent | No effect is executed by the reducer | Intent-only tests |

## Policy

### Revision and transition policy

Every `SpreadsheetMessage` contains the domain revision observed by its sender. A stale message is rejected and preserves the complete interaction state.

A transition is one of these classes:

- `Accepted`: interaction facts changed or a caller intent was produced.
- `Ignored`: the request was valid but had no effect.
- `Rejected`: the request was stale, out of bounds, in the wrong phase, too large, or mismatched.

Rejected transitions contain the previous complete interaction state. The reducer does not guess another target or repair stale input.

### Typed coordinates and bounds

Messages, drafts, pending work, proposals, results, clipboard requests, and projections use `CellAddr`, `CellRange`, `RowIndex`, `ColumnIndex`, `RowCount`, and `ColumnCount`.

Raw integers occur only inside local checked storage and iteration. The default limits are:

- 1,048,576 bytes in one edit draft;
- 8,388,608 bytes in supplied clipboard content;
- 1,000,000 cells in one range.

A domain must have at least one row and one column for an interaction cursor.

### Edit and formula-bar policy

The caller supplies the current raw cell input when editing starts. The reducer does not read the grid.

Inline and formula-bar edits use the same bounded `EditDraft`. The source remains explicit. Formula-bar target changes require an active formula-bar draft and a valid typed target.

Commit returns `SpreadsheetDomainProposal::CommitCell`. It keeps the draft and records pending identity until the domain owner returns an applied result. Cancellation discards a draft only when no proposal is pending.

Navigation during editing is rejected. The caller must commit or cancel first. This is an intentional typed-path change from implicit commit during some compatibility navigation actions.

### Domain authority policy

The reducer never changes grid values, formulas, dependencies, validators, function callbacks, or undo history.

It returns these proposals:

- `CommitCell` with raw input and typed target;
- `DeleteRange` with a typed inclusive range;
- `Paste` with a typed origin and bounded supplied content;
- `Undo` with the observed revision.

The domain owner must check the current revision, bounds, validation callbacks, formula parser, dependency policy, undo policy, and application policy. It must apply all domain changes atomically or apply none.

An applied result must advance the domain revision. A rejected, stale, or mismatched result preserves the complete interaction state. The caller can cancel pending work explicitly.

### Clipboard policy

Copy returns `ClipboardWrite` with a typed range. The application serializes current domain values and performs the write.

Paste can return `ClipboardRead`, or it can consume explicitly supplied local content. Permission denial, unsupported mechanisms, NUL bytes, carriage returns, excessive bytes, stale revisions, and mismatched request IDs fail closed.

Clipboard content becomes a paste proposal. It does not mutate the grid directly.

### Projection policy

`project_interaction` combines accepted interaction state with immutable `SpreadsheetDomainFacts`. It derives cursor, selection, edit, pending, formula-bar, eligible-action, diagnostic, and invalidation facts.

The projection does not require a Ratatui frame, terminal dimensions, hit maps, style callbacks, or clipboard access. A stale domain snapshot receives `StaleProjection` and cannot enable undo.

### Renderer policy

`SpreadsheetRendererState` owns viewport scrolling, visible measurements, column widths, frozen extents, styles, style callbacks, and hit maps.

The compatibility widget still writes visible row and column measurements to its compatibility scroll fields. Repeated rendering does not change grid values, cursor, selection, edit draft, or undo state.

## Compatibility path

Existing code can continue to use `SpreadsheetState`, `Action`, `Clipboard`, and `handle_action`.

New code should migrate in this order:

1. Keep authoritative grid, formula, validator, and history state in a domain owner.
2. Create `SpreadsheetInteraction` with the current domain revision and typed dimensions.
3. Keep `SpreadsheetRendererState` beside the interaction state.
4. Convert logical input to `SpreadsheetMessage`.
5. Call `update_interaction` and replace the accepted interaction state.
6. Resolve `SpreadsheetIntent` at the current domain or application boundary.
7. Return `DomainProposalResult` or `ClipboardReadResult` with the same typed identity and revision.
8. Build immutable semantic output with `project_interaction`.
9. Translate projection facts to renderer-owned geometry and presentation.

The old boolean handler remains a compatibility shell. Typed callers no longer use one boolean for changed, unchanged, rejected, and failed behavior.

## Intentional changes

- New navigation does not implicitly commit an edit.
- New commit, delete, paste, and undo paths return proposals instead of mutating the grid.
- New clipboard paths do not read or write a system clipboard.
- New rejected domain results preserve pending interaction state until explicit cancellation.
- New external domain synchronization rejects while edit or proposal work is active.
- New projections diagnose stale domain facts.

The existing compatibility handler retains its current behavior while callers migrate.

## Semantic grid projection

`rat_spreadsheet::project_spreadsheet_semantics` turns accepted compatibility state into a `SemanticSnapshot` with one `Grid` root (`spreadsheet.grid`) and one `GridCell` child per visible cell. The caller supplies the viewport row and column counts; the projection clamps them to the grid and to `MAX_SEMANTIC_CELLS`. The cursor cell is the only node with `selected = true`, empty cells use their A1 address as the accessible name, and every cell carries its collection position. No geometry, clock, focus handle, or renderer state enters the snapshot.

The key map stays the APG/Carbon split already implemented by the compatibility handler: arrows navigate, Enter starts editing, and navigation during edit is rejected; there is no third key map. The projection is the terminal's structured accessibility summary, not a platform accessibility tree.

## Authority boundary

A proposal or clipboard intent is not authorization. Before mutation or an external effect, the receiver must attach its current domain identity, revision, capability, validation policy, and application authorization.

Equal address text, revision integers, or payload strings do not merge identity or authority domains.

## Verification

Focused evidence:

- 100 `rat-spreadsheet` all-feature tests pass;
- strict package Clippy passes for all targets with `--no-deps -D warnings`;
- package-scoped formatting passes;
- stale messages and mismatched results preserve complete interaction state;
- commit, delete, paste, and undo return typed proposals only;
- clipboard denial, malformed input, and size bounds fail closed;
- repeated semantic projection preserves all inputs;
- repeated compatibility rendering preserves grid, cursor, selection, edit, and undo facts;
- the showcase, spreadsheet-address, downstream-authority, dependency, and source-boundary checks pass.

Commands:

```text
./subwayrat/.cargo-check.sh fmt --manifest-path subwayrat/crates/rat-spreadsheet/Cargo.toml -- --check
./subwayrat/.cargo-check.sh test -p rat-spreadsheet --all-features --all-targets
./subwayrat/.cargo-check.sh clippy -p rat-spreadsheet --all-features --all-targets --no-deps -- -D warnings
./tools/check-workspace.sh spreadsheet-addresses
./tools/check-workspace.sh downstream-authority
./subwayrat/.cargo-check.sh test -p rat-showcase --no-run
./subwayrat/.cargo-check.sh tree -p rat-spreadsheet --edges normal
```

The archive receipt also includes the proposal, design, task, spec, and accepted-spec Cairn gates.
