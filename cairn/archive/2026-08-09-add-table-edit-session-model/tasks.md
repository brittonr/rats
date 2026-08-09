## Phase 1: Inventory and compatibility

- [x] [serial] r[table_edit_session.inventory] Inventory edit target identity, accepted rows, draft state, callback timing, Enter, Escape, blur, focus, composition, replacement, and authority ownership.
- [x] [parallel] r[table_edit_session.inventory.scenario] Capture current immediate-callback behavior and name each intended compatibility and callback-order change.
- [x] [serial] r[table_edit_session.identity] Define stable row and column targets, table generation, snapshot validation, and the limits of index compatibility.
- [x] [parallel] r[table_edit_session.identity.scenario] Test duplicates, missing targets, stale generations, reorder, removal, and compatibility-adapter cancellation.

## Phase 2: Pure edit session

- [x] [serial] r[table_edit_session.model] Add idle and editing state with target, original value, draft value, generation, and close policy.
- [x] [parallel] r[table_edit_session.model.scenario] Test valid construction and malformed, oversized, stale, disabled, and missing-target states.
- [x] [serial] r[table_edit_session.reducer] Add begin, draft, commit, cancel, blur, and snapshot-replacement messages with typed proposals and diagnostics.
- [x] [parallel] r[table_edit_session.reducer.scenario] Test Enter commit, Escape cancel, blur policy, unchanged draft, rejected commit, replacement, and preserved caller data.

## Phase 3: Meteorite adapter

- [x] [serial] r[table_edit_session.adapter] Adapt `DataTable` to the pure reducer and separate draft observation from committed edit callbacks.
- [x] [parallel] r[table_edit_session.adapter.scenario] Test DOM event to message conversion and proposal to callback conversion for accepted and rejected paths.
- [x] [parallel] r[table_edit_session.text_boundary] Keep composition, caret, selection, autofocus, focus, and DOM event lifetime outside the reducer.
- [x] [parallel] r[table_edit_session.text_boundary.scenario] Prove that uncommitted composition and stale input cannot emit a commit proposal.
- [x] [parallel] r[table_edit_session.ordering] Test reducer dispatch, proposal, callback, caller commit, rerender, blur, and close order in a mounted component.

## Phase 4: Authority and promotion

- [x] [parallel] r[table_edit_session.authority] Prove that commit remains a typed proposal and that the caller owns validation, authorization, data mutation, persistence, and effects.
- [x] [parallel] r[table_edit_session.authority.scenario] Prove that stale, removed, disabled, or unauthorized targets cause no application mutation through the component core.
- [x] [serial] r[table_edit_session.promotion] Keep the reducer in `met-table` until a second consumer and follow-up Cairn justify Ratcore promotion.
- [x] [serial] r[table_edit_session.verification] Publish compatibility and mounted evidence. Run focused formatting, tests, lint, dependency checks, and Cairn gates.
