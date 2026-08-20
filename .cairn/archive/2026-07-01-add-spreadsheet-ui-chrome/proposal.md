## Why

`rat-spreadsheet` already has the hard spreadsheet core: cell storage, A1 addresses, navigation, inline editing, formulas, validators, selections, copy/paste, column widths, and frozen row/column state. What is missing is the surrounding spreadsheet chrome that makes those capabilities discoverable and efficient: a formula/name bar, selection summaries, and row/column header affordances.

Without those surfaces, users must infer the active cell, raw formula, edit mode, aggregate selection values, and header commands from the grid body alone. That slows down real spreadsheet workflows and hides existing state that the widget already maintains.

## What Changes

- Add renderer-neutral spreadsheet chrome projection logic for active address/range labels, raw cell edit text, edit/selection mode, status summaries, and header affordance state.
- Add formula bar and name box UI for `rat-spreadsheet` that can display and edit the current cell or range target without bypassing existing validation and formula commit behavior.
- Add a selection status bar that summarizes selected cells with deterministic count, numeric count, sum, average, minimum, maximum, and error indicators.
- Add row and column header affordances for whole-row/whole-column selection, column resizing, and command intent projection for insert/delete/clear/freeze actions.
- Add showcase and focused positive/negative tests for normal, editing, selected-range, formula, validation-error, out-of-bounds, and tiny-viewport states.

## Impact

- **Files**: `subwayrat/crates/rat-spreadsheet/src/*`, possible new `chrome`, `status`, `header`, or `summary` modules, `subwayrat/crates/rat-showcase/*`, docs if a user-facing spreadsheet demo changes, and Cairn deltas under `spreadsheet-ui-chrome`.
- **Testing**: pure projection and aggregation tests, formula/name bar commit tests, header hit-test/resize negative tests, showcase compile/smoke checks, and Cairn validation/gates.
