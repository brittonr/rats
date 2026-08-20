## Phase 1: Projection core

- [x] [serial] r[mobile_action_sheet.projection_model] Define pure renderer-neutral projection types and helpers for `ActionSheet`.
- [x] [parallel] r[mobile_action_sheet.projection_model.scenario] Add positive tests where an action sheet opens with grouped normal actions, one destructive action, disabled actions with reasons, and a cancel affordance.
- [x] [parallel] r[mobile_action_sheet.projection_model.validation] Add negative tests where action identifiers are duplicated, every action is disabled, a required cancel action is missing, a destructive action lacks explicit role metadata, or a selected action is no longer present.

## Phase 2: Meteorite component shell

- [x] [serial] r[mobile_action_sheet.component_shell] Add the Meteorite shell for `ActionSheet` using projection output and typed intents.
- [x] [parallel] r[mobile_action_sheet.component_shell.scenario] Verify normal rendering, accessible labels, touch-friendly state, and emitted intents for the primary mobile workflow.
- [x] [parallel] r[mobile_action_sheet.component_shell.validation] Verify disabled, stale, malformed, tiny-viewport, and unsupported interaction paths fail safely without mutating accepted application state.

## Phase 3: Showcase and validation

- [x] [serial] r[mobile_action_sheet.showcase_evidence] Add `met-showcase` coverage and docs for ready, active, disabled, invalid, tiny-viewport, and accessibility states.
- [x] [parallel] r[mobile_action_sheet.showcase_evidence.scenario] Document or snapshot the visible mobile behavior so future renderer work can compare against it.
- [x] [serial] [depends:verification] Run focused projection tests, affected Meteorite package checks, `met-showcase` checks, and Cairn validation/gates for `add-mobile-action-sheet`.
