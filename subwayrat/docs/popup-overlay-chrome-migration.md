# Popup overlay chrome migration inventory

This inventory records popup and overlay shells migrated to `rat-chrome` while leaving each owning crate responsible for specialized content rendering.

| Surface | Crate | Visibility condition | Placement | Size policy | Clear/backdrop | Border/title style | Content owner | Validation |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `SelectList` | `rat-widgets` | `model.visible` | centered | fixed width, item-count height, clamped to viewport margin | clears overlay rect, no backdrop | `WidgetTheme::primary` | `rat-widgets` list rows and selection style | `cargo test -p rat-widgets --offline` |
| `GridSelect` | `rat-widgets` | `model.visible` | centered | columns × fixed cell width, row-count height, clamped to viewport margin | clears overlay rect, no backdrop | `WidgetTheme::primary` | `rat-widgets` grid cell rendering and empty state | `cargo test -p rat-widgets --offline` |
| `TreeView` | `rat-widgets` | `model.visible` | centered | fixed width/height, clamped to viewport margin | clears overlay rect, no backdrop | default blue or themed primary | `rat-widgets` tree flattening, indentation, and selection styles | `cargo test -p rat-widgets --offline` |
| `Notification` | `rat-widgets` | caller renders active notification | top-right toast offset | fixed toast width/height clamped to viewport | clears overlay rect, no backdrop | level color from `WidgetTheme` | `rat-widgets` message text and TTL state | `cargo test -p rat-widgets --offline` |
| `LeaderMenu::render` | `rat-leaderkey` | `visible()` and current menu exists | centered | content-derived width and item-count height, clamped to viewport margin | clears overlay rect, no backdrop | cyan title, dark-gray border | `rat-leaderkey` menu rows, breadcrumb title text, and hints | `cargo test -p rat-leaderkey --offline` |
| `NodeSwitcher` | `rat-branches` | `model.visible` | centered | fixed width/height clamped to viewport margin | clears overlay rect, no backdrop | cyan title and border | `rat-branches` filter input, branch rows, preview rows, and scrolling | `cargo test -p rat-branches --offline` |
| `BranchCompareView` | `rat-branches` | `model.visible` and comparison exists | centered | 80% viewport with minimums, clamped to viewport margin | clears overlay rect, no backdrop | cyan title and border | `rat-branches` divergence summary and split comparison panes | `cargo test -p rat-branches --offline` |
| Search overlay | `rat-streaming` | `search.active` | top-right offset | fixed search width/height clamped to viewport | clears overlay rect, no backdrop | yellow title and border | `rat-streaming` mode label, query, cursor, and match status | `cargo test -p rat-streaming --offline` |

## Migration slices

1. `rat-widgets` popups: `SelectList`, `GridSelect`, `TreeView`, and `Notification` share a crate-local overlay helper and validate with `cargo test -p rat-widgets --offline`.
2. Command and branch overlays: `LeaderMenu::render`, `NodeSwitcher`, and `BranchCompareView` preserve public render APIs and validate with `cargo test -p rat-leaderkey --offline` plus `cargo test -p rat-branches --offline`.
3. Streaming search overlay: `render_search_overlay` keeps mode/query rendering local and validates with `cargo test -p rat-streaming --offline`.
4. Showcase integration: existing call sites validate with `cargo check -p rat-showcase --offline` and `cargo test -p rat-showcase --offline`.
