## Phase 1: Projection core

- [x] [serial] r[mobile_bottom_navigation.projection_model] Define pure renderer-neutral projection types and helpers for `BottomNavigation` / `MobileTabBar`.
- [x] [parallel] r[mobile_bottom_navigation.projection_model.scenario] Add positive tests where a route set includes visible tabs with icons, labels, notification badges, a selected route, and a bottom safe-area inset.
- [x] [parallel] r[mobile_bottom_navigation.projection_model.validation] Add negative tests where the route set is empty, route identifiers are duplicated, the selected route is missing, a hidden route is selected, or a label cannot fit the available width.

## Phase 2: Meteorite component shell

- [x] [serial] r[mobile_bottom_navigation.component_shell] Add the Meteorite shell for `BottomNavigation` / `MobileTabBar` using projection output and typed intents.
- [x] [parallel] r[mobile_bottom_navigation.component_shell.scenario] Verify normal rendering, accessible labels, touch-friendly state, and emitted intents for the primary mobile workflow.
- [x] [parallel] r[mobile_bottom_navigation.component_shell.validation] Verify disabled, stale, malformed, tiny-viewport, and unsupported interaction paths fail safely without mutating accepted application state.

## Phase 3: Showcase and validation

- [x] [serial] r[mobile_bottom_navigation.showcase_evidence] Add `met-showcase` coverage and docs for ready, active, disabled, invalid, tiny-viewport, and accessibility states.
- [x] [parallel] r[mobile_bottom_navigation.showcase_evidence.scenario] Document or snapshot the visible mobile behavior so future renderer work can compare against it.
- [x] [serial] [depends:verification] Run focused projection tests, affected Meteorite package checks, `met-showcase` checks, and Cairn validation/gates for `add-mobile-bottom-navigation`.
