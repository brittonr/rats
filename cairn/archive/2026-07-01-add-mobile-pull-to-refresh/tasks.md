## Phase 1: Projection core

- [x] [serial] r[mobile_pull_to_refresh.projection_model] Define pure renderer-neutral projection types and helpers for `PullToRefresh`.
- [x] [parallel] r[mobile_pull_to_refresh.projection_model.scenario] Add positive tests where a scroll container is at its start edge and the user drags past the configured refresh threshold before release.
- [x] [parallel] r[mobile_pull_to_refresh.projection_model.validation] Add negative tests where refresh is disabled, the nested scroller is not at its start edge, a non-primary pointer drags, a refresh is already in flight, or the gesture is canceled before arming.

## Phase 2: Meteorite component shell

- [x] [serial] r[mobile_pull_to_refresh.component_shell] Add the Meteorite shell for `PullToRefresh` using projection output and typed intents.
- [x] [parallel] r[mobile_pull_to_refresh.component_shell.scenario] Verify normal rendering, accessible labels, touch-friendly state, and emitted intents for the primary mobile workflow.
- [x] [parallel] r[mobile_pull_to_refresh.component_shell.validation] Verify disabled, stale, malformed, tiny-viewport, and unsupported interaction paths fail safely without mutating accepted application state.

## Phase 3: Showcase and validation

- [x] [serial] r[mobile_pull_to_refresh.showcase_evidence] Add `met-showcase` coverage and docs for ready, active, disabled, invalid, tiny-viewport, and accessibility states.
- [x] [parallel] r[mobile_pull_to_refresh.showcase_evidence.scenario] Document or snapshot the visible mobile behavior so future renderer work can compare against it.
- [x] [serial] [depends:verification] Run focused projection tests, affected Meteorite package checks, `met-showcase` checks, and Cairn validation/gates for `add-mobile-pull-to-refresh`.
