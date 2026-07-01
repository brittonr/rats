## Phase 1: Built-in classification

- [x] [serial] r[ratatui_integration.builtin_widget_coverage] Classify Ratatui built-in widget families as pass-through, showcase-only, wrap-now, renderer-owned, unsupported, or needs-evidence.
- [x] [parallel] r[ratatui_integration.builtin_widget_coverage.scenario] Add positive coverage rows for data visualization, canvas/drawing, calendar/date, decoration, scrolling/progress, and branding/demo families.
- [x] [parallel] r[ratatui_integration.builtin_widget_coverage.validation] Add negative rows or diagnostics for missing wrapper decisions, missing showcase evidence, empty data, invalid data ranges, and tiny geometry.

## Phase 2: Showcase coverage

- [x] [serial] r[ratatui_integration.builtin_widget_coverage] Add `rat-showcase` coverage for selected Ratatui built-ins without creating wrappers unless value-added behavior is specified.
- [x] [parallel] r[ratatui_integration.builtin_widget_coverage.scenario] Verify normal demo states render deterministic labels, data, axes, gauges, canvas shapes, calendar dates, and decoration examples.
- [x] [parallel] r[ratatui_integration.builtin_widget_coverage.validation] Verify empty datasets, tiny areas, invalid bounds, missing labels, and unsupported features degrade with no panic or stale state.

## Phase 3: Validation

- [x] [serial] [depends:verification] Run focused `rat-showcase` checks, wrapper tests if added, docs updates, local Cairn structure checks, and Cairn validation/gates when the CLI is available.
