## Phase 1: API rule and candidate inventory

- [ ] [serial] r[ratatui_integration.reference_widget_impls] Document the workspace rule for reference-based Ratatui widget impls and inventory existing render APIs by widget family.
- [ ] [parallel] r[ratatui_integration.reference_widget_impls.scenario] Identify positive candidates where `Widget for &Type` or `StatefulWidget for &Type` can be added without public API changes.
- [ ] [parallel] r[ratatui_integration.reference_widget_impls.validation] Identify negative candidates where state ownership, overlay composition, or backend access requires a compatibility shell first.

## Phase 2: Trait adoption slices

- [ ] [serial] r[ratatui_integration.reference_widget_impls] Add reference-based impls to the first selected `rat-widgets` components and delegate compatibility render methods where practical.
- [ ] [parallel] r[ratatui_integration.reference_widget_impls.scenario] Add positive tests proving a widget reference can be rendered repeatedly without reconstruction or state loss.
- [ ] [parallel] r[ratatui_integration.reference_widget_impls.validation] Add negative tests for zero-area buffers, invalid model state, stale selection, and hidden/disabled widgets.

## Phase 3: Validation

- [ ] [serial] [depends:verification] Run focused package tests, affected `rat-showcase` checks, docs updates, local Cairn structure checks, and Cairn validation/gates when the CLI is available.
