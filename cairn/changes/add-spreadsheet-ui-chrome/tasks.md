## Phase 1: Projection core

- [x] [serial] r[spreadsheet_ui_chrome.chrome_projection_model] Define renderer-neutral spreadsheet chrome projection types for active target labels, raw input text, edit mode, status summary, header affordances, and diagnostics.
- [x] [parallel] r[spreadsheet_ui_chrome.chrome_projection_model.scenario] Add positive projection tests for active cell, selected range, formula cell, inline edit mode, and frozen/header state.
- [x] [parallel] r[spreadsheet_ui_chrome.chrome_projection_model.validation] Add negative projection tests for malformed ranges, out-of-bounds targets, tiny chrome areas, and missing header geometry.

## Phase 2: Formula bar and name box

- [ ] [serial] r[spreadsheet_ui_chrome.formula_name_bar] Add formula bar and name box rendering around the spreadsheet grid while preserving existing inline edit APIs.
- [ ] [serial] r[spreadsheet_ui_chrome.formula_name_bar.scenario] Wire formula bar commits through the existing validator, parser, undo, and dependent recalculation path.
- [ ] [parallel] r[spreadsheet_ui_chrome.formula_name_bar.validation] Verify invalid target labels, rejected validators, parse errors, and canceled edits leave the accepted grid state unchanged.

## Phase 3: Selection status bar

- [ ] [serial] r[spreadsheet_ui_chrome.selection_status_summary] Implement pure selection summary aggregation for active cell and selected ranges.
- [ ] [parallel] r[spreadsheet_ui_chrome.selection_status_summary.scenario] Add positive tests for numeric ranges, mixed text/number selections, formula cached values, and single-cell summaries.
- [ ] [parallel] r[spreadsheet_ui_chrome.selection_status_summary.validation] Add negative tests for empty selections, all-empty ranges, error values, NaN or non-finite numbers, and selections outside the current grid.

## Phase 4: Header affordances

- [ ] [serial] r[spreadsheet_ui_chrome.header_command_affordances] Add row/column header interaction projection for whole-row selection, whole-column selection, resize handles, and command-menu intents.
- [ ] [parallel] r[spreadsheet_ui_chrome.header_command_affordances.scenario] Verify row and column headers emit the expected select, resize, insert, delete, clear, freeze, and unfreeze intents.
- [ ] [parallel] r[spreadsheet_ui_chrome.header_command_affordances.validation] Verify invalid header hit tests, impossible resize widths, out-of-bounds headers, and unsupported destructive commands produce deterministic no-ops or diagnostics.

## Phase 5: Showcase and validation

- [ ] [serial] r[spreadsheet_ui_chrome.showcase_evidence] Add `rat-showcase` coverage for ready, edit, selected range, formula, validation-error, resized-column, and tiny-viewport spreadsheet chrome states.
- [ ] [parallel] r[spreadsheet_ui_chrome.showcase_evidence.scenario] Document or snapshot the user-visible spreadsheet chrome behaviors so future renderer work can compare against them.
- [ ] [serial] [depends:verification] Run focused `rat-spreadsheet` tests, affected `rat-showcase` checks, positive/negative chrome projection tests, and Cairn validation/gates for `add-spreadsheet-ui-chrome`.
