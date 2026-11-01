# Headless Tree Interaction Model

This document records the tree ownership inventory, shared policy, compatibility changes, and validation evidence.

<!-- r[impl tree_interaction.inventory] -->
<!-- r[verify tree_interaction.inventory.scenario] -->
## Ownership inventory

| Fact or operation | Owner before migration | Authoritative owner after migration | Adapter state that remains local | Migration action |
|---|---|---|---|---|
| Stable node identity, parent, order, label, disabled state | `TreeData`, `TreeItem`, and replay nodes | Ratcore `TreeCatalog` | Existing public ID conversion | Validate one bounded catalog and reject invalid replacement facts. |
| Expanded identities | `rat-tree`, `met-tree`, and replay | Ratcore `TreeInteractionState` | Controlled Meteorite property conversion | Send `Expand`, `Collapse`, `Toggle`, or `ReplaceExpanded`. |
| Active identity | Subwayrat cursor index and replay active index; absent from Meteorite state | Ratcore `TreeInteractionState` | Terminal cursor and DOM focus execution | Convert focus or movement to a semantic message. |
| Navigation and active repair | Duplicated in Subwayrat, Meteorite handlers, and replay | Ratcore `reduce_tree` | Physical key normalization | Remove adapter traversal and index repair. |
| Selection and cancellation | Local callbacks or replay flags | Caller-owned typed intents | Callback invocation and replay recording | Emit `SelectionProposed` or `Cancelled`; do not execute effects in Ratcore. |
| Visible order and collection facts | Separate tree traversals | Ratcore `project_tree` | Cell or markup rendering | Consume projected rows, level, position, and set size. |
| Semantics | Partial Meteorite ARIA and virtualized metadata | Ratcore semantic snapshot | DOM attribute mapping and terminal presentation | Use the same projection as visible output. |
| Scrolling and viewport geometry | Subwayrat state and renderer code | Renderer adapter | Scroll offset, height, measurement, and hit maps | Keep physical geometry outside Ratcore. |
| Focus APIs and callbacks | Renderer code | Renderer or application | DOM focus, terminal focus, and callback execution | Keep framework objects outside Ratcore. |
| Replay bounds and evidence formatting | `TreeReplayTarget` | Replay harness | Step limits, assertion text, and hashes | Delegate semantic transitions to the production reducer. |

The prior implementations duplicated movement, expansion, traversal, active repair, and selection decisions. Public `NodeId`, string IDs, callback signatures, terminal scroll state, and replay output fields remain compatibility surfaces.

<!-- r[impl tree_interaction.policy] -->
<!-- r[verify tree_interaction.policy.scenario] -->
## Shared policy

1. The catalog is a bounded, parent-before-child, depth-first sequence. Identity is stable and is not a row index.
2. The first enabled visible node is initially active. An empty tree has no active node.
3. Movement skips disabled nodes. The default boundary policy clamps. Replay selects the reject policy so it can keep its existing bounds diagnostics.
4. `FirstChild` expands an eligible branch and activates its first eligible child. Parent and sibling movement use accepted catalog identities.
5. Expand, collapse, and toggle apply only to the active branch. A leaf operation is a no-op.
6. If collapse hides the active node, repair selects the nearest visible eligible ancestor. If none exists, repair selects the first eligible visible node.
7. A valid newer catalog replacement preserves active identity when possible. Otherwise, it uses ancestor-first repair and then the first eligible row. It always emits `CatalogReplaced`, but emits `ExpansionChanged` only when the expanded identity set actually differs; any active repair follows those events.
8. Duplicate IDs, missing parents, invalid order, cycles, excessive node count, excessive depth, unknown expansion IDs, and stale generations are rejected. Rejection preserves the complete accepted state.
9. Activation returns `SelectionProposed(TreeNodeId)`. Cancellation returns `Cancelled`. Ratcore does not invoke a callback or authorize an application effect.
10. Visual rows and semantic nodes come from one projection. Disabled nodes have no focus, select, activate, expand, or collapse action.

## Intentional compatibility changes

- Subwayrat no longer stores durable active meaning as a cursor index. Its public cursor is now a projection of Ratcore active identity.
- Meteorite now has an explicit active identity and roving `tabindex`. Arrow keys, Home, End, Enter, Escape, and Space use the shared reducer. The roving `tabindex` is the only focus model: the tree element no longer publishes `aria-activedescendant`, and `aria-selected` comes from the caller-supplied `selected` prop instead of the active row.
- `TreeMessage::Typeahead(char)` moves the active row to the next eligible visible row whose label starts with the character, wrapping at the end. Disabled rows are never targets. The Iced adapter maps printable characters to this message.
- Meteorite rejects malformed item catalogs and reports a deterministic diagnostic attribute. It does not repair missing parents in the renderer.
- The Iced adapter `iced-widgets::tree` maps keys by the active row's branch state as Meteorite does, and carries the catalog generation observed when the view was built on every pointer event. A row press sends `FocusNode` then `Activate`, and a disclosure press sends `FocusNode` then `Toggle`. A rejected focus is returned instead of acting, so a stale, disabled, hidden, or removed node never proposes the active node.
- Replay keeps rejected boundary movement, but the production default clamps. This difference is an explicit policy value, not a second navigation algorithm.
- Collapse and replacement repair by identity. They do not clamp an old index to an unrelated row.
- Disabled nodes remain visible but cannot become active or emit selection proposals.
- Fixture hashes can change because active identity and expansion repair now use production behavior.

<!-- r[impl tree_interaction.boundary] -->
<!-- r[verify tree_interaction.boundary.scenario] -->
## Authority and framework boundary

`ratcore/src/headless/tree_interaction.rs` uses in-memory values only. It does not import Dioxus, Ratatui, physical events, geometry, callbacks, executors, clocks, filesystems, processes, networks, or downstream application types.

Subwayrat owns logical-key mapping, cursor-to-scroll behavior, terminal geometry, and drawing. Meteorite owns browser events, DOM focus, markup, CSS, and callbacks. Replay owns bounds validation and evidence formatting. Applications remain the final selection and cancellation authority.

<!-- r[impl tree_interaction.verification] -->
<!-- r[verify tree_interaction.verification.scenario] -->
## Evidence

- Ratcore tests cover valid, empty, duplicate, missing-parent, invalid-order, cyclic, oversized, disabled, stale, replacement with and without changed expansion facts, repair, projection, action, semantic, and rejected-state cases.
- `rat-tree` tests prove terminal compatibility and shared reducer delegation.
- `met-tree` tests prove browser adapter message conversion and malformed-catalog diagnostics.
- Replay convergence tests compare the production state and projection for accepted, rejected, empty, and replacement paths.
- Focused package tests, formatting, Clippy, dependency scans, Cairn gates, and strict validation are recorded in `docs/workspace-validation.md`.

Similar visual output is not sufficient evidence. Reducer, negative-state, semantics, adapter, and replay tests must all pass for this tree model.
