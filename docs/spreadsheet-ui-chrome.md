# Spreadsheet UI chrome

`rat-spreadsheet` now projects and renders the spreadsheet chrome from shared renderer-neutral state. Logical rows, columns, counts, addresses, ranges and header targets use the nominal types documented in `docs/spreadsheet-address-types.md`; raw terminal cells and local loop indexes are not spreadsheet identity.

| State | Visible evidence |
| --- | --- |
| Ready cell | Name box shows the active A1 label and the formula row shows the raw cell text. |
| Editing | Formula row mode changes to `EDIT` and shows the shared edit buffer used by inline editing. |
| Selected range | Name box shows the selected range label and the status row reports total, filled, numeric, sum, average, min, max, error, and non-finite flags. |
| Formula cell | Formula row preserves the leading `=` raw formula while the grid body renders the cached value. |
| Validation or parse rejection | Commit leaves the previous accepted grid value in place and keeps the shared edit buffer active for correction. |
| Resized/frozen headers | Header affordances report `HeaderTarget::Column(ColumnIndex)` or `HeaderTarget::Row(RowIndex)`, typed frozen counts, and select/resize/insert/delete/clear/freeze/unfreeze intents before mutations. Column resize rejects row targets. |
| Tiny viewport | The widget omits chrome rows when there is not enough height for chrome, headers, and at least one body row. |

The ratatui showcase spreadsheet seeds formula-backed total and average cells, frozen headers, resized columns, and enough numeric ranges to exercise the same projection paths covered by `rat-spreadsheet` tests.
