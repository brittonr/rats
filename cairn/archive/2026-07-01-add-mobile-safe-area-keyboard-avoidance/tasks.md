## Phase 1: Projection core

- [x] [serial] r[mobile_safe_area.projection_model] Define pure renderer-neutral projection types and helpers for `SafeArea` and `KeyboardAvoidingView`.
- [x] [parallel] r[mobile_safe_area.projection_model.scenario] Add positive tests where a mobile viewport has top and bottom safe insets and the virtual keyboard opens while a focused form field remains visible.
- [x] [parallel] r[mobile_safe_area.projection_model.validation] Add negative tests where safe-area inputs are negative, inverted, larger than the viewport, disabled for requested edges, or paired with a zero-sized viewport.

## Phase 2: Meteorite component shell

- [x] [serial] r[mobile_safe_area.component_shell] Add the Meteorite shell for `SafeArea` and `KeyboardAvoidingView` using projection output and typed intents.
- [x] [parallel] r[mobile_safe_area.component_shell.scenario] Verify normal rendering, accessible labels, touch-friendly state, and emitted intents for the primary mobile workflow.
- [x] [parallel] r[mobile_safe_area.component_shell.validation] Verify disabled, stale, malformed, tiny-viewport, and unsupported interaction paths fail safely without mutating accepted application state.

## Phase 3: Showcase and validation

- [x] [serial] r[mobile_safe_area.showcase_evidence] Add `met-showcase` coverage and docs for ready, active, disabled, invalid, tiny-viewport, and accessibility states.
- [x] [parallel] r[mobile_safe_area.showcase_evidence.scenario] Document or snapshot the visible mobile behavior so future renderer work can compare against it.
- [x] [serial] [depends:verification] Run focused projection tests, affected Meteorite package checks, `met-showcase` checks, and Cairn validation/gates for `add-mobile-safe-area-keyboard-avoidance`.
