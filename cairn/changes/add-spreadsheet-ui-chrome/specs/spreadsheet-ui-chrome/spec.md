# Spreadsheet UI Chrome Specification Delta

## Purpose

Adds spreadsheet chrome surfaces around `rat-spreadsheet` so existing grid, formula, selection, validation, and column state are visible and operable through formula/name bars, selection summaries, and row/column header affordances.

## Requirements

### Requirement: Spreadsheet chrome projection model
r[spreadsheet_ui_chrome.chrome_projection_model] The system MUST derive spreadsheet chrome state through pure renderer-neutral projection helpers that take grid, cursor, selection, edit, scroll, width, frozen-row, frozen-column, and validation inputs and return display labels, raw input text, status summary data, header affordances, and diagnostics without reading terminal buffers or mutating grid state.

#### Scenario: Chrome projection reflects current spreadsheet state
r[spreadsheet_ui_chrome.chrome_projection_model.scenario]
- GIVEN a spreadsheet state with an active cell, a selected range, a formula cell, inline edit mode, custom column widths, and frozen headers
- WHEN the chrome projection is computed
- THEN it returns the active target label, raw value or formula text, edit/selection mode, visible header affordances, status summary inputs, and diagnostics deterministically without requiring a ratatui buffer.

#### Scenario: Malformed chrome projection fails safely
r[spreadsheet_ui_chrome.chrome_projection_model.validation]
- GIVEN a malformed range, an out-of-bounds target, a tiny chrome area, or missing header geometry
- WHEN the chrome projection is computed
- THEN it returns a deterministic diagnostic or hidden/truncated affordance and leaves accepted spreadsheet state unchanged.

### Requirement: Formula bar and name box
r[spreadsheet_ui_chrome.formula_name_bar] The system SHALL provide a spreadsheet name box and formula bar that display the active cell or selected range label and the raw editable cell text, including leading `=` for formulas, while committing edits through the same validation, formula parsing, undo, and dependent recalculation path as inline cell editing.

#### Scenario: Formula bar edits the active formula
r[spreadsheet_ui_chrome.formula_name_bar.scenario]
- GIVEN the active cell contains a formula with a cached display value
- WHEN the user focuses the formula bar, edits the raw formula text, and commits the edit
- THEN the grid stores the updated formula, dependents are recalculated through the existing formula path, undo captures the previous value, and the rendered cell displays the recalculated cached value.

#### Scenario: Formula bar rejects invalid edits safely
r[spreadsheet_ui_chrome.formula_name_bar.validation]
- GIVEN a formula bar edit targets an invalid address, violates a column validator, parses as an invalid formula, or is canceled before commit
- WHEN the edit is resolved
- THEN the previous accepted cell value remains in the grid, dependents are not recalculated from rejected input, and the projection reports a deterministic validation or parse diagnostic.

### Requirement: Selection status summary
r[spreadsheet_ui_chrome.selection_status_summary] The system MUST provide a pure selection summary for the active cell or selected range that reports total cells, non-empty cells, numeric cells, sum, average, minimum, maximum, and error indicators without mutating spreadsheet data.

#### Scenario: Status bar summarizes a mixed range
r[spreadsheet_ui_chrome.selection_status_summary.scenario]
- GIVEN a selected range contains numbers, text, empty cells, formulas with numeric cached values, and formulas with non-numeric cached values
- WHEN the selection summary is computed
- THEN the status data counts all selected cells, counts non-empty cells, aggregates only finite numeric values, reports average from numeric cells, and preserves text/non-numeric cells as non-aggregate content.

#### Scenario: Status summary handles empty and invalid ranges
r[spreadsheet_ui_chrome.selection_status_summary.validation]
- GIVEN the active selection is empty, all selected cells are empty, a selected cell contains an error, a selected number is non-finite, or the requested range extends beyond the current grid
- WHEN the selection summary is computed
- THEN the summary returns deterministic zero or partial aggregates with explicit diagnostics and does not panic, overflow, or read outside the accepted grid.

### Requirement: Header command affordances
r[spreadsheet_ui_chrome.header_command_affordances] The system SHALL expose row and column header affordances for whole-row selection, whole-column selection, column resize handles, and typed command intents for insert, delete, clear, freeze, and unfreeze operations before applying any grid mutation.

#### Scenario: Header interaction emits typed intents
r[spreadsheet_ui_chrome.header_command_affordances.scenario]
- GIVEN the user activates a row header, a column header, a resize handle, or a header command menu item
- WHEN the header interaction is projected
- THEN it emits a typed whole-row selection, whole-column selection, resize, insert, delete, clear, freeze, or unfreeze intent that names the affected row or column and can be handled by the application shell.

#### Scenario: Invalid header interactions fail safely
r[spreadsheet_ui_chrome.header_command_affordances.validation]
- GIVEN a header hit test points outside the grid, a resize request is narrower than the minimum column width, a destructive command targets a missing row or column, or a command is unsupported by the current spreadsheet shell
- WHEN the header interaction is processed
- THEN it clamps, rejects, or reports the operation deterministically and leaves the previous accepted selection, column width, and grid contents unchanged.

### Requirement: Spreadsheet chrome showcase evidence
r[spreadsheet_ui_chrome.showcase_evidence] The system SHOULD include `rat-showcase` evidence for spreadsheet chrome states covering ready mode, edit mode, selected ranges, formula cells, validation errors, resized columns, frozen headers where available, and tiny viewports.

#### Scenario: Showcase demonstrates spreadsheet chrome behavior
r[spreadsheet_ui_chrome.showcase_evidence.scenario]
- GIVEN the showcase spreadsheet example is opened
- WHEN the operator navigates cells, edits through the formula bar, selects a range, triggers a validation error, resizes a column, and opens header commands
- THEN the example visibly demonstrates name box labels, formula text, selection summaries, safe diagnostics, and header affordances using the same shared chrome projection data as the widget tests.
