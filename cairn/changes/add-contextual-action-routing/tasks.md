## Phase 1: Source and behavior inventory

- [ ] [serial] r[action_registry.context_source_adoption] Record pinned Qt and GPUI/Zed revisions or documentation snapshots, licenses, action/focus/context concepts, rejected framework coupling, and attribution obligations.
- [ ] [parallel] r[action_registry.context_source_adoption.scenario] Verify immutable provenance and notices for copied regions or document the resolver as an independently developed Rats implementation.
- [ ] [serial] r[action_registry.context_inventory] Inventory current action enablement and dispatch paths across keymaps, menus, command palettes, toolbars, semantic actions, pointer routes, and workspace-shell callbacks.
- [ ] [parallel] r[action_registry.context_inventory.scenario] Identify duplicated resolution, visible-enabled/dispatch mismatches, implicit bubbling, stale focus use, and renderer-only policies with evidence.

## Phase 2: Pure contextual routing

- [ ] [serial] r[action_registry.context_model] Add semantic context and handler-registration identities, immutable context snapshots, parent/focus/modal metadata, generations, typed facts, priorities, propagation, and validation.
- [ ] [parallel] r[action_registry.context_model.scenario] Test valid graphs and duplicate IDs, cycles, missing parents, stale focus links, contradictory modal roots, malformed facts, and invalid propagation.
- [ ] [serial] r[action_registry.context_predicates] Add a bounded typed predicate AST and deterministic evaluation diagnostics.
- [ ] [parallel] r[action_registry.context_predicates.scenario] Test all/any/not, presence/equality, context kind, focus/ancestor, limits, malformed values, excessive depth/nodes, and unknown facts.
- [ ] [serial] r[action_registry.context_resolution] Resolve action requests through validated active chains using eligibility, nearest context, priority, explicit propagation, modal policy, and ambiguity rejection.
- [ ] [parallel] r[action_registry.context_resolution.scenario] Test local override, fallback, stop/bubble/root, modal escape, disabled owner, unhandled action, equal-priority ambiguity, and stable diagnostic ordering.
- [ ] [serial] r[action_registry.context_probe] Add non-executing route probes and generation-bound invocation receipts so command-surface enablement and dispatch share one resolver.
- [ ] [parallel] r[action_registry.context_probe.scenario] Prove probe/invocation agreement at one generation and fail-closed stale routes after focus, modal, registration, or enablement changes.

## Phase 3: Workspace pilot and adapters

- [ ] [serial] r[action_registry.context_workspace_pilot] Register application, workspace, pane, editor/tree, and modal handlers for representative existing workspace actions.
- [ ] [parallel] r[action_registry.context_workspace_pilot.scenario] Test pane close, find, select-all, refresh, command palette, and dismiss across local override, fallback, disabled, stale, modal, and unhandled states.
- [ ] [serial] r[action_registry.context_renderer_adapters] Make keybinding, menu, palette, toolbar, pointer, and semantic action paths consume route probes and accepted routes while keeping physical events and callbacks shell-owned.
- [ ] [parallel] r[action_registry.context_renderer_adapters.scenario] Compare equivalent Subwayrat, Meteorite, and applicable Iced pilot routes, targets, disabled reasons, diagnostics, and runtime messages.
- [ ] [serial] r[action_registry.context_replay] Add deterministic multi-surface workspace replay and route-provenance artifacts.
- [ ] [parallel] r[action_registry.context_replay.scenario] Reject stale generations, direct callback bypass, visual-only enablement claims, and replay adapters that reimplement resolution.

## Phase 4: Boundary and verification

- [ ] [parallel] r[action_registry.context_boundary] Prove Ratcore stores no callbacks, closures, Qt objects, GPUI entities/contexts, Dioxus events, Iced messages/tasks, Ratatui events, windows, terminals, executors, or effect handles.
- [ ] [parallel] r[action_registry.context_boundary.scenario] Resolve all positive and negative routes from plain action, context, focus, registration, and request values without executing a handler.
- [ ] [serial] r[action_registry.context_verification] Update action, focus, runtime, replay, parity, invariant, and source-adoption evidence; run focused formatting, Ratcore and affected shell tests, metadata, hygiene/quality, dependency searches, and Cairn validation/gates without treating UI context as authorization.
