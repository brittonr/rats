## Phase 1: Menu bar seam

- [x] [serial] r[chrome_primitives.widget_module_seams] Inventory `rat-chrome` primitives that mix model, navigation, layout, style, and rendering concerns; select `MenuBar` as the first extraction.
- [x] [serial] r[chrome_primitives.menu_bar_module_contract] Create the `menu_bar/*` module structure and move model/navigation/layout/render code behind stable re-exports.
- [x] [parallel] r[chrome_primitives.public_api_reexports] Add compile-time coverage through existing dependent crates so current public imports continue to resolve.

## Phase 2: Pure cores and tests

- [x] [serial] r[chrome_primitives.pure_widget_reducers] Extract menu activation, dropdown focus, submenu traversal, and disabled/separator skipping into deterministic reducer helpers.
- [x] [parallel] r[chrome_primitives.pure_widget_layout.scenario] Extract dropdown width, clipping, truncation, anchor, and constrained-rectangle calculations into pure layout helpers with positive tests.
- [x] [parallel] r[chrome_primitives.pure_widget_reducers.scenario] Add negative tests for empty menus, all-disabled menus, invalid active indices, tiny rectangles, overflow labels, submenu edge cases, and impossible dropdown dimensions.

## Phase 3: Apply and verify pattern

- [x] [serial] r[chrome_primitives.widget_module_seams.scenario] Apply the same split only to other `rat-chrome` primitives that exceed one responsibility and have meaningful pure seams.
- [x] [parallel] r[chrome_primitives.public_api_reexports.scenario] Verify `rat-showcase` Chrome tab and downstream examples continue to use stable imports or documented compatibility shims.
- [x] [serial] [depends:verification] Run focused `rat-chrome` and dependent showcase checks plus Cairn validation/gates for `split-rat-chrome-widget-seams`.
