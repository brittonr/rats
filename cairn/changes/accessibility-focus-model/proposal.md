## Why

Keyboard focus, modal focus traps, roving focus, disabled semantics, shortcut help, and accessibility metadata are core to usable applications. Meteorite needs ARIA-friendly behavior, and Subwayrat needs clear focus and status announcements. A shared focus/accessibility model would make navigation semantics explicit across renderers.

## What Changes

- Add a renderer-neutral focus graph and focus-scope model for widgets, panels, modals, and menus.
- Define roving focus, tab order, modal traps, disabled/hidden semantics, shortcut descriptions, and announcement events.
- Provide Meteorite adapters for ARIA attributes and Subwayrat adapters for focus styling and status/announcement text.
- Add positive and negative tests for focus traversal, traps, missing labels, hidden nodes, and disabled controls.

## Impact

- **Files**: `ratcore` focus/accessibility model, renderer adapters, widget integration, docs.
- **Testing**: pure traversal tests and adapter tests for ARIA/TUI semantics.
