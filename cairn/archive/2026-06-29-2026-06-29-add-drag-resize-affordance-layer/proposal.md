## Why

Docking and split panes need desktop affordances: resize handles, drag previews, drop zones, reorderable tabs, and deterministic feedback. Current layout logic can represent splits and panels, but renderer surfaces do not share a reusable drag/resize interaction layer. Without one, Meteorite and Subwayrat will keep divergent drag behavior and edge-case handling.

## What Changes

- Add a pure drag/resize interaction model for splitters, tab strips, dock targets, floating panels, and window frame handles.
- Define explicit drag phases, resize constraints, drop-zone candidates, preview/ghost metadata, and rejection diagnostics.
- Integrate with the shared docking core so accepted drag/resize outcomes become existing docking intents rather than direct renderer mutations.
- Add Meteorite and Subwayrat adapter/showcase evidence for valid and invalid drag/resize flows.

## Impact

- **Files**: `ratcore` docking/interaction modules, `meteorite/crates/met-docking`, Subwayrat docking/split adapters, interaction replay fixtures, docs, and Cairn deltas under `docking-layout`.
- **Testing**: pure reducer positive/negative tests, adapter intent tests, replay fixtures for valid and rejected operations, showcase smoke evidence, and Cairn validation/gates.
