## Why

Tree behavior has three owners. Subwayrat mutates `TreeState`, Meteorite mutates Dioxus signals, and `TreeReplayTarget` implements another navigation model. These implementations differ in active identity, selection, collapse repair, cancellation, pointer behavior, and catalog replacement. Replay can pass without proving either mounted renderer.

Ratcore already provides tree data and visible-row projection. The accepted headless component contract now provides the required model, message, projection, semantics, diagnostic, and adapter boundary. Tree navigation is the highest-value next use of that contract.

## What Changes

- Define a renderer-neutral tree catalog with stable node identities, parent relationships, labels, disabled state, and atomic validation.
- Define accepted tree interaction state for expanded identities, active identity, navigation policy, and catalog generation.
- Add typed messages and a pure reducer for navigation, expand, collapse, toggle, activation, cancellation, and catalog replacement.
- Return selection and cancellation as typed caller intents. The reducer does not authorize application effects.
- Project visible rows, collection metadata, focus facts, eligible actions, and semantic-tree records from accepted state.
- Adapt `rat-tree`, `met-tree`, and `TreeReplayTarget` to the same reducer.
- Keep physical input, focus APIs, scroll geometry, hit testing, drawing, RSX, and callback execution in renderer adapters.
- Publish production and replay convergence evidence before the tree family is marked shared.

## Out of Scope

- A universal widget, component, model, message, reducer, or renderer trait.
- Moving Ratatui state, Dioxus signals, DOM events, terminal events, layout, or hit geometry into Ratcore.
- Loading tree data, reading files, polling downstream applications, or executing selection effects.
- Tree editing, drag-and-drop, lazy child loading, filesystem authority, or application authorization.
- Migrating tables, listboxes, date pickers, node graphs, tooltips, or popovers.

## Impact

- **Files**: Ratcore tree model and reducer modules, `rat-tree`, `met-tree`, tree replay, headless inventory, semantic fixtures, and tree evidence documentation.
- **Dependencies**: no Dioxus, Ratatui, terminal, browser, async, channel, or I/O dependency enters Ratcore.
- **Compatibility**: current public node types and component properties need explicit adapters. Stable semantic identity must not depend on vector position.
- **Coordination**: consume the accepted headless, semantic-tree, viewport, backend-input, and Dioxus command-model contracts.
- **Testing**: catalog validation, navigation, collapse repair, replacement, disabled nodes, empty trees, stale identities, adapter parity, replay convergence, focused packages, lint, and Cairn gates.
