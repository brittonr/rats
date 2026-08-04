# Browser showcase portal

This landing surface is backed by `ratcore::showcase_fixtures::built_in_browser_showcase_index`. The index keeps browser showcase facts in pure Ratcore data while Meteorite and Ratzilla own their renderer-specific shells.

## Meteorite web showcase

- **Entry**: `meteorite.met-showcase.web`
- **Renderer**: `meteorite-dom`
- **Package**: `met-showcase`
- **Path**: `meteorite/crates/met-showcase`
- **Launch**: `cd meteorite/crates/met-showcase && nix develop ../.. -c dx serve`
- **Bundle**: `cd meteorite/crates/met-showcase && nix develop ../.. -c dx build --platform web`
- **Validation**: `meteorite-showcase-web`
- **Evidence**: `complete`
- **Fixtures**: `dialog.basic`, `chrome.shell`, `knowledge.workflow`, `theme.tokens`
- **Evidence links**: `meteorite/README.md`, `docs/meteorite-showcase-web-runtime.md`, `docs/workspace-validation.md`
- **Visible gaps**:

### Focused accessibility runtime rail

The separate `browser-accessibility-runtime` profile mounts only maintained Ratcore menu/dialog and tree semantics through Meteorite's production DOM projection and captures a pinned Chromium accessibility tree. It is not the production showcase smoke profile and does not widen the bounded `met-showcase` evidence above. Exact browser/tool identity, receipts, privacy bounds, and screen-reader/native/cross-platform limitations are in `docs/browser-accessibility-runtime.md`; production showcase scenarios and non-claims are in `docs/meteorite-showcase-web-runtime.md`.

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
- **Evidence links**: `docs/subwayrat-web-renderer.md`, `docs/ratzilla-browser-input-lifecycle.md`, `docs/workspace-validation.md`
- **Visible gaps**: `knowledge.workflow` is not admitted because no Ratzilla knowledge-widget interaction adapter exists; raw-mode and interactive nodegraph paths remain native-only; wheel, drag-session visual replay, and mouse Meta remain partial. Per-fixture evidence does not imply whole-Subwayrat browser parity.

## Release-delivery rail

The separate heavy `browser-delivery` profile publishes self-contained release manifests and reviewed raw/gzip budgets for both maintained entries. It directly loads root and configured subpath bundles under selected MIME/CSP headers in exact Chromium and Firefox/Geckodriver coordinates. See `docs/browser-delivery-evidence.md` and `docs/generated/browser-delivery/`. This does not relabel development smoke, accessibility, persistence, application-effect permissions, security, performance, hosting, or release eligibility.

## Validation behavior

Positive catalog coverage verifies both browser entries, stable renderer labels, supported shared fixture IDs, launch/build commands, validation profile labels, and evidence links. Negative catalog coverage rejects duplicate entry IDs, missing renderer labels, missing launch or bundle commands, complete evidence without links, unsupported entries without reasons, and unknown fixture IDs without panicking or hiding the row.

The Ratzilla shell derives navigation from the shared catalog, validates a private implementation registry, and renders real `dialog.basic`, `chrome.shell`, and `theme.tokens` Ratatui implementations in a dedicated viewport. Catalog status, evidence, and launch help remain separate context. Native buffers and mounted Chromium scenarios observe implementation-specific accepted state; label-only and missing-redraw artifacts fail closed without requiring crossterm raw mode or terminal process I/O.
