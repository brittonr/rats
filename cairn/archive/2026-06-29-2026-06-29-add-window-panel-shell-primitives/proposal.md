## Why

Rats has shared docking logic and individual panes, but it lacks a reusable desktop window/panel frame primitive. Applications still need to invent active frame styling, title/header regions, control buttons, client-body rectangles, resize affordance metadata, floating-panel order, and safe fallback behavior for invalid shell data.

## What Changes

- Add a renderer-neutral window/panel shell model for framed panels, floating windows, active state, z-order, header slots, control buttons, and client regions.
- Define pure geometry helpers for frame strips, header/body/client regions, control placement, and constrained fallback layouts.
- Add renderer adapters for Meteorite and Subwayrat that render the shell around caller-owned content.
- Record positive and negative evidence for invalid controls, empty titles, tiny viewports, duplicate panel IDs, and stale focus.

## Impact

- **Files**: `ratcore` docking/window-shell modules, `meteorite/crates/met-docking` or `met-chrome`, Subwayrat adapters in `rat-chrome`/`rat-scrolltile`/showcase as needed, docs, and Cairn deltas under `docking-layout`.
- **Testing**: pure frame geometry tests, adapter projection tests, renderer smoke/showcase evidence, and Cairn validation/gates.
