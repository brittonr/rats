## Context

The graph data structure is pure, but `NodeGraphState` also owns Ratatui `Rect`, viewport state, interaction modes, selection, focus, and a render-time tab-order cache. Rendering updates area, viewport size, and tab order.

Mouse handlers perform screen conversion and hit testing before they mutate semantic state. They also return graph actions that callers apply later.

## Decisions

### 1. Keep four ownership domains separate

**Choice:** The graph snapshot owns nodes, ports, edges, positions, and generation. The interaction model owns selection, focus, selected edge, and wiring session.

The renderer owns viewport, area, physical coordinates, hit maps, pointer capture, drag samples, and render caches. The caller owns application data, authorization, persistence, and effect execution.

**Rationale:** These domains change for different reasons and require different evidence.

### 2. Keep the first reducer in `rat-nodegraph`

**Choice:** The reducer lives in a Ratatui-free module inside `rat-nodegraph`. It does not move to Ratcore during this change.

A future shared renderer requires a second consumer, stable adapter evidence, and a separate Cairn.

**Rationale:** Pure logic does not require immediate workspace-wide promotion.

### 3. Dispatch semantic hit results

**Choice:** The renderer performs coordinate conversion and hit testing. It dispatches messages with validated node, port, edge, or empty-hit identities and graph generation.

The reducer rejects unknown or stale identities. It never receives `Rect`, screen coordinates, DOM events, or terminal events.

**Rationale:** Physical hit testing is renderer-specific, while selection and wiring policy is semantic.

### 4. Model finite interaction sessions

**Choice:** The model stores normal or wiring state. Drag and box-selection capture remain renderer sessions that produce bounded semantic candidate messages.

Wiring state stores a stable source port and source generation. Commit validates the current target port facts before it returns an edge proposal.

**Rationale:** The reducer needs semantic session state, not every physical pointer sample.

### 5. Return caller intents

**Choice:** The reducer returns selection change, edge creation, edge deletion, node movement, activation, and cancellation intents.

The caller validates the current graph snapshot and application authority before it mutates graph data or executes an effect.

**Rationale:** Interaction state can propose graph changes but cannot become the final graph writer.

### 6. Make traversal an explicit projection

**Choice:** A pure projection computes eligible traversal order from graph facts and explicit policy. Renderer code can cache this projection but cannot define another order.

Traversal messages use stable focused identity and direction. Replacement repairs focus and selection through documented identity policy.

**Rationale:** A tab-order cache that rebuilds during render can diverge from event handling.

### 7. Make render state separate and disposable

**Choice:** `NodeGraphRendererState` contains area, viewport, cached bounds, and hit data. Rendering can update only this renderer state.

The accepted graph and interaction model are immutable inputs to rendering. View-time mutation cannot change semantic selection, focus, wiring, or topology.

**Rationale:** Rendering must not become an alternate semantic transition path.

### 8. Preserve graph validation

**Choice:** Existing graph topology validation remains authoritative for node, port, and edge mutations. Interaction proposals do not duplicate cycle, direction, type, or identity checks.

A proposal rejected by current graph validation returns through an explicit result message if the interaction model needs follow-up state.

**Rationale:** Two graph validators can disagree and create partial mutation.

## Validation Strategy

- Test semantic selection, focus, wiring start, commit, cancel, edge selection, delete proposal, and traversal.
- Test stale generations, missing ports, replaced graphs, removed selections, and invalid hit identities.
- Test renderer coordinate and hit adapters separately from reducer behavior.
- Prove that rendering cannot mutate accepted graph or interaction state.
- Run focused formatting, tests, lint, dependency, compatibility, and Cairn checks.

## Risks

- Existing methods expose one combined state object. The migration needs a staged compatibility adapter.
- Drag and box selection can send large candidate sets. Inputs need explicit bounds.
- The custom compatibility function in `Graph` is not cloneable. Snapshot and reducer APIs must not depend on cloning hidden callbacks.
