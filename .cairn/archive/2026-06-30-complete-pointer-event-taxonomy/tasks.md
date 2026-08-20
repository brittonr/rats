## Phase 1: Event taxonomy

- [x] [serial] r[pointer_input_routing.full_event_taxonomy] Inventory existing Subwayrat, Ratzilla, Meteorite, and ratcore mouse handling and record each unsupported or renderer-local event kind.
- [x] [serial] r[pointer_input_routing.full_event_taxonomy] Extend the shared pointer event model with coordinate space, phases, buttons, button-state, wheel delta, click count, source, modifiers, and unsupported-kind diagnostics.
- [x] [parallel] r[pointer_input_routing.full_event_taxonomy.scenario] Add positive and negative ratcore tests for click, double-click, context/right-click, hover, drag/update/release, wheel, unsupported buttons, unsupported phases, and unsupported sources.

## Phase 2: Capture lifecycle

- [x] [serial] r[pointer_input_routing.pointer_capture_lifecycle] Add pure pointer-capture lifecycle state or outcome metadata for drag start, captured update, release, cancellation, stale target, disabled target, and hidden target.
- [x] [parallel] r[pointer_input_routing.pointer_capture_lifecycle.scenario] Add positive capture tests and negative stale/disabled/hidden/cancel tests that preserve the previous accepted route state.

## Phase 3: Route outcome classification

- [x] [serial] r[pointer_input_routing.route_action_classification] Extend pointer route outcomes so adapters can distinguish activation, context menu, wheel/scroll, hover, drag start/update/commit/cancel, pass-through, modal capture, and diagnostics.
- [x] [parallel] r[pointer_input_routing.route_action_classification.scenario] Add route classification tests for overlapping hit maps, modal overlays, pass-through regions, disabled regions, and unsupported event classes.

## Phase 4: Validation

- [x] [serial] [depends:verification] Run `./tools/check-workspace.sh ratcore` plus Cairn validation/gates for `complete-pointer-event-taxonomy`, and record any unavailable validation tool as an explicit blocker.
