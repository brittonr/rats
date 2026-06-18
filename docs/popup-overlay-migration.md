# Popup Overlay Migration Evidence

## Scope

This note records the first independently testable popup-overlay migration slice. The selected slice is `rat-capture` because it was still computing the centered popup rectangle, clear pass, border/title chrome, and content rect locally inside its `StatefulWidget` renderer. The migrated shell now uses `rat-chrome::render_overlay_frame`; `rat-capture` still owns quick-capture state, template rendering, title/body editing content, and public widget APIs.

## Inventory

| Surface | Owner crate | Visibility | Anchor | Size policy | Clear | Chrome/style | Content owner | Slice priority | Status |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Quick capture overlay | `rat-capture` | `CaptureState.phase != Phase::Closed` | Centered | `width_pct`/`height_pct` resolved to fixed dimensions, then clamped by `rat-chrome` | `OverlayModel::with_clear(true)` | `CaptureStyle.border` and `CaptureStyle.title_bar` mapped to `OverlayStyle` | `rat-capture` renders template rows and editing fields inside `OverlayLayout.inner` | First slice: buffer-backed `StatefulWidget` needed shared shell support | Migrated |
| Branch switcher overlay | `rat-branches` | `SwitcherModel.visible` | Centered | Fixed preferred dimensions clamped by crate helper | `OverlayModel::with_clear(true)` | Branch overlay helper maps cyan chrome to `OverlayStyle` | `rat-branches` renders filter/list content in the returned inner rect | Already on `rat_chrome::overlay_frame`; tracked as prior adoption | Verified by code inspection |
| Branch comparison overlay | `rat-branches` | comparison visible and data present | Centered | Percent dimensions with minimums | `OverlayModel::with_clear(true)` | Branch overlay helper maps cyan chrome to `OverlayStyle` | `rat-branches` renders divergence and panes in the returned inner rect | Already on `rat_chrome::overlay_frame`; tracked as prior adoption | Verified by code inspection |
| Streaming search overlay | `rat-streaming` | `OutputSearch.active` | Top-right | Fixed search bar dimensions clamped to message area | `OverlayModel::with_clear(true)` | Yellow search chrome mapped to `OverlayStyle` | `rat-streaming` renders search query/match content in the returned inner rect | Already on `rat_chrome::overlay_frame`; tracked as prior adoption | Verified by code inspection |
| Rat widgets dialogs/lists/toasts | `rat-widgets` | Widget-specific open/visible state | Centered or top-right | Fixed preferred dimensions clamped by shared helper | `OverlayModel::with_clear(true)` | `WidgetTheme` mapped to `OverlayStyle` | `rat-widgets` renders list/tree/input/notification content in the returned inner rect | Already using local `popup_chrome` adapters over `rat_chrome` | Verified by code inspection |

## Regression matrix

| Surface | Required case | Evidence | Result |
| --- | --- | --- | --- |
| Quick capture overlay | Visible rendering | `template_select_overlay_uses_chrome_and_renders_templates` checks shared chrome, title shell, selected row style, and owner-rendered template content. | Pass |
| Quick capture overlay | Editing content rendering | `editing_overlay_renders_title_and_body_inside_chrome` checks owner-rendered title/body content is placed inside `OverlayLayout.inner`. | Pass |
| Quick capture overlay | Hidden no-op | `closed_overlay_is_noop` renders into a prefilled buffer and verifies closed state makes no changes. | Pass |
| Quick capture overlay | Empty content | `empty_template_list_renders_chrome_without_content` verifies an empty template list still renders chrome without content writes. | Pass |
| Quick capture overlay | Themed styles | `themed_capture_overlay_applies_custom_chrome_and_selection` verifies custom border/title and selected-row style propagation. | Pass |
| Quick capture overlay | Constrained area | `constrained_overlay_clamps_to_viewport` verifies oversized ratios are clamped by `rat-chrome` layout. | Pass |
| Quick capture overlay | Tiny viewport | `tiny_viewport_does_not_panic` renders a one-cell viewport without panic. | Pass |
| Quick capture overlay | Overflow placement/content | `overflowing_template_rows_are_clipped` verifies extra template rows are clipped to the inner rect. | Pass |
| Quick capture overlay | Showcase integration | `cargo check -p rat-showcase` validates existing showcase call sites compile without migration-specific API changes. | Pass |

## Validation commands

Baseline with the documented `subwayrat/.cargo-check.sh` toolchain path was blocked because that pinned Nix store path no longer exists in this environment and `cargo` is not on the default `PATH`. Post-change validation uses the available Nix store Rust toolchain instead.

- `cargo fmt -p rat-chrome -p rat-capture`
- `cargo test -p rat-chrome`
- `cargo test -p rat-capture`
- `cargo check -p rat-showcase`
- Regression-matrix row guard: grep required case labels in `docs/popup-overlay-migration.md`.
- Cairn proposal/design/tasks gates and lifecycle validation with the generated policy file.
- `bash ./tools/pre-commit-octet.sh` remains blocked by unrelated `rat-typst` stable ID drift (`explicit_defaults` in `subwayrat/crates/rat-typst/tests/typst_cli.rs:93`) and the generated new/stale stable ID reports under ignored `target/pre-commit/octet/`.
