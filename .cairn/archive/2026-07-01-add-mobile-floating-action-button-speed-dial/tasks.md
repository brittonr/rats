## Phase 1: Projection core

- [x] [serial] r[mobile_fab_speed_dial.projection_model] Define pure renderer-neutral projection types and helpers for `FloatingActionButton` and `SpeedDial`.
- [x] [parallel] r[mobile_fab_speed_dial.projection_model.scenario] Add positive tests where a primary create action is anchored above bottom navigation and expands into secondary actions without overlapping the safe area.
- [x] [parallel] r[mobile_fab_speed_dial.projection_model.validation] Add negative tests where the primary action is disabled, secondary action identifiers are duplicated, the expanded state has no visible actions, the anchor is offscreen, or a bottom sheet occupies the requested position.

## Phase 2: Meteorite component shell

- [x] [serial] r[mobile_fab_speed_dial.component_shell] Add the Meteorite shell for `FloatingActionButton` and `SpeedDial` using projection output and typed intents.
- [x] [parallel] r[mobile_fab_speed_dial.component_shell.scenario] Verify normal rendering, accessible labels, touch-friendly state, and emitted intents for the primary mobile workflow.
- [x] [parallel] r[mobile_fab_speed_dial.component_shell.validation] Verify disabled, stale, malformed, tiny-viewport, and unsupported interaction paths fail safely without mutating accepted application state.

## Phase 3: Showcase and validation

- [x] [serial] r[mobile_fab_speed_dial.showcase_evidence] Add `met-showcase` coverage and docs for ready, active, disabled, invalid, tiny-viewport, and accessibility states.
- [x] [parallel] r[mobile_fab_speed_dial.showcase_evidence.scenario] Document or snapshot the visible mobile behavior so future renderer work can compare against it.
- [x] [serial] [depends:verification] Run focused projection tests, affected Meteorite package checks, `met-showcase` checks, and Cairn validation/gates for `add-mobile-floating-action-button-speed-dial`.
