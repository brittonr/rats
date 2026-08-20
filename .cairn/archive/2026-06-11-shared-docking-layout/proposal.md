## Why

Meteorite has `met-docking` for panel docking and Subwayrat has `rat-scrolltile` plus planned split panes. The core behavior overlaps: panel trees, splits, tabs, focus, floating panes, resizing, persistence, and drag/drop intent. A shared pure engine would let TUI and web applications use the same workspace layout semantics.

## What Changes

- Add or extract a renderer-neutral docking/layout core for panel trees, tabs, splits, floating panels, focus, resize operations, and persisted layouts.
- Adapt Meteorite docking and Subwayrat layout/chrome surfaces to consume the shared core where feasible.
- Define deterministic operations for split, dock, undock, tab, move focus, resize, and restore layout.
- Add positive and negative fixtures for valid operations, invalid panel IDs, impossible drops, and corrupted persisted layouts.

## Impact

- **Files**: `ratcore` docking/layout module or extracted shared crate, `met-docking` adapters, Subwayrat layout adapters, persistence fixtures.
- **Testing**: pure layout operation tests plus renderer adapter tests.
