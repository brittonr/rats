## Phase 1: Inventory and ownership

- [x] [serial] r[nodegraph_interaction.inventory] Inventory graph, interaction, renderer, cache, pointer, traversal, action, validation, and application authority fields and transitions.
- [x] [parallel] r[nodegraph_interaction.inventory.scenario] Classify every current `NodeGraphState` field and handler branch under one canonical owner and migration action.
- [x] [serial] r[nodegraph_interaction.policy] Define selection, focus, wiring, traversal, replacement, cancellation, drag proposal, and graph-result policy.
- [x] [parallel] r[nodegraph_interaction.policy.scenario] Capture current behavior and name each intentional API, action-order, focus, or interaction change.

## Phase 2: Pure interaction model

- [x] [serial] r[nodegraph_interaction.model] Add graph generation, selected identities, focused identity, selected edge, wiring state, and bounded policy in a Ratatui-free module.
- [x] [parallel] r[nodegraph_interaction.model.scenario] Test valid and stale generations, missing identities, removed selections, invalid wiring sources, and oversized inputs.
- [x] [serial] r[nodegraph_interaction.reducer] Add semantic selection, focus, wiring, cancellation, traversal, action proposal, graph replacement, and effect-result messages.
- [x] [parallel] r[nodegraph_interaction.reducer.scenario] Test accepted and rejected selection, wiring, edge deletion, node movement, activation, cancellation, replacement, and repair.
- [x] [serial] r[nodegraph_interaction.projection] Add traversal, selected, focused, wiring, action, and semantic projections from graph and interaction state.
- [x] [parallel] r[nodegraph_interaction.projection.scenario] Test deterministic order, identity repair, eligible actions, bounded candidate sets, and stable output.

## Phase 3: Renderer separation

- [x] [serial] r[nodegraph_interaction.renderer_state] Move area, viewport, screen conversion, bounds, hit maps, pointer capture, drag samples, and caches into renderer-owned state.
- [x] [parallel] r[nodegraph_interaction.renderer_state.scenario] Prove that rendering and hit-map refresh cannot mutate graph or semantic interaction state.
- [x] [serial] r[nodegraph_interaction.adapter] Adapt key, pointer, drag, box-select, and edge-hit paths to dispatch generation-bound semantic messages.
- [x] [parallel] r[nodegraph_interaction.adapter.scenario] Test valid, stale, outside, missing-capture, unknown-hit, oversized, and cancelled adapter paths.

## Phase 4: Authority, compatibility, and promotion

- [x] [parallel] r[nodegraph_interaction.authority] Keep graph validation, application mutation, authorization, persistence, and effects outside the interaction reducer.
- [x] [parallel] r[nodegraph_interaction.authority.scenario] Prove that each graph-changing outcome is a proposal that current graph and application owners can reject without partial mutation.
- [x] [serial] r[nodegraph_interaction.compatibility] Provide a documented migration path for combined `NodeGraphState` and handler APIs without preserving view-time semantic mutation.
- [x] [serial] r[nodegraph_interaction.promotion] Keep the model in `rat-nodegraph` until a second consumer and follow-up Cairn justify Ratcore promotion.
- [x] [serial] r[nodegraph_interaction.verification] Publish ownership and compatibility evidence. Run focused formatting, tests, lint, dependency checks, and Cairn gates.
