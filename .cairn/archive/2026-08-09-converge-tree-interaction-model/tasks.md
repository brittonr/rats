## Phase 1: Inventory and policy

- [x] [serial] r[tree_interaction.inventory] Inventory Subwayrat, Meteorite, and replay ownership for identity, expansion, active state, selection, cancellation, navigation, repair, scrolling, focus, and semantics.
- [x] [serial] r[tree_interaction.policy] Record one shared policy for navigation, disabled nodes, activation, collapse repair, catalog replacement, cancellation, and empty trees.
- [x] [parallel] r[tree_interaction.policy.scenario] Capture current positive behavior and name each intentional compatibility change before fixture hashes change.

## Phase 2: Shared model and reducer

- [x] [serial] r[tree_interaction.model] Add stable tree identities, catalog validation, generation, accepted interaction state, and explicit ownership boundaries.
- [x] [parallel] r[tree_interaction.model.scenario] Test valid catalogs and duplicate, empty, missing-parent, cyclic, oversized, disabled, and stale catalog cases.
- [x] [serial] r[tree_interaction.reducer] Add typed semantic messages and deterministic accepted, preserved, intent, diagnostic, and invalidation outcomes.
- [x] [parallel] r[tree_interaction.reducer.scenario] Test navigation, expansion, collapse, toggle, activation, cancellation, replacement, repair, and rejected state preservation.
- [x] [serial] r[tree_interaction.projection] Add visible-row, named-part, focus, collection, action, and semantic-tree projections from accepted state.
- [x] [parallel] r[tree_interaction.projection.scenario] Test deterministic order, levels, positions, set sizes, expanded state, eligible actions, and semantic identity.

## Phase 3: Adapters and replay

- [x] [serial] r[tree_interaction.adapters] Adapt `rat-tree` and `met-tree` to normalize physical input and consume the shared reducer and projection.
- [x] [parallel] r[tree_interaction.adapters.scenario] Compare equivalent terminal and browser message sequences, state, intents, semantics, and diagnostics.
- [x] [serial] r[tree_interaction.replay] Refactor `TreeReplayTarget` to delegate semantic behavior to the production reducer.
- [x] [parallel] r[tree_interaction.replay.scenario] Prove that replay and production adapters converge for accepted, rejected, stale, empty, and replacement sequences.

## Phase 4: Boundary and evidence

- [x] [parallel] r[tree_interaction.boundary] Prove that Ratcore tree behavior has no renderer, geometry, callback, executor, clock, filesystem, process, network, or downstream authority dependency.
- [x] [serial] r[tree_interaction.verification] Update the headless inventory and tree evidence. Run focused formatting, tests, lint, dependency checks, replay checks, and Cairn gates.
