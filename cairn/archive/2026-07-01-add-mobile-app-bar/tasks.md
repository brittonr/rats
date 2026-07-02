## Phase 1: Projection core

- [x] [serial] r[mobile_app_bar.projection_model] Define pure renderer-neutral projection types and helpers for `MobileAppBar` / `TopAppBar`.
- [x] [parallel] r[mobile_app_bar.projection_model.scenario] Add positive tests where a route supplies a back affordance, title, subtitle, primary action, secondary actions, and safe-area inset.
- [x] [parallel] r[mobile_app_bar.projection_model.validation] Add negative tests where the title is missing, action identifiers are duplicated, the active route cannot go back, the viewport is too narrow, or an action is disabled.

## Phase 2: Meteorite component shell

- [x] [serial] r[mobile_app_bar.component_shell] Add the Meteorite shell for `MobileAppBar` / `TopAppBar` using projection output and typed intents.
- [x] [parallel] r[mobile_app_bar.component_shell.scenario] Verify normal rendering, accessible labels, touch-friendly state, and emitted intents for the primary mobile workflow.
- [x] [parallel] r[mobile_app_bar.component_shell.validation] Verify disabled, stale, malformed, tiny-viewport, and unsupported interaction paths fail safely without mutating accepted application state.

## Phase 3: Showcase and validation

- [x] [serial] r[mobile_app_bar.showcase_evidence] Add `met-showcase` coverage and docs for ready, active, disabled, invalid, tiny-viewport, and accessibility states.
- [x] [parallel] r[mobile_app_bar.showcase_evidence.scenario] Document or snapshot the visible mobile behavior so future renderer work can compare against it.
- [x] [serial] [depends:verification] Run focused projection tests, affected Meteorite package checks, `met-showcase` checks, and Cairn validation/gates for `add-mobile-app-bar`.
