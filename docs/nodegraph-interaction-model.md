# Nodegraph Interaction Model

This document records ownership, policy, compatibility, and validation for the local `rat-nodegraph` interaction reducer.

<!-- r[impl nodegraph_interaction.inventory] -->
<!-- r[verify nodegraph_interaction.inventory.scenario] -->
## Ownership inventory

| Existing field or path | Canonical owner | Migration action | Compatibility and evidence |
|---|---|---|---|
| `Graph` nodes, ports, edges, positions, compatibility function, and DAG mode | Graph authority | Keep in `model.rs`. Add non-mutating `validate_edge` for proposal preflight. | Existing graph mutation tests remain authoritative. |
| Selected node IDs, focused node, focused port, selected edge, and wiring source | `NodeGraphInteractionState` | Move to `interaction.rs`. Change only through `reduce_nodegraph`. | Reducer tests cover accepted, rejected, stale, and repair paths. |
| Graph generation | Compatibility shell and accepted `NodeGraphSnapshot` | Increment after accepted graph mutation or replacement. Bind every identity message to it. | Stale messages preserve interaction state. |
| Viewport, Ratatui area, screen conversion, bounds, hit facts, pointer capture, drag samples, and box geometry | `NodeGraphRendererState` | Keep in `view.rs`. Convert physical facts to stable identities before dispatch. | Adapter tests cover outside input, missing capture, unknown hits, and cancellation. |
| Old render-time tab order | No owner | Remove it from accepted behavior. Derive order in `project_nodegraph`. | Projection tests work without renderer caches. |
| Key and pointer branches | Renderer adapter | Normalize to `NodeGraphMessage`. Do not mutate semantic fields directly. | Existing handler tests now pass through the reducer. |
| Edge create/delete, node move, selection notification, and activation outcomes | Caller intents | Return `NodeGraphIntent`, then map to the compatibility `GraphAction`. | Intent tests prove graph topology and positions do not change before caller acceptance. |
| Graph topology validation | `Graph` | Call `validate_edge` and the current mutation methods. Do not copy DAG or custom compatibility policy into the reducer. | Caller rejection produces `ProposalResult` and no partial graph mutation. |
| Application authorization, persistence, and effects | Application | Keep outside `rat-nodegraph`. | The reducer imports no application, executor, clock, process, network, or I/O type. |

<!-- r[impl nodegraph_interaction.policy] -->
<!-- r[verify nodegraph_interaction.policy.scenario] -->
## Interaction policy

1. A snapshot accepts at most 1,024 nodes, 4,096 ports, and 4,096 edges.
2. Every identity-bearing message includes the accepted graph generation. A stale generation is rejected without repair.
3. A normal node selection replaces selection. An additive node selection toggles one stable identity.
4. Focus traversal sorts nodes by `(y, x, NodeId)`. The default boundary policy wraps. Renderer caches do not define this order.
5. Normal traversal replaces selection unless the adapter requests extended selection.
6. Wiring starts only from a current output port. The session stores only source identity and source generation.
7. The renderer can focus current input ports. Edge commit also carries the current `Graph::validate_edge` result.
8. The default wiring policy closes the session after an edge proposal. Graph rejection before proposal preserves the session for retry or cancellation.
9. Escape cancels a semantic wiring session. Pointer capture, cursor position, and preview geometry are not semantic session state.
10. Move messages are bounded to an absolute delta of 1,000,000 canvas units. They return absolute move proposals and do not mutate node positions.
11. Box selection geometry remains in the renderer. Finalization sends at most 1,024 stable candidate identities.
12. Graph replacement must have a newer generation. It removes missing selections and edges, closes invalid wiring, and repairs missing focus to a remaining selected identity or the first traversal identity.
13. Edge creation, deletion, movement, activation, and external effects remain proposals. Current graph and application owners can reject them.

## Intentional compatibility changes

- `NodeGraphState` is now a compatibility shell with explicit `graph`, `interaction`, and `renderer` owners.
- Callers that accessed `viewport` directly use `state.renderer.viewport`.
- Semantic fields are no longer public mutable fields. Callers use reducer messages and interaction getters.
- Rendering updates only `NodeGraphRendererState`. It no longer rebuilds traversal or mutates semantic state.
- Tab traversal no longer depends on the latest render call.
- Edge deletion does not clear the selected edge before the caller accepts the proposal. Snapshot replacement repairs it after accepted mutation.
- Wiring cursor coordinates moved to renderer state. The semantic session contains only the source port and generation.
- Empty or invalid physical routes emit no message or a retained deterministic diagnostic.
- Space proposes node activation. Enter starts or commits wiring, which preserves the established keyboard flow.

<!-- r[impl nodegraph_interaction.compatibility] -->
<!-- r[verify nodegraph_interaction.compatibility.scenario] -->
## Migration path

1. Construct `NodeGraphState` as before.
2. Read graph facts with `state.graph()`, semantic state from `state.interaction`, and geometry from `state.renderer`.
3. Keep calling `handle_key`, `handle_mouse_click`, `handle_mouse_drag`, and `finish_box_select` during migration. These methods now dispatch semantic messages.
4. Prefer `dispatch_semantic` when a caller already has a stable identity and graph generation.
5. Treat returned `GraphAction` values as proposals. Validate application authority before `apply_action` or a direct graph mutation.
6. Replace the graph through `replace_graph` after external topology changes so interaction identity repair is atomic.

The compatibility shell does not preserve render-time semantic mutation.

<!-- r[impl nodegraph_interaction.promotion] -->
<!-- r[verify nodegraph_interaction.promotion.scenario] -->
## Promotion boundary

The reducer remains in `rat-nodegraph`. It is pure local logic, but that fact does not establish a shared renderer family. Ratcore promotion requires a second maintained consumer, direct adapter convergence evidence, and a separate Cairn change.

<!-- r[impl nodegraph_interaction.verification] -->
<!-- r[verify nodegraph_interaction.verification.scenario] -->
## Evidence

- Pure reducer tests cover stale and unknown identities, bounded input, selection, focus, wiring, cancellation, movement, activation, edge deletion, graph replacement, repair, projection, and caller rejection.
- Renderer tests prove that render changes area, viewport, and bounds cache without changing graph or interaction state.
- Adapter tests cover valid routes, outside coordinates, stale generation, unknown hit identity, missing capture, and cancellation.
- Existing graph tests continue to cover direction, self-loop, custom compatibility, DAG cycle, edge removal, and port reconciliation authority.
- Focused format, package tests, strict Clippy, dependency scans, Cairn gates, and strict validation are recorded in `docs/workspace-validation.md`.
