## Why

After the shared pointer model is complete, the renderer shells still need to wire real mouse inputs into it. Today Subwayrat's native showcase only handles left-button down and vertical scroll, Ratzilla mouse movement and entry/exit fail as unknown-button diagnostics, and Meteorite components use direct DOM handlers for click, hover, context menu, and drag behavior.

Full mouse support requires renderer adapters that normalize backend events consistently and route them through shared hit maps before widget/domain reducers mutate state.

## What Changes

- Add a Subwayrat crossterm mouse adapter that covers down/up/drag/move/scroll buttons, modifiers, coordinates, and unsupported terminal variants.
- Expand the Ratzilla web adapter to normalize supported Ratzilla mouse event kinds instead of collapsing movement/entry/exit into unknown-button diagnostics.
- Add Meteorite DOM pointer/mouse/wheel/context-menu adapter helpers that emit shared pointer events while leaving browser event lifetimes and bubbling in the renderer shell.
- Wire shared hit maps for chrome, tabs, menus, overlays, docking splitters, panel headers, scrollable content, spreadsheet cells, tree rows, command palette rows, and other high-interaction widgets.
- Connect docking drag/resize sessions to pointer route outcomes for splitter resize, panel drag, tab reorder, floating panel movement, and cancellation.

## Impact

- **Files**: `ratcore` adapter modules, `subwayrat/crates/rat-showcase`, `subwayrat/crates/rat-ratzilla`, selected `subwayrat/crates/rat-*` widget shells, selected `meteorite/crates/met-*` adapters/components, docking adapter code, docs, and synced Cairn specs.
- **Testing**: adapter normalization tests, renderer shell tests, widget interaction tests, docking drag/resize tests, browser smoke events, terminal smoke where practical, and negative diagnostics for unsupported backend events.
