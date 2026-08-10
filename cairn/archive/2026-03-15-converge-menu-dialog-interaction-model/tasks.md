## Phase 1: Inventory and policy

- [x] [serial] r[menu_dialog_model.inventory] Inventory menu, context-menu, leader-menu, dialog, overlay, identity, focus, callback, geometry, and authority owners.
- [x] [parallel] r[menu_dialog_model.inventory.scenario] Select exact production adapters and keep tooltip, popover, palette, operating-system menu, and mobile behavior outside the claim.
- [x] [serial] r[menu_dialog_model.policy] Define traversal, hierarchy, activation, dismissal, focus-return, replacement, compatibility, and bounds policy.
- [x] [parallel] r[menu_dialog_model.policy.scenario] Capture existing differences and name each selected behavior, compatibility change, and unsupported renderer operation.

## Phase 2: Shared menu contract

- [x] [serial] r[menu_dialog_model.menu_model] Add stable menu item and action identities, validated hierarchy, generation, focus, open path, and policy.
- [x] [parallel] r[menu_dialog_model.menu_model.scenario] Test duplicates, cycles, missing parents, disabled entries, empty levels, bounds, and stale replacement.
- [x] [serial] r[menu_dialog_model.menu_reducer] Add typed open, dismiss, traversal, submenu, pointer-focus, activation, and replacement messages.
- [x] [parallel] r[menu_dialog_model.menu_reducer.scenario] Test accepted, ignored, rejected, activation-proposal, dismissal, and focus-request order.
- [x] [serial] r[menu_dialog_model.menu_projection] Add named menu, item, separator, submenu, action, focus, and semantic projections.
- [x] [parallel] r[menu_dialog_model.menu_projection.scenario] Test stable order, hierarchy, eligibility, relationships, actions, and semantic output.

## Phase 3: Shared dialog contract

- [x] [serial] r[menu_dialog_model.dialog_model] Add caller-controlled open state, stable control identities, focus, trigger identity, generation, and dismissal policy.
- [x] [parallel] r[menu_dialog_model.dialog_model.scenario] Test empty controls, disabled controls, stale replacement, missing trigger, and external open synchronization.
- [x] [serial] r[menu_dialog_model.dialog_reducer] Add typed focus, activate, accept, cancel, escape, backdrop, close, and replacement messages.
- [x] [parallel] r[menu_dialog_model.dialog_reducer.scenario] Test activation, dismissal reason, focus request, focus return, rejection, and preserved transitions.
- [x] [serial] r[menu_dialog_model.dialog_projection] Add dialog, control, action, focus, relationship, and semantic projections.
- [x] [parallel] r[menu_dialog_model.dialog_projection.scenario] Test stable controls, modal facts, active state, eligible actions, and semantics.

## Phase 4: Adapters and compatibility

- [x] [serial] r[menu_dialog_model.adapters] Adapt bounded `rat-chrome`, `rat-widgets`, `met-widgets`, `met-overlay`, and `met-leaderkey` production slices.
- [x] [parallel] r[menu_dialog_model.adapters.scenario] Compare equivalent keyboard, pointer, nested, disabled, activation, dismissal, and replacement sequences.
- [x] [serial] r[menu_dialog_model.compatibility] Replace callback-bearing shared menu data and label identity with typed compatibility adapters and migration notes.
- [x] [parallel] r[menu_dialog_model.compatibility.scenario] Prove that adapters resolve current payloads and execute callbacks only after accepted typed intents.

## Phase 5: Boundary and evidence

- [x] [parallel] r[menu_dialog_model.boundary] Prove that shared logic has no geometry, renderer, native focus, callback, payload, executor, I/O, or application authority dependency.
- [x] [parallel] r[menu_dialog_model.boundary.scenario] Prove that menu and dialog activation cannot execute or authorize an application command.
- [x] [serial] r[menu_dialog_model.verification] Publish staged evidence. Run focused formatting, tests, lint, dependency checks, mounted checks, and Cairn gates.
