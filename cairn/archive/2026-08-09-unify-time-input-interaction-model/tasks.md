## Phase 1: Inventory and policy

- [x] [serial] r[time_input_model.inventory] Inventory accepted time, drafts, field focus, partial input, commit, external synchronization, callbacks, projection, and renderer ownership.
- [x] [parallel] r[time_input_model.inventory.scenario] Record the exact two-adapter pilot and keep calendar, range, duration, locale, and time-zone work outside the claim.
- [x] [serial] r[time_input_model.policy] Define draft bounds, field movement, arithmetic, validation, proposal, commit, cancel, replacement, and repair policy.
- [x] [parallel] r[time_input_model.policy.scenario] Capture current terminal and browser behavior and name each intentional compatibility or visible change.

## Phase 2: Shared time-input contract

- [x] [serial] r[time_input_model.model] Add accepted time, bounded drafts, field roles, generation, and explicit commit policy with `ClockTime`.
- [x] [parallel] r[time_input_model.model.scenario] Test valid initialization, malformed drafts, bounds, stale generations, and external replacement.
- [x] [serial] r[time_input_model.reducer] Add typed focus, draft, digit, increment, decrement, movement, commit, cancel, and replacement messages.
- [x] [parallel] r[time_input_model.reducer.scenario] Test partial input, wrapping, invalid commit, cancellation, proposal, commit, and preserved transitions.
- [x] [serial] r[time_input_model.projection] Add named field, action, focus, validation, and semantic projections.
- [x] [parallel] r[time_input_model.projection.scenario] Test stable roles, labels, draft facts, accepted values, actions, and semantic output.

## Phase 3: Renderer adapters

- [x] [serial] r[time_input_model.adapters] Adapt Subwayrat and Meteorite time inputs to shared messages, projections, and intents.
- [x] [parallel] r[time_input_model.adapters.scenario] Compare equivalent text, digit, movement, commit, cancel, and external-update sequences.
- [x] [parallel] r[time_input_model.component_boundary] Preserve controlled browser values and terminal compatibility without shared callback or focus execution.
- [x] [parallel] r[time_input_model.component_boundary.scenario] Prove proposal, callback, external commit, focus request, and rejection order.

## Phase 4: Boundary and evidence

- [x] [parallel] r[time_input_model.boundary] Prove that shared logic has no renderer, clock, locale, callback, executor, I/O, or application authority dependency.
- [x] [parallel] r[time_input_model.boundary.scenario] Prove that a valid candidate remains a proposal until the caller accepts it.
- [x] [serial] r[time_input_model.verification] Publish inventory and evidence. Run focused formatting, tests, lint, dependency checks, adapter checks, and Cairn gates.
