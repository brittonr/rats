# Grapheme-safe terminal text in rat-chrome

`rat-chrome` now measures, truncates, ellipsizes, and wraps terminal text through one renderer-owned module: `rat_chrome::terminal_text`. Every operation segments text into extended grapheme clusters first and measures each cluster with the workspace Unicode cell-width policy (`unicode_width` over the whole cluster, the same policy as `rat-selection` snapshots). No render module keeps a private replacement helper.

Accepted requirements are in `.cairn/specs/chrome-primitives/spec.md`; implementation history is archived with `make-terminal-text-grapheme-safe`.

## Source and dependency record

Revision `ff399f23dda05751c4774d1d13a8421473db0fdc` of `kristoferlund/ratcn` was reviewed as an MIT-licensed behavioral reference for `text_width.rs` grapheme-aware measurement. No source region was copied: the module is independently authored from the accepted contract and public Unicode behavior, so no MIT notice distribution obligation was triggered. The `ratcn` runtime, component traits, theme schema, and key map remain unadopted.

The module adds `unicode-segmentation = "=1.13.3"` (`MIT OR Apache-2.0`) to the narrow Subwayrat renderer slice, matching the version already pinned for `rat-selection`. `unicode-width 0.2.2` remains the cell-width authority. Both compile for `wasm32-unknown-unknown` through the reusable Subwayrat WASM profile. Ratcore keeps exactly `blake3` and gains no terminal-cell, Ratatui, `ratcn`, or component-runtime dependency; this is asserted by `tests/terminal_text_boundaries.rs`.

Terminal-palette rendering of ambiguous-width characters, font shaping, and cross-terminal glyph appearance remain unsupported claims. Cell-width evidence is numeric table evidence only.

## Inventory

Five render modules each carried byte-identical private `truncate_to_width` + `text_width_u16` pairs (tooltip also carried a char-based wrapper):

| Module | Private helpers removed | Unicode behavior before | Migration action |
| --- | --- | --- | --- |
| `heading.rs` | `truncate_to_width`, `text_width_u16` | char walk split ZWJ/flag/skin-tone clusters | `truncate_to_width_with_ellipsis`, `text_width` |
| `tooltip.rs` | `truncate_to_width`, `text_width_u16`, `wrap_single_line`, `wrap_tooltip_content` | char walk split clusters and dropped no-fit rows | `wrap_bounded`, `truncate_to_width`, `text_width` |
| `breadcrumb.rs` | `truncate_to_width`, `text_width_u16` | char walk split clusters | `truncate_to_width_with_ellipsis`, `text_width`, shared `ELLIPSIS`/`ELLIPSIS_WIDTH` |
| `toolbar.rs` | `truncate_to_width`, `text_width_u16` | char walk split clusters | `truncate_to_width_with_ellipsis`, `text_width` |
| `menu_bar.rs` | `truncate_to_width`, `text_width_u16` | char walk split clusters | `truncate_to_width_with_ellipsis`, `text_width` (label, accel, marker, separator) |

Compatibility fixtures: the pre-existing 75 unit and 8 integration ASCII tests bound title bar, tooltip, breadcrumb, toolbar, menu bar, dropdown, dialog, context menu, and overlay buffers. All pass unchanged after migration, so ASCII output is byte-stable.

## Terminal text model

r[chrome_primitives.terminal_text_model]

`text_width` saturates at `u16::MAX`. Plain truncation returns the longest grapheme prefix whose total width fits; it never returns half of a wide grapheme and returns empty when no grapheme fits. Ellipsis truncation is a separate operation that reserves the one-cell ellipsis first: a zero-cell budget renders empty and a budget of at most one cell renders only the ellipsis. Wrapping preserves explicit newlines, prefers ASCII-space boundaries, trims boundary spaces, gives an overwide grapheme its own row, and returns exactly one row per explicit line at zero width, so it always terminates.

## Validation

Focused commands (from the repository root):

```bash
./subwayrat/.cargo-check.sh test -p rat-chrome
./subwayrat/.cargo-check.sh fmt -p rat-chrome -- --check
./subwayrat/.cargo-check.sh clippy -p rat-chrome --all-targets
nix develop ./meteorite -c cargo check --locked -p rat-chrome -p rat-ratzilla --target wasm32-unknown-unknown
```

- Pre-change failure: `tests/terminal_text_grapheme.rs` failed 5/5 (`rendered label "👨\u{200d}…"` split a ZWJ family; `"👍…"` split a skin-tone pair; `"🇺🇸🇯"` split a flag; two wrapping failures split clusters).
- Post-change: 93 unit + 20 integration tests pass, including the 5 grapheme regressions and all 83 pre-existing ASCII-binding tests.
- Consumer suites pass unchanged: `rat-branches` 35, `rat-capture` 13, `rat-leaderkey` 42, `rat-streaming` 36, `rat-widgets` 158.
- Unicode coverage: CJK, combining marks, emoji ZWJ families, regional-indicator flags, skin-tone modifiers, variation selectors, zero width, narrow width, overwide graphemes, explicit/empty lines, overlong words, saturation.
- `tests/terminal_text_boundaries.rs` scans every `rat-chrome` source file for reintroduced private helpers and asserts Ratcore's manifest rejects `ratatui`, `unicode-width`, `unicode-segmentation`, `ratcn`, `ratzilla`, and `tachyonfx`.
- Clippy: no findings in `rat-chrome` sources (`--all-targets`); remaining diagnostics are pre-existing ratcore dependency warnings.
- Unicode corrections are the previously-split clusters now staying whole; no other Unicode output change was accepted.

Pre-existing workspace note: `tools/check-workspace.sh wasm-library-coverage` fails on `origin/main` because `rat-glyph` (commit `4b4052a`) entered the workspace without regenerating `docs/generated/wasm-library-coverage/profiles.tsv` (checked artifact lists 27 Subwayrat packages; the generator now emits 28 including `rat-glyph`, and the script still requires exactly 27). This staleness exists on `origin/main` with no local edits and is not caused by this change; the focused wasm32 compile evidence above covers the rat-chrome dependency boundary until that profile is regenerated by its owning change.
