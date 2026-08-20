## Phase 1: Projection core

- [x] [serial] r[mobile_segmented_filter_chips.projection_model] Define pure renderer-neutral projection types and helpers for `SegmentedControl` and `FilterChips`.
- [x] [parallel] r[mobile_segmented_filter_chips.projection_model.scenario] Add positive tests where a segmented control selects one view mode while filter chips toggle multiple active filters with badges and disabled choices.
- [x] [parallel] r[mobile_segmented_filter_chips.projection_model.validation] Add negative tests where option identifiers are duplicated, a required selection is cleared, a selected identifier is missing, a disabled option is toggled, or the chip row cannot fit without configured overflow behavior.

## Phase 2: Meteorite component shell

- [x] [serial] r[mobile_segmented_filter_chips.component_shell] Add the Meteorite shell for `SegmentedControl` and `FilterChips` using projection output and typed intents.
- [x] [parallel] r[mobile_segmented_filter_chips.component_shell.scenario] Verify normal rendering, accessible labels, touch-friendly state, and emitted intents for the primary mobile workflow.
- [x] [parallel] r[mobile_segmented_filter_chips.component_shell.validation] Verify disabled, stale, malformed, tiny-viewport, and unsupported interaction paths fail safely without mutating accepted application state.

## Phase 3: Showcase and validation

- [x] [serial] r[mobile_segmented_filter_chips.showcase_evidence] Add `met-showcase` coverage and docs for ready, active, disabled, invalid, tiny-viewport, and accessibility states.
- [x] [parallel] r[mobile_segmented_filter_chips.showcase_evidence.scenario] Document or snapshot the visible mobile behavior so future renderer work can compare against it.
- [x] [serial] [depends:verification] Run focused projection tests, affected Meteorite package checks, `met-showcase` checks, and Cairn validation/gates for `add-mobile-segmented-control-filter-chips`.
