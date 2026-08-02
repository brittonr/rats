# Browser showcase portal

This landing surface is backed by `ratcore::showcase_fixtures::built_in_browser_showcase_index`. The index keeps browser showcase facts in pure Ratcore data while Meteorite and Ratzilla own their renderer-specific shells.

## Meteorite web showcase

- **Entry**: `meteorite.met-showcase.web`
- **Renderer**: `meteorite-dom`
- **Package**: `met-showcase`
- **Path**: `meteorite/crates/met-showcase`
- **Launch**: `cd meteorite/crates/met-showcase && nix develop ../.. -c dx serve`
- **Bundle**: `cd meteorite/crates/met-showcase && nix develop ../.. -c dx build --platform web`
- **Validation**: `met-showcase`
- **Evidence**: `partial`
- **Fixtures**: `dialog.basic`, `chrome.shell`, `knowledge.workflow`, `theme.tokens`
- **Evidence links**: `meteorite/README.md`, `docs/workspace-validation.md`
- **Visible gaps**: `met-showcase has package validation but no maintained root browser-smoke profile yet`

### Focused accessibility runtime rail

The separate `browser-accessibility-runtime` profile mounts only maintained Ratcore menu/dialog and tree semantics through Meteorite's production DOM projection and captures a pinned Chromium accessibility tree. It is not a general showcase portal smoke test and does not change the partial `met-showcase` entry above. Exact browser/tool identity, receipts, privacy bounds, and screen-reader/native/cross-platform limitations are in `docs/browser-accessibility-runtime.md`.

## Subwayrat Ratzilla web showcase

- **Entry**: `subwayrat.ratzilla.web`
- **Renderer**: `subwayrat-ratzilla-web`
- **Package**: `rat-ratzilla`
- **Path**: `subwayrat/crates/rat-ratzilla`
- **Launch**: `cd subwayrat/crates/rat-ratzilla && nix develop ../../../meteorite -c trunk serve --config Trunk.toml`
- **Bundle**: `cd subwayrat/crates/rat-ratzilla && nix develop ../../../meteorite -c trunk build --config Trunk.toml`
- **Validation**: `subwayrat-web`
- **Evidence**: `complete`
- **Fixtures**: `dialog.basic`, `chrome.shell`, `theme.tokens`
- **Evidence links**: `docs/subwayrat-web-renderer.md`, `docs/workspace-validation.md`
- **Visible gaps**: 

## Validation behavior

Positive catalog coverage verifies both browser entries, stable renderer labels, supported shared fixture IDs, launch/build commands, validation profile labels, and evidence links. Negative catalog coverage rejects duplicate entry IDs, missing renderer labels, missing launch or bundle commands, complete evidence without links, unsupported entries without reasons, and unknown fixture IDs without panicking or hiding the row.

The Ratzilla shell derives its fixture navigation from the shared catalog and displays each selected fixture ID, label, renderer support status, evidence text, and launch context without requiring crossterm raw mode or terminal process I/O.
