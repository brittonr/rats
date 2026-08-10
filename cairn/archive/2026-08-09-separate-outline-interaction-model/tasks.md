## Phase 1: Inventory and baseline

- [x] [serial] r[outline_interaction.inventory] Inventory document, editor, parser, heading index, folds, TODO state, cursor, viewport, renderer, history, and application owners.
- [x] [parallel] r[outline_interaction.inventory.scenario] Classify every `OutlineState` field, action branch, index rebuild, render mutation, and parser boundary.
- [x] [serial] r[outline_interaction.policy] Define revision, index, heading identity, fold, TODO, subtree, parser, viewport, repair, invalidation, and compatibility policy.
- [x] [parallel] r[outline_interaction.policy.scenario] Capture current behavior and name each intentional API, scroll-timing, parser, no-op, or visible change.

## Phase 2: Local outline update model

- [x] [serial] r[outline_interaction.model] Add content revision, editor content, cursor, accepted heading index, folds, TODO policy, parser facts, and bounded state.
- [x] [parallel] r[outline_interaction.model.scenario] Test valid initialization, stale revisions, malformed parser output, invalid levels, bounds, and replacement.
- [x] [serial] r[outline_interaction.reducer] Add typed edit, cursor, fold, TODO, promotion, demotion, subtree, parser, content, and viewport messages.
- [x] [parallel] r[outline_interaction.reducer.scenario] Test accepted, ignored, rejected, atomic edit, index rebuild, cancellation, stale, and repair transitions.
- [x] [serial] r[outline_interaction.projection] Add immutable visible-line, heading, fold, cursor, action, scroll-request, diagnostic, and invalidation projections.
- [x] [parallel] r[outline_interaction.projection.scenario] Test projection consistency for folded, empty, narrow, stale, and changed content without renderer mutation.

## Phase 3: Parser and renderer boundaries

- [x] [serial] r[outline_interaction.parser_boundary] Replace the self-owned parser pointer with built-in strategy values and caller-supplied custom parser capability.
- [x] [parallel] r[outline_interaction.parser_boundary.scenario] Prove parser failure preserves accepted state and no unsafe pointer or stored callback enters the model.
- [x] [serial] r[outline_interaction.renderer_state] Separate geometry, visible rows, scroll, gutter, style, and hit-map state from semantic outline state.
- [x] [parallel] r[outline_interaction.renderer_state.scenario] Prove repeated rendering and resize cannot change content, revision, cursor, headings, folds, TODO state, or parser facts.

## Phase 4: Compatibility and promotion boundary

- [x] [serial] r[outline_interaction.compatibility] Add a documented path for `OutlineState`, `handle_action`, `StatefulWidget`, and showcase callers.
- [x] [parallel] r[outline_interaction.compatibility.scenario] Prove accepted behavior remains equivalent without dirty accepted state or render-time semantic repair.
- [x] [parallel] r[outline_interaction.promotion] Keep the model local and obey the accepted document/view consumer gate.
- [x] [parallel] r[outline_interaction.promotion.scenario] Record that local purity does not establish a shared editor contract or cross-renderer parity.

## Phase 5: Boundary and evidence

- [x] [parallel] r[outline_interaction.boundary] Prove the model has no Ratatui, physical geometry, callback storage, file I/O, watcher, executor, persistence, or downstream authority dependency.
- [x] [parallel] r[outline_interaction.boundary.scenario] Prove that outline intents cannot save files, mutate external documents, or authorize downstream commands.
- [x] [serial] r[outline_interaction.verification] Publish inventory and evidence. Run focused formatting, tests, lint, showcase, dependency, unsafe, and Cairn checks.
