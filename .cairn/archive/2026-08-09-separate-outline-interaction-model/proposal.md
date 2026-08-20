## Why

`OutlineState` combines editable text, cursor state, heading index, fold state, parser ownership, dirty tracking, and renderer scrolling. Rendering can rebuild the heading index and change the scroll offset.

The index rebuild uses an unsafe raw parser pointer to work around a mutable and immutable borrow conflict. Action results also provide limited accepted or no-op information.

A local Elm-style update path can make outline behavior deterministic and render from immutable state. This work does not create a shared editor or document contract.

## What Changes

- Inventory outline document, parser, index, interaction, viewport, renderer, history, and application owners.
- Define a local outline model with explicit content revision, cursor, stable heading facts, folds, TODO policy, and bounded interaction state.
- Define separate renderer and viewport state for geometry, visible-row count, scroll offset, styles, and hit maps.
- Add typed messages for text edits, cursor movement, fold, TODO, promotion, demotion, subtree movement, parser configuration, viewport changes, and replacement.
- Rebuild or update the heading index inside the update boundary before accepted state becomes visible.
- Remove render-time semantic mutation and the unsafe parser pointer.
- Return accepted, ignored, or rejected transitions with diagnostics and invalidation.
- Provide a compatibility path for current `OutlineState`, `handle_action`, and `StatefulWidget` callers.

## Out of Scope

- Ratcore promotion, a shared document/view API, Meteorite editor parity, ropes, syntax trees, language servers, collaboration, persistence, and file I/O.
- A universal editor reducer, parser trait, position type, decoration system, or undo manager.
- Ratatui drawing, terminal geometry, physical key mapping, and style policy in the pure model.
- Changes to downstream document authority.

## Impact

- **Files**: `rat-outline` state, action, parse, index, render, tests, showcase adapter, and evidence documentation.
- **Dependencies**: no new renderer, parser runtime, storage, watcher, executor, or async dependency enters the model.
- **Compatibility**: current public entry points receive a migration shell, but rendering no longer repairs semantic state.
- **Coordination**: obey editor document/view evaluation, viewport, typed application runtime, and downstream-authority contracts.
- **Testing**: revision changes, index consistency, fold and subtree behavior, immutable rendering, custom parsers, compatibility, lint, and Cairn gates.
