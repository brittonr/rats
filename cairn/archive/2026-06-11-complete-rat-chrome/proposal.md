## Why

Subwayrat has many leaf widgets and layout pieces, but OS/IDE-style chrome still requires application authors to hand-roll title bars, menu bars, context menus, toolbars, status bars, breadcrumbs, split panes, tooltips, and dialog frames. An existing `rat-chrome` crate already starts the overlay boundary; it should become the focused home for structural TUI chrome.

## What Changes

- Expand `rat-chrome` from overlay framing into OS-style structural primitives.
- Add pure models for menu navigation, toolbar focus, split pane geometry, breadcrumb truncation, tooltip placement, and dialog button focus.
- Keep rendering in ratatui modules and geometry/state transitions in testable pure helpers.
- Provide showcase examples for composing chrome around existing widgets.

## Impact

- **Files**: `subwayrat/crates/rat-chrome/src/*`, showcase examples, docs.
- **Testing**: positive rendering/model tests and negative edge-case tests for overflow, disabled items, and constrained geometry.
