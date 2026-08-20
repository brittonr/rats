## Phase 1: Projection core

- [x] [serial] r[mobile_swipeable_list_item.projection_model] Define pure renderer-neutral projection types and helpers for `SwipeableListItem` / `SwipeActions`.
- [x] [parallel] r[mobile_swipeable_list_item.projection_model.scenario] Add positive tests where a list row has leading and trailing actions and the user swipes far enough to reveal then commit one trailing action.
- [x] [parallel] r[mobile_swipeable_list_item.projection_model.validation] Add negative tests where the row is disabled, pointer capture is stale, the swipe reverses direction without actions on that side, travel exceeds configured bounds, or an action disappears before commit.

## Phase 2: Meteorite component shell

- [x] [serial] r[mobile_swipeable_list_item.component_shell] Add the Meteorite shell for `SwipeableListItem` / `SwipeActions` using projection output and typed intents.
- [x] [parallel] r[mobile_swipeable_list_item.component_shell.scenario] Verify normal rendering, accessible labels, touch-friendly state, and emitted intents for the primary mobile workflow.
- [x] [parallel] r[mobile_swipeable_list_item.component_shell.validation] Verify disabled, stale, malformed, tiny-viewport, and unsupported interaction paths fail safely without mutating accepted application state.

## Phase 3: Showcase and validation

- [x] [serial] r[mobile_swipeable_list_item.showcase_evidence] Add `met-showcase` coverage and docs for ready, active, disabled, invalid, tiny-viewport, and accessibility states.
- [x] [parallel] r[mobile_swipeable_list_item.showcase_evidence.scenario] Document or snapshot the visible mobile behavior so future renderer work can compare against it.
- [x] [serial] [depends:verification] Run focused projection tests, affected Meteorite package checks, `met-showcase` checks, and Cairn validation/gates for `add-mobile-swipeable-list-item`.
