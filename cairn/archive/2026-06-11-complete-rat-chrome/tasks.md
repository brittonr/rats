## Phase 1: Shared chrome models

- [x] [serial] r[chrome_primitives.models] Define shared menu item, title bar, toolbar, breadcrumb, tooltip, split pane, and dialog frame models.
- [x] [serial] r[chrome_primitives.geometry] Implement pure geometry for split regions, overlay bounds, tooltip flipping, breadcrumb truncation, and dialog content rects.
- [x] [parallel] r[chrome_primitives.models.scenario] Add positive model tests for focus movement, activation, and shared menu item behavior.
- [x] [parallel] r[chrome_primitives.geometry.scenario] Add negative geometry tests for zero-sized areas, overflow anchors, and conflicting minimum sizes.

## Phase 2: Ratatui renderers

- [x] [serial] r[chrome_primitives.rendering] Implement ratatui renderers for title bar, menu bar, context menu, toolbar, status bar, breadcrumb, tooltip, split pane, and dialog frame.
- [x] [parallel] r[chrome_primitives.rendering.scenario] Add positive buffer tests for representative chrome states.
- [x] [parallel] r[chrome_primitives.geometry.scenario] Add negative buffer tests for clipped labels, disabled menu entries, and tiny terminal areas.

## Phase 3: Showcase migration

- [x] [serial] r[chrome_primitives.composition] Add showcase examples that compose `rat-chrome` around existing widgets.
- [x] [serial] r[chrome_primitives.composition.scenario] Document migration targets for duplicated popup/chrome code in other Subwayrat crates.

## Drain Resolution

Resolved by approving the existing broad `rat-chrome` primitive surface as the completed crate API and validating it with `cargo test -p rat-chrome --offline`, `cargo check -p rat-showcase --offline`, and `cargo test -p rat-showcase --offline`.
