## Why

The 2026-10-31 accessibility-review remediation landed behavior in source and docs without recording it in the accepted Cairn specs: notification live status nodes, the one-focus-model tree with caller selection, listbox/tree typeahead, spreadsheet grid roles, the large-text contrast tier, density renderer units, platform motion-preference sources, and the tooltip contract. `cairn validate` therefore reports zero active changes while the maintained specifications still describe the pre-change contracts. Docs alone cannot bind future work.

## What Changes

- Add `notification_activity_center.toast_status_nodes`: visible toasts project as status nodes with severity-selected politeness.
- Add `tree_interaction.focus_model` and `tree_interaction.typeahead`: roving tabindex is the only focus model, `aria-selected` follows caller selection, and printable characters move to the next matching visible row.
- Add `listbox_model.typeahead`: a non-editable listbox moves the active identity by label prefix without changing the query.
- Add `spreadsheet_interaction.grid_semantics`: accepted state projects Grid/GridCell nodes with a bounded visible window and cursor selection.
- Add `theme_tokens.large_text_floor` and `theme_tokens.density_renderer_units`: a separate 3:1 large-text tier and per-renderer target projection.
- Add `animation_runtime.preference_sources`: shells observe platform motion preference and send it as a message; no renderer reads it in view/render.
- Add `focus_accessibility.tooltip_contract`: the primitive owns role/describedby/Escape, and a tooltip is never the only accessible name of a control.

## Out of Scope

- The mounted modal focus scenario in issue #5; it needs the `dx`/wasm-bindgen browser harness build path that is not available on this host.
- Regenerating the checked-in Nickel theme artifacts; no in-repo generator exists, so density projection is recorded as a Rust mapping over accepted metrics.
- A terminal reduced-motion subscription API; terminal hosts expose no standard preference source.
- A local tooltip hover bridge; pointer-onto-content behavior remains owned by the pinned primitive.

## Impact

- **Files**: `ratcore/src/notification/activity.rs`, `ratcore/src/headless/{listbox,tree_interaction}.rs`, `ratcore/src/palette/{contrast.rs,adaptive/model.rs}`, `rat-widgets/src/notification_paint.rs`, `rat-spreadsheet/src/semantics.rs`, `met-widgets/src/{alert.rs,searchable_select.rs}`, `met-tree/src/tree.rs`, `met-overlay/src/{toast,tooltip}.rs`, the three showcase shells, and the docs named by each requirement.
- **Dependencies**: `rat-spreadsheet` gains the existing workspace `ratcore` path dependency; no external dependency is added.
- **Compatibility**: Toast roles and tree ARIA change rendered markup; `aria-activedescendant` is removed from the Meteorite tree; `Alert` gains defaulted role/live props. No public API is removed.
- **Testing**: package suites for ratcore, rat-widgets, rat-spreadsheet, rat-showcase, met-tree, met-widgets, met-overlay, met-showcase, iced-widgets, and iced-showcase, plus `cargo check -p met-showcase --target wasm32-unknown-unknown`.
