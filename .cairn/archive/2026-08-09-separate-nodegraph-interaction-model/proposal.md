## Why

`NodeGraphState` combines graph data, selection, focus, wiring and box-selection modes, viewport, Ratatui area, selected edge, and tab-order cache. Input handlers mutate interaction state and return actions. Rendering also mutates area, viewport, and tab order.

This structure makes semantic interaction depend on renderer state. It also prevents plain message replay for wiring, selection, keyboard navigation, and stale graph changes. A local Elm-style reducer can separate interaction behavior from Ratatui geometry without claiming a cross-renderer node-graph family.

## What Changes

- Split accepted graph data, semantic interaction state, renderer state, and caller-owned application state.
- Add a pure node-graph interaction model with selected identities, focused identity, selected edge, wiring session, and accepted graph generation.
- Add typed messages for focus, selection, wiring, cancellation, edge actions, node-move proposals, keyboard traversal, and graph snapshot replacement.
- Require renderer adapters to convert physical pointer facts and hit results into stable semantic identities before dispatch.
- Return edge creation, edge deletion, node movement, selection, and activation as typed caller intents.
- Move area, viewport, screen conversion, hit maps, pointer capture, drag geometry, and tab-order cache into renderer state or pure projections.
- Make rendering immutable with respect to accepted graph and interaction state.
- Keep the first reducer in `rat-nodegraph`. Require another consumer before Ratcore promotion.

## Out of Scope

- A universal canvas, graph, scene, gesture, or component framework.
- Moving Ratatui `Rect`, buffers, viewport handles, physical coordinates, pointer capture, or hit testing into the interaction model.
- Executing node, edge, persistence, process, network, or downstream application commands.
- Replacing the validated graph data structure or changing graph topology rules without explicit compatibility work.
- Claiming Meteorite knowledge-graph parity or a shared cross-renderer node-graph component.

## Impact

- **Files**: `rat-nodegraph` interaction model, renderer state, input adapter, widget rendering, tests, examples, and a new nodegraph-interaction specification.
- **Dependencies**: no new framework, executor, channel, I/O, or Ratcore dependency is required by the first extraction.
- **Compatibility**: public `NodeGraphState` and handler methods need a staged adapter or migration path.
- **Coordination**: consume pointer routing, scene-intent, backend-input, nominal coordinate, and downstream authority contracts.
- **Testing**: selection, wiring, drag proposals, edge deletion, traversal, stale graph replacement, renderer immutability, rejected hit facts, focused package, lint, and Cairn gates.
