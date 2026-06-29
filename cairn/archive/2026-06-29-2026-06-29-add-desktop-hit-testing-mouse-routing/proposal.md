## Why

Desktop UI behavior depends on knowing what a pointer event targets before routing it to menus, toolbars, splitters, frames, panels, or overlays. Today those hit maps and mouse-routing rules are either renderer-local or absent. `rat-chrome` explicitly defers hit testing and mouse routing, and Meteorite components rely on ad hoc DOM handlers.

## What Changes

- Add a renderer-neutral pointer input routing capability with explicit pointer events, hit regions, z-order, capture, bubbling, and diagnostic outcomes.
- Define pure hit-map builders for chrome, window shells, overlays, menus, splitters, and docking drop zones.
- Add renderer adapters that normalize terminal mouse events and DOM pointer events into the shared routing model.
- Add replay fixtures for positive routes and negative cases such as stale targets, disabled regions, hidden overlays, impossible geometry, and unsupported pointer kinds.

## Impact

- **Files**: new or existing `ratcore` input/routing modules, adapter glue in `rat-chrome`, Meteorite components, docs, interaction replay fixtures, and Cairn specs under `pointer-input-routing`.
- **Testing**: pure routing positive/negative tests, renderer adapter tests, replay evidence with BLAKE3 hashes where artifacts are generated, and Cairn validation/gates.
