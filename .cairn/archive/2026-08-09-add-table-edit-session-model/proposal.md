## Why

Meteorite `DataTable` stores only the edited cell position in a Dioxus signal. Each input event sends a cell edit callback immediately. Enter and Escape both close the editor, so Escape cannot reliably restore caller data after callbacks mutate controlled rows.

Row indexes can also become stale after data replacement or reorder. A bounded edit-session reducer can define draft, commit, cancel, blur, and stale-target behavior without moving DOM text input into shared logic.

## What Changes

- Define stable table row and column targets, snapshot generation, and a compatibility path for existing index-based rows.
- Add a pure table edit-session model with idle and editing states, original value, draft value, target identity, and policy.
- Add typed messages for begin, draft replacement, commit, cancel, blur, and table snapshot replacement.
- Emit typed commit proposals only after the configured commit action. Do not emit accepted edits for every keystroke.
- Define explicit Enter, Escape, blur, stale target, removed row, removed column, and external update behavior.
- Adapt Meteorite `DataTable` to the reducer while DOM composition, caret, focus, input events, and callbacks remain component-owned.
- Keep the reducer in a Dioxus-free `met-table` core until a second real consumer justifies Ratcore promotion.
- Add plain reducer and mounted component evidence before changing the public compatibility claim.

## Out of Scope

- Moving table data ownership, sorting, filtering, virtualization, persistence, validation providers, or application authorization into the edit session.
- Adapting `rat-spreadsheet` or representing spreadsheet formulas as table cell edits.
- Promoting the reducer to Ratcore without a second consumer and a headless contract review.
- Shared DOM text editing, input method composition, caret state, focus execution, or overlay geometry.
- A universal form, grid, table, editor, or transaction trait.

## Impact

- **Files**: `met-table` pure edit core, Dioxus table adapter, component tests, showcase examples, compatibility documentation, and a new table-edit specification.
- **Dependencies**: no new state framework, async runtime, channel, storage, or validation-provider dependency.
- **Compatibility**: immediate per-keystroke callbacks can change to draft and commit semantics. Existing row vectors need an explicit compatibility adapter.
- **Coordination**: use accepted typed indexes, viewport identities, Dioxus command binding, and downstream authority rules.
- **Testing**: begin, draft, Enter, Escape, blur, stale generation, row and column removal, external updates, callback order, composition boundary, focused package, lint, and Cairn gates.
