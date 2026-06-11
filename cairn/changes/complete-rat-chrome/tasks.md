## Phase 1: Shared chrome models

- [ ] [serial] r[chrome_primitives.models] Define shared menu item, title bar, toolbar, breadcrumb, tooltip, split pane, and dialog frame models.
- [ ] [serial] r[chrome_primitives.geometry] Implement pure geometry for split regions, overlay bounds, tooltip flipping, breadcrumb truncation, and dialog content rects.
- [ ] [parallel] r[chrome_primitives.models.scenario] Add positive model tests for focus movement, activation, and shared menu item behavior.
- [ ] [parallel] r[chrome_primitives.geometry.scenario] Add negative geometry tests for zero-sized areas, overflow anchors, and conflicting minimum sizes.

## Phase 2: Ratatui renderers

- [ ] [serial] r[chrome_primitives.rendering] Implement ratatui renderers for title bar, menu bar, context menu, toolbar, status bar, breadcrumb, tooltip, split pane, and dialog frame.
- [ ] [parallel] r[chrome_primitives.rendering.scenario] Add positive buffer tests for representative chrome states.
- [ ] [parallel] r[chrome_primitives.geometry.scenario] Add negative buffer tests for clipped labels, disabled menu entries, and tiny terminal areas.

## Phase 3: Showcase migration

- [ ] [serial] r[chrome_primitives.composition] Add showcase examples that compose `rat-chrome` around existing widgets.
- [ ] [serial] r[chrome_primitives.composition.scenario] Document migration targets for duplicated popup/chrome code in other Subwayrat crates.

## Drain Blocker

Blocked pending a product/API decision on whether `rat-chrome` should land as the full broad ratatui rendering surface in one slice or be split into smaller slices that first consume the new `ratcore` action, focus, viewport, and docking primitives. Next best step: approve a narrow first primitive set such as title bar, status bar, and split pane, or explicitly approve the full crate API.
