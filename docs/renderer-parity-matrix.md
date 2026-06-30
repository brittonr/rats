# Renderer parity matrix

This matrix compares Subwayrat, Meteorite, and shared Ratcore ownership at feature-family level. It is roadmap evidence: a row can justify shared core extraction, renderer adapter work, showcase evidence, documentation cleanup, or an explicit divergence decision.

Status vocabulary:

- `complete`: implemented and backed by cited evidence;
- `partial`: present but missing coverage, polish, or one renderer surface;
- `missing`: not implemented yet;
- `unsupported`: intentionally unavailable for that renderer, with a reason;
- `divergent`: intentionally different semantics, with a reason and next action.

| Feature ID | Family | Core owner | Subwayrat status | Subwayrat evidence | Meteorite status | Meteorite evidence | Unsupported / divergent reason | Next action |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `showcase.fixtures.shared` | Fixtures | `ratcore::showcase_fixtures` | complete | `docs/showcase-fixture-coverage.md`; `rat-showcase` Parity tab | complete | `docs/showcase-fixture-coverage.md`; `met-showcase` Fixture Parity section |  | Keep parity baseline fresh when fixture rows change. |
| `workspace.validation.profiles` | Workspace validation | `tools/check-workspace.sh` | complete | `docs/workspace-validation.md`; `./tools/check-workspace.sh all` | complete | `docs/workspace-validation.md`; `./tools/check-workspace.sh all` |  | Keep profile matrix and receipts aligned with wrapper help. |
| `ratcore.invariant.catalog` | Shared core invariants | `ratcore` | complete | `docs/ratcore-invariants.md`; `./tools/check-workspace.sh ratcore` | complete | `docs/ratcore-invariants.md`; `./tools/check-workspace.sh ratcore` |  | Add invariant IDs before moving more renderer logic into Ratcore. |
| `chrome.overlay.shell` | Chrome overlays | `rat-chrome`; `ratcore::chrome_primitives` | complete | `docs/popup-overlay-migration.md`; `cargo check -p rat-showcase` evidence in archived migration | complete | `docs/meteorite-overlay-semantics.md`; `met-widgets::chrome` overlay/dialog frames; `met-showcase` Desktop Chrome section | Meteorite uses shared chrome frames for desktop overlay/dialog semantics while browser-native overlays remain renderer-owned where DOM anchoring, focus, or ARIA behavior is required; parity is semantic, not pixel-identical. | Keep Meteorite overlay semantics evidence fresh when overlay surfaces change. |
| `chrome.meteorite.desktop` | Desktop chrome | `ratcore::chrome_primitives` | complete | `rat-chrome` showcase; `docs/showcase-fixture-coverage.md` chrome row | complete | `met-widgets::chrome`; `met-showcase` Desktop Chrome section; `docs/desktop-shell-capabilities.md` | Visual styling differs by renderer; parity compares action IDs, disabled state, diagnostics, truncation, and caller-owned slots. | Keep DOM/TUI snapshot artifacts fresh when chrome fixture output changes. |
| `subwayrat.web.ratzilla` | Subwayrat web renderer | `ratcore::subwayrat_web_renderer`; `rat-ratzilla` | complete | `subwayrat/crates/rat-ratzilla`; `docs/subwayrat-web-renderer.md`; wasm/native checks | unsupported |  | This is a Subwayrat ratatui-in-browser backend; Meteorite already owns its Dioxus web renderer. | Keep unsupported reason visible and update fixture IDs as `rat-ratzilla` renders more widgets. |
| `terminal.ide.shell` | Terminal IDE kit | `ratcore::terminal_ide_kit` | complete | `docs/terminal-ide-kit-showcase.md`; `rat-showcase` Terminal IDE tab; `docs/generated/replay-snapshots/workspace-shell-positive.subwayrat.txt` | partial | `docs/terminal-ide-kit-showcase.md`; `met-showcase` Workspace Shell section; `docs/interaction-replay-fixtures.md`; `docs/generated/replay-snapshots/workspace-shell-positive.meteorite.html` | Meteorite renders workspace/status shell state and now shares deterministic DOM/TUI replay artifacts; terminal/process ownership still belongs to applications. | Keep replay artifact hashes fresh when fixtures change; add app-owned terminal/process screenshots only if a renderer harness owns them. |
| `typst.export` | Documentation export | `rat-showcase` | complete | `cargo run -p rat-showcase -- --export-typst showcase.typ` evidence in `docs/rat-showcase-shell.md` | unsupported |  | Typst export is terminal-showcase documentation output; Meteorite uses web rendering/docs instead. | Keep unsupported reason visible; add web snapshot export under a separate feature ID if needed. |
| `cache.tiered` | Runtime cache | `met-cache` | unsupported |  | partial | `meteorite/crates/met-cache`; Octet debt tracked in `docs/workspace-validation.md` | Subwayrat currently has no shared cache consumer; Meteorite owns runtime cache semantics. | Decide whether any cache policy belongs in Ratcore before adding a Subwayrat row. |

## Validation

The pure validator lives in `ratcore::renderer_parity` and enforces the row contract:

- duplicate feature IDs are rejected;
- missing `subwayrat` or `meteorite` renderer entries are rejected;
- unknown statuses are rejected;
- `complete` renderer statuses require evidence;
- `unsupported` and `divergent` statuses require reasons;
- rows with parity gaps require a next action.

Positive coverage validates a complete shared row with evidence. Negative coverage validates duplicate feature IDs, missing evidence, unknown statuses, missing unsupported/divergent reasons, missing renderer labels, and missing next actions.

Evidence for this slice:

```bash
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh quality
```

Both checks passed after adding the pure `ratcore::renderer_parity` validator and matrix rows.
