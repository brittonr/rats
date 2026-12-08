# Browser showcase portal

This landing surface is backed by `ratcore::showcase_fixtures::built_in_browser_showcase_index`. The index keeps browser showcase facts in pure Ratcore data while Meteorite and Ratzilla own their renderer-specific shells.

## Meteorite web showcase

- **Entry**: `meteorite.met-showcase.web`
- **Renderer**: `meteorite-dom`
- **Package**: `met-showcase`
- **Path**: `meteorite/crates/met-showcase`
- **Launch**: `nix run .#met-showcase`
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
- **Launch**: `nix run .#rat-ratzilla`
- **Bundle**: `cd subwayrat/crates/rat-ratzilla && nix develop ../../../meteorite -c trunk build --config Trunk.toml`
- **Validation**: `subwayrat-web`
- **Evidence**: `complete`
- **Fixtures**: `dialog.basic`, `chrome.shell`, `knowledge.workflow`, `theme.tokens`
- **Evidence links**: `docs/subwayrat-web-renderer.md`, `docs/ratzilla-browser-input-lifecycle.md`, `docs/workspace-validation.md`
- **Visible gaps**: raw-mode and interactive nodegraph paths remain native-only; wheel, drag-session visual replay, and mouse Meta remain partial. Per-fixture evidence does not imply whole-Subwayrat browser parity.

## Release-delivery rail

The separate heavy `browser-delivery` profile publishes self-contained release manifests and reviewed raw/gzip budgets for both maintained entries. It directly loads root and configured subpath bundles under selected MIME/CSP headers in exact Chromium and Firefox/Geckodriver coordinates. See `docs/browser-delivery-evidence.md` and `docs/generated/browser-delivery/`. This does not relabel development smoke, accessibility, persistence, application-effect permissions, security, performance, hosting, or release eligibility.

## Workbench portal

The Workbench portal is a separate application surface, not a showcase fixture row. `met-workbench` owns the Dioxus DOM pane and the one `PortalHost` session; `rat-workbench/web::mount_external` owns terminal construction and forwards normalized input. The DOM pane owns its keyboard events (`data-workbench-key-owner="dom-pane"`), and the embedded Ratzilla grid owns terminal key events, so one physical key event cannot dispatch twice into the single model. Both panes publish bounded `data-workbench-revision`, `data-workbench-tree-selected`, and `data-workbench-table-selected` facts from that one projection.

`./tools/check-workbench-browser.sh` builds both production bundles (Trunk `rat-workbench` and Dioxus `met-workbench`) and records three receipts in `target/workbench-evidence/` in Chromium 149.0.7827.53 over the DevTools protocol: `rat-workbench-exact-chromium.receipt` (sha256 `73fad70f217930ad16c6a820b0378e618b4aa9c1cd075ed16ea4ad1a3b816b5b`), `met-workbench-exact-chromium.receipt` (sha256 `96d53c57559afab1064a57a8cbecabd07d7b2744552802c9ef72e2f3ff074559`), and `portal-exact-chromium-keyboard-tree.receipt` (sha256 `7d00e8f467b36e4c227dcab5689ccec08460415096eb22e13994078439375346`). The standalone receipt proves exactly one dispatch (`revision_delta=1`), exactly one grid, `surface=rat-workbench`, `binding=standalone`, and the same tree/table selection facts as the shared model. The DOM receipt proves the host-owned model reaches the DOM pane and the embedded pane after one dispatch. The portal receipt proves three keyboard events dispatch exactly three times into the one model and both panes project equal revision, tree, and table selections. Every cell runs twice with byte-identical bounded facts; missing-bundle and missing-browser negatives fail closed, and the portal rejects a forged second-model value.

Embedded Ratzilla panes run the vendored 0.3.1 lockstep patch (`vendor/ratzilla/PATCH.md`): `DomBackend::size` measures the grid parent before `Terminal::draw` resizes its buffer, so the former `backend/dom.rs:321` panic (`index out of bounds: len 2604, index 2604`) cannot occur. The bounded facts require `backend_size` to equal the grid row, column, and cell counts (`93x28`, 2604 cells). `workbench_demo.portal.scenario` is ticked. This rail does not claim native Dioxus rendering parity, accessibility or screen-reader behavior, other browsers, targets, operating systems, or devices, pixel parity, performance, security, hosting, or release readiness.

## Validation behavior

Positive catalog coverage verifies both browser entries, stable renderer labels, supported shared fixture IDs, launch/build commands, validation profile labels, and evidence links. Negative catalog coverage rejects duplicate entry IDs, missing renderer labels, missing launch or bundle commands, complete evidence without links, unsupported entries without reasons, and unknown fixture IDs without panicking or hiding the row.

The Ratzilla shell derives navigation from the shared catalog, validates a private implementation registry, and renders real `dialog.basic`, `chrome.shell`, and `theme.tokens` Ratatui implementations in a dedicated viewport. Catalog status, evidence, and launch help remain separate context. Native buffers and mounted Chromium scenarios observe implementation-specific accepted state; label-only and missing-redraw artifacts fail closed without requiring crossterm raw mode or terminal process I/O.
