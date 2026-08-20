## Phase 1: Projection core

- [x] [serial] r[mobile_search_bar.projection_model] Define pure renderer-neutral projection types and helpers for `MobileSearchBar`.
- [x] [parallel] r[mobile_search_bar.projection_model.scenario] Add positive tests where the user focuses search, types a query, receives suggestions for that query, selects one suggestion, and then cancels back to the previous route.
- [x] [parallel] r[mobile_search_bar.projection_model.validation] Add negative tests where suggestions belong to an older query, result identifiers are duplicated, the query violates configured length or character policy, empty submit is disallowed, or the keyboard covers the suggestion list.

## Phase 2: Meteorite component shell

- [x] [serial] r[mobile_search_bar.component_shell] Add the Meteorite shell for `MobileSearchBar` using projection output and typed intents.
- [x] [parallel] r[mobile_search_bar.component_shell.scenario] Verify normal rendering, accessible labels, touch-friendly state, and emitted intents for the primary mobile workflow.
- [x] [parallel] r[mobile_search_bar.component_shell.validation] Verify disabled, stale, malformed, tiny-viewport, and unsupported interaction paths fail safely without mutating accepted application state.

## Phase 3: Showcase and validation

- [x] [serial] r[mobile_search_bar.showcase_evidence] Add `met-showcase` coverage and docs for ready, active, disabled, invalid, tiny-viewport, and accessibility states.
- [x] [parallel] r[mobile_search_bar.showcase_evidence.scenario] Document or snapshot the visible mobile behavior so future renderer work can compare against it.
- [x] [serial] [depends:verification] Run focused projection tests, affected Meteorite package checks, `met-showcase` checks, and Cairn validation/gates for `add-mobile-search-bar`.
