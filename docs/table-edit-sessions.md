# Table edit sessions

<!-- r[impl table_edit_session.inventory] -->
<!-- r[verify table_edit_session.inventory] -->
<!-- r[verify table_edit_session.inventory.scenario] -->
<!-- r[impl table_edit_session.verification] -->

## Scope

`met-table` owns the first table edit-session reducer. The reducer has no Dioxus, DOM, callback, provider, or effect type.

The caller still owns accepted rows. The reducer owns only the current target, original value, draft value, generation, and close policy.

This change does not alter sorting, filtering, virtualization, persistence, or application authorization. It does not apply to `rat-spreadsheet`.

## Ownership inventory

| Fact or action | Previous owner | Canonical owner | Migration action |
| --- | --- | --- | --- |
| Accepted row values | `DataTableProps::rows` and its caller | Caller | Keep the rows controlled. |
| Edited cell position | Dioxus `editing` signal | `TableEditTarget` in `TableEditModel` | Bind the target to row, column, and generation. |
| Draft text | Browser input and immediate callback | `EditingCell::draft` | Send committed input values through `ReplaceDraft`. |
| Original text | Controlled row property | `EditingCell::original` | Copy it when `Begin` succeeds. |
| Enter | DOM closure | `Commit` message | Return a proposal after reducer dispatch. |
| Escape | DOM closure | `Cancel` message | Close without a proposal. |
| Blur | DOM closure | `Blur` message and policy | Commit by default. Cancel is an explicit policy. |
| Composition and caret | DOM input | Dioxus adapter | Do not send uncommitted composition to the reducer. |
| Focus and autofocus | DOM input | Dioxus adapter | Keep browser focus calls out of the reducer. |
| Row and column identity | Vector position and column key | Caller IDs or compatibility IDs | Cancel positional edits after replacement. |
| Table replacement | Component rerender | Atomic snapshot message | Preserve only a stable, editable, unchanged target. |
| Validation and authorization | Caller | Caller | Recheck current authority before row mutation. |
| Callback execution | Dioxus closure | Dioxus adapter | Run it after the reducer returns a proposal. |
| Persistence and effects | Application | Application | Keep them outside `met-table`. |

## Compatibility changes

Before this change, every `oninput` event called `on_cell_edit`. Enter, Escape, and blur only closed the input.

Now `on_cell_edit` runs only for a changed commit proposal. Enter commits. Escape cancels. Blur follows `TableEditPolicy`.

Use `on_cell_draft` only for draft observation. A draft callback does not accept a row change.

The existing vector API remains available. It derives generation-local row IDs from positions. Any accepted-row replacement changes its generation and cancels the edit.

Callers that need reorder-safe editing must provide `row_ids` and `snapshot_generation`. Column keys are the stable column IDs.

An unchanged commit closes without a callback. Invalid or oversized snapshots disable editing and report `TableSnapshotError`.

## Reducer policy

<!-- r[verify table_edit_session.identity] -->
<!-- r[verify table_edit_session.model] -->
<!-- r[verify table_edit_session.reducer] -->

The snapshot accepts at most 4,096 rows and 256 columns. Each identity accepts at most 256 bytes.

A cell value or draft accepts at most 16 KiB of UTF-8. Snapshot validation rejects the complete snapshot on any invalid fact.

`Begin` requires the current generation and an editable target. `ReplaceDraft` changes only the draft.

`Commit` compares the current accepted value with the original value. A changed accepted value rejects the commit.

A stable replacement preserves an edit only when the same editable cell keeps its accepted value. The default external-update policy cancels other edits.

A positional replacement always cancels an active edit. The reducer never treats one reused vector position as durable identity.

## Browser adapter order

<!-- r[verify table_edit_session.adapter.scenario] -->
<!-- r[verify table_edit_session.text_boundary.scenario] -->
<!-- r[verify table_edit_session.ordering.scenario] -->
<!-- r[verify table_edit_session.authority.scenario] -->

The adapter uses this order for a commit:

1. Convert the DOM event to a semantic message.
2. Run the reducer.
3. Store the returned model.
4. Call `on_cell_edit_proposed`.
5. Call the legacy `on_cell_edit` callback.
6. Let the caller validate and replace its rows.
7. Process the later snapshot replacement.

A blur after Enter sees an idle model. It cannot create a second proposal.

Composition start blocks draft messages. Composition end permits the next committed input value.

The exact Chromium fixture covers Enter commit, Escape cancel, blur commit, composition input, and proposal-before-callback order.

## Evidence

The pre-change baseline command passed 4 tests:

```text
./subwayrat/.cargo-check.sh test -p met-table
```

The focused post-change command passes 15 tests, including a mounted Dioxus callback-order case:

```text
./subwayrat/.cargo-check.sh test -p met-table
./subwayrat/.cargo-check.sh check -p met-table
./subwayrat/.cargo-check.sh clippy -p met-table --all-targets --no-deps -- -D warnings
```

Clippy with dependency linting remains blocked by existing Ratcore errors. The focused `--no-deps` command passes the changed crate.

The browser runtime command builds the WASM fixture and uses direct Chromium automation:

```text
nix develop ./meteorite -c tools/check-browser-accessibility-runtime.sh
```

The browser receipt reports only aggregate outcomes. It contains no draft text, event object, absolute path, credential, or application payload.

Repository traceability coverage remains blocked by its existing scan profile. The profile scans `crates/` and `tools/`, but this workspace stores reusable code elsewhere.

The failed receipt reported 1,605 requirements and zero references. Cairn proposal, design, task, sync, archive, and validation gates still passed.

## Authority and promotion limit

<!-- r[verify table_edit_session.promotion] -->

`CellEditProposed` is not an authorized command. The caller must recheck target identity, revision, editability, permissions, and business rules.

The reducer does not mutate rows. It does not persist data or execute effects.

The reducer remains in `met-table`. Ratcore promotion requires a second consumer, cross-adapter evidence, and a separate Cairn change.
