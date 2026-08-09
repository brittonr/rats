## Phase 1: Inventory and policy

- [x] [serial] r[date_picker_model.inventory] Inventory selected, active, displayed, today, week-start, navigation, external-sync, focus, projection, callback, and renderer ownership.
- [x] [parallel] r[date_picker_model.inventory.scenario] Record the exact calendar pilot and keep time input, ranges, recurrence, locale, and timezone work outside the claim.
- [x] [serial] r[date_picker_model.policy] Define selection authority, navigation, month clamping, bounds, external replacement, confirm, cancel, and display synchronization policy.
- [x] [parallel] r[date_picker_model.policy.scenario] Capture baseline behavior and name each intended callback-order, keyboard, accessibility, or visible change.

## Phase 2: Shared date-picker contract

- [x] [serial] r[date_picker_model.model] Add active, displayed, selected, today, bounds, week-start, generation, and explicit policy state with `CalDate`.
- [x] [parallel] r[date_picker_model.model.scenario] Test valid and invalid bounds, leap dates, stale generation, out-of-range values, and external replacement.
- [x] [serial] r[date_picker_model.reducer] Add typed navigation, focus, activation, commit, confirm, cancel, selected-value, and policy messages.
- [x] [parallel] r[date_picker_model.reducer.scenario] Test day, week, month, year-edge, short-month, range, activation, commit, confirm, cancel, and repair transitions.
- [x] [serial] r[date_picker_model.projection] Add month, weekday, grid-slot, day-cell, action, focus, and semantic projections.
- [x] [parallel] r[date_picker_model.projection.scenario] Test deterministic labels, positions, today, selected, active, disabled, and eligible-action facts.

## Phase 3: Renderer adapters

- [x] [serial] r[date_picker_model.adapters] Adapt `rat-datepicker` and `met-datepicker` calendar paths to shared messages and projections.
- [x] [parallel] r[date_picker_model.adapters.scenario] Compare equivalent keyboard, pointer, external-update, confirmation, and cancellation sequences across renderers.
- [x] [parallel] r[date_picker_model.component_boundary] Preserve controlled Meteorite properties and callbacks and local Subwayrat compatibility without exposing writable shared state.
- [x] [parallel] r[date_picker_model.component_boundary.scenario] Prove transition, proposal, callback, commit, and close order for accepted and rejected dates.

## Phase 4: Boundary and evidence

- [x] [parallel] r[date_picker_model.boundary] Prove that shared logic has no clock, locale, timezone, renderer, callback, executor, I/O, or application authority dependency.
- [x] [parallel] r[date_picker_model.boundary.scenario] Prove that date activation returns a proposal and cannot schedule or authorize an application effect.
- [x] [serial] r[date_picker_model.verification] Update inventory and evidence. Run focused formatting, tests, lint, dependency checks, adapter checks, and Cairn gates.
