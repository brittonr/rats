## Phase 1: Inventory and policy

- [x] [serial] r[listbox_model.inventory] Inventory Meteorite searchable-select and Subwayrat select-list state, transitions, ownership, focus, overlay, semantics, and compatibility behavior.
- [x] [parallel] r[listbox_model.inventory.scenario] Record the exact two pilot consumers and keep other list, menu, palette, and completion families outside the claim.
- [x] [serial] r[listbox_model.policy] Define traversal, wrapping, matching, disabled-option, query-reset, blur, activation, controlled-selection, and replacement policy.
- [x] [parallel] r[listbox_model.policy.scenario] Capture baseline behavior and name each intended API, callback-order, accessibility, or visible change.

## Phase 2: Shared listbox contract

- [x] [serial] r[listbox_model.model] Add stable option identities, catalog validation, generation, active state, open state, query, and caller-controlled selection state.
- [x] [parallel] r[listbox_model.model.scenario] Test valid and duplicate, empty, stale, oversized, disabled-selected, hidden, and no-eligible catalogs.
- [x] [serial] r[listbox_model.reducer] Add typed messages and deterministic accepted, preserved, proposal, close, cancel, diagnostic, and invalidation outcomes.
- [x] [parallel] r[listbox_model.reducer.scenario] Test open, close, query, traversal, focus, activation, commit, cancellation, replacement, and repair.
- [x] [serial] r[listbox_model.projection] Add named parts, option collection facts, active and selected facts, actions, relationships, and semantic projection.
- [x] [parallel] r[listbox_model.projection.scenario] Test deterministic option order, position, set size, disabled state, active descendant, empty results, and actions.

## Phase 3: Adapters and mounted behavior

- [x] [serial] r[listbox_model.adapters] Adapt Meteorite `SearchableSelect` and one Subwayrat `SelectList` path to the shared reducer and projection.
- [x] [parallel] r[listbox_model.adapters.scenario] Compare equivalent keyboard and pointer sequences, model state, intents, semantics, and diagnostics.
- [x] [parallel] r[listbox_model.browser_ordering] Prove browser focus, blur, pointer selection, composition, callback, commit, and close order without reducer timers.
- [x] [parallel] r[listbox_model.browser_ordering.scenario] Prove that blur cannot discard an accepted pointer proposal or commit an unaccepted option.

## Phase 4: Boundary and evidence

- [x] [parallel] r[listbox_model.boundary] Prove that shared logic has no renderer, focus API, overlay geometry, callback, provider, executor, clock, I/O, or application authority dependency.
- [x] [parallel] r[listbox_model.boundary.scenario] Prove that activation returns a proposal and cannot execute caller payloads or external effects.
- [x] [serial] r[listbox_model.verification] Update inventory and evidence. Run focused formatting, tests, lint, dependency checks, mounted checks, and Cairn gates.
