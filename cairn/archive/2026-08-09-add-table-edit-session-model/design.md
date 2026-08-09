## Context

Meteorite `DataTable` keeps `Option<(TableRowIndex, TableColumnIndex)>` in a signal. The input value comes from controlled row properties. Each `oninput` callback reports a new value. Enter, Escape, and blur clear the editing signal.

This design has no authoritative draft. The component cannot distinguish commit from cancel after the caller applies an input callback.

## Decisions

### 1. Keep the first reducer in `met-table`

**Choice:** The pure edit-session module has no Dioxus types, but it remains in `met-table` for the first pilot.

A later Cairn can move a proven family contract to Ratcore after a second consumer exists.

**Rationale:** One renderer does not justify a cross-renderer public core.

### 2. Use stable, generation-bound targets

**Choice:** An edit target contains table generation, stable row identity, and stable column identity. The table snapshot validates uniqueness and target existence.

The existing vector API receives a documented compatibility adapter. The adapter generates only session-local identities and cancels edits when replacement can change positional meaning.

**Rationale:** Row and column indexes can target different data after reorder or replacement.

### 3. Model draft and accepted data separately

**Choice:** The edit model is idle or editing. Editing state stores target, original text, draft text, source generation, and policy.

The table data remains caller-controlled. The edit session does not mutate a row.

**Rationale:** Cancel requires a draft that is separate from accepted caller data.

### 4. Return commit proposals

**Choice:** `Commit` returns `CellEditProposed` with target, original value, draft value, and source generation. The caller validates and applies the proposal.

The component reports no accepted edit during draft replacement. Optional draft observation uses a different callback and cannot be treated as a commit.

**Rationale:** Keystrokes are not application transactions.

### 5. Define close policy

**Choice:** Policy defines whether blur commits or cancels. Enter requests commit. Escape always cancels and returns no commit proposal.

A rejected or unchanged commit follows documented close and diagnostic policy. Callback execution occurs after reducer dispatch returns.

**Rationale:** Current Enter and Escape behavior is indistinguishable at the state boundary.

### 6. Handle external replacement atomically

**Choice:** Snapshot replacement preserves an edit only when generation policy and stable target identity prove that the same cell remains. Otherwise, it cancels or rejects according to explicit policy.

Removed or disabled targets cannot commit. Stale completion preserves caller data and returns a deterministic diagnostic.

**Rationale:** Controlled data can change while the editor is open.

### 7. Keep DOM text mechanics local

**Choice:** The adapter owns input method composition, caret, selection, autofocus, focus movement, DOM event order, and input elements.

Only committed text from a valid input event becomes `ReplaceDraft`. Uncommitted composition does not enter the reducer.

**Rationale:** Browser text control behavior is not table domain state.

### 8. Preserve application authority

**Choice:** A commit proposal is a component intent. The caller must validate current row identity, revision, editability, permissions, and business rules.

The reducer stores no callback and executes no persistence or downstream command.

**Rationale:** Table interaction cannot become a second application writer.

## Validation Strategy

- Test construction, begin, draft, unchanged draft, Enter, Escape, blur, commit rejection, and cancel.
- Test duplicate identities, stale generations, row and column removal, reorder, and snapshot replacement.
- Test dispatch, callback, caller commit, and rerender order in the mounted adapter.
- Test composition and focus facts at the Dioxus edge without adding them to the reducer.
- Run focused formatting, package tests, lint, dependency checks, mounted checks, and Cairn gates.

## Risks

- Commit-only callbacks change current behavior. The component needs a migration note and a compatibility decision.
- Stable row IDs add public API weight. Index compatibility must remain clearly weaker and session-local.
- Blur order differs across browsers. Mounted evidence must use the supported browser scope and must not imply universal behavior.
