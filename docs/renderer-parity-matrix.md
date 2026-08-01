# Renderer parity matrix

This matrix compares Subwayrat, Meteorite, and shared Ratcore ownership at feature-family level. It is roadmap evidence: a row can justify shared core extraction, renderer adapter work, showcase evidence, documentation cleanup, or an explicit divergence decision. Ratatui API-family adoption decisions live in `docs/ratatui-coverage.md` and are validated by `ratcore::ratatui_integration`.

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
| `application.runtime.contract` | Typed application transitions | feature-owned reducers + renderer-owned shells | complete | `docs/application-runtime.md`; typed `rat-showcase` message/update/invalidation and lifecycle tests | complete | `docs/dioxus-command-model-binding.md`; `met-hooks::use_command_model`; shared workspace/command replay evidence | Executor, render lifecycle, and scheduling intentionally diverge: Subwayrat owns Crossterm and Meteorite owns Dioxus. Parity covers typed messages/intents, accepted state, effects, and diagnostics. | Keep effect-result messages and shared reducer evidence aligned as real app-shell effects are adopted. |
| `chrome.overlay.shell` | Chrome overlays | `rat-chrome`; `ratcore::chrome_primitives` | complete | `docs/popup-overlay-migration.md`; `cargo check -p rat-showcase` evidence in archived migration | complete | `docs/meteorite-overlay-semantics.md`; `met-widgets::chrome` overlay/dialog frames; `met-showcase` Desktop Chrome section | Meteorite uses shared chrome frames for desktop overlay/dialog semantics while browser-native overlays remain renderer-owned where DOM anchoring, focus, or ARIA behavior is required; parity is semantic, not pixel-identical. | Keep Meteorite overlay semantics evidence fresh when overlay surfaces change. |
| `chrome.meteorite.desktop` | Desktop chrome | `ratcore::chrome_primitives` | complete | `rat-chrome` showcase; `docs/showcase-fixture-coverage.md` chrome row | complete | `met-widgets::chrome`; `met-showcase` Desktop Chrome section; `docs/desktop-shell-capabilities.md` | Visual styling differs by renderer; parity compares action IDs, disabled state, diagnostics, truncation, and caller-owned slots. | Keep DOM/TUI snapshot artifacts fresh when chrome fixture output changes. |
| `subwayrat.web.ratzilla` | Subwayrat web renderer | `ratcore::subwayrat_web_renderer`; `rat-ratzilla` | complete | `subwayrat/crates/rat-ratzilla`; `docs/subwayrat-web-renderer.md`; wasm/native checks | unsupported |  | This is a Subwayrat ratatui-in-browser backend; Meteorite already owns its Dioxus web renderer. | Keep unsupported reason visible and update fixture IDs as `rat-ratzilla` renders more widgets. |
| `animation.effects.logical` | Animation/effects | `ratcore::animation_parity` | complete | `rat-showcase` TachyonFX adapter; `docs/animation-parity.md`; `cargo test -p rat-showcase` | complete | `met-showcase` Animation Parity section; `docs/animation-parity.md`; `./tools/check-workspace.sh met-showcase` | Visual rendering differs: Subwayrat may use terminal-cell TachyonFX while Meteorite uses Dioxus/CSS projection. Logical IDs, progress, reduced-motion decisions, diagnostics, and BLAKE3 evidence are shared. | Keep logical animation fixtures fresh when renderer visuals change. |
| `meteorite.embedded-ratzilla.surface` | Ratzilla embedding | `ratcore::subwayrat_web_renderer`; `rat-ratzilla` | complete | `rat-ratzilla` embedded mount shell; `docs/meteorite-ratzilla-embedding.md` | partial | `met-showcase` Embedded Ratzilla Surface section; `docs/meteorite-ratzilla-embedding.md` | Meteorite embedded-Ratzilla support is complete for the host/mount boundary, but native Meteorite DOM component parity remains separate and partial. | Build native Dioxus projection only from shared data if native DOM parity is required. |
| `terminal.ide.shell` | Terminal IDE kit | `ratcore::terminal_ide_kit` | complete | `docs/terminal-ide-kit-showcase.md`; `rat-showcase` Terminal IDE tab; `docs/generated/replay-snapshots/workspace-shell-positive.subwayrat.txt` | partial | `docs/terminal-ide-kit-showcase.md`; `met-showcase` Workspace Shell section; `docs/interaction-replay-fixtures.md`; `docs/generated/replay-snapshots/workspace-shell-positive.meteorite.html` | Meteorite renders workspace/status shell state and now shares deterministic DOM/TUI replay artifacts; terminal/process ownership still belongs to applications. | Keep replay artifact hashes fresh when fixtures change; add app-owned terminal/process screenshots only if a renderer harness owns them. |
| `terminal.session.integration` | Interactive terminal sessions | none until a named application passes the consumer gate | unsupported | `docs/terminal-session-integration.md`; `tools/check-terminal-session-boundaries.sh` | unsupported | `docs/terminal-session-integration.md`; `tools/check-terminal-session-boundaries.sh` | No native/Tauri application consumer owns a PTY workflow, security policy, platform budget, or renderer pilot. Standalone browser targets cannot spawn local PTYs, and renderer-cell evidence is not process/transport evidence. | Revisit only when a maintained application proves task-output text is insufficient, then open a bounded one-consumer/one-renderer implementation Cairn; remote/browser transport requires a separate Cairn. |
| `typst.export` | Documentation export | `rat-showcase` | complete | `cargo run -p rat-showcase -- --export-typst showcase.typ` evidence in `docs/rat-showcase-shell.md` | unsupported |  | Typst export is terminal-showcase documentation output; Meteorite uses web rendering/docs instead. | Keep unsupported reason visible; add web snapshot export under a separate feature ID if needed. |
| `cache.tiered` | Runtime cache | `met-cache` | unsupported |  | partial | `meteorite/crates/met-cache`; Octet debt tracked in `docs/workspace-validation.md` | Subwayrat currently has no shared cache consumer; Meteorite owns runtime cache semantics. | Decide whether any cache policy belongs in Ratcore before adding a Subwayrat row. |

## Embedded Ratzilla surface matrix

Embedded Ratzilla rows use separate renderer columns so a mounted terminal surface cannot accidentally satisfy native Meteorite DOM parity. Rows are validated by `ratcore::renderer_parity::validate_embedded_ratzilla_surface_rows`.

| Feature ID | Family | Shared core owner | Subwayrat terminal | Subwayrat Ratzilla | Meteorite embedded Ratzilla | Meteorite native DOM | Evidence links | Divergence reason | Diagnostics coverage | Next action |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `meteorite.embedded-ratzilla.chrome-shell` | embedding | `ratcore::subwayrat_web_renderer`; `rat-ratzilla` | complete | complete | complete | partial | `docs/meteorite-ratzilla-embedding.md`; `rat-ratzilla` mount shell; `met-showcase` Embedded Ratzilla Surface section | Embedded Ratzilla renders a Subwayrat terminal surface inside a Meteorite-owned host; native Dioxus component parity remains a separate projection problem. | missing host, zero-sized host, duplicate mount, unsupported backend, unsupported fixture, unsupported lifecycle, and invalid native-DOM claim diagnostics | Build native Dioxus projection only from shared data if native DOM parity is required. |

## Full mouse support matrix

Status vocabulary for this matrix is `complete`, `partial`, `unsupported`, `blocked`, and `divergent`. Complete and partial statuses must cite evidence; unsupported, blocked, and divergent statuses must cite a reason and next action. Rows are validated by `ratcore::renderer_parity::validate_full_mouse_support_matrix`.

| Capability ID | Event class | Surface family | Shared core owner | Subwayrat terminal | Subwayrat Ratzilla | Meteorite DOM | Evidence links | Unsupported/divergent reason | Diagnostics coverage | Next action |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `mouse.click.chrome` | click | chrome/menu/status controls | `ratcore::pointer_input_routing` | complete | complete | complete | `docs/interaction-replay-fixtures.md`; `docs/generated/replay-snapshots/full-mouse-positive.subwayrat.txt`; `docs/generated/replay-snapshots/full-mouse-positive.meteorite.html`; `docs/subwayrat-web-renderer.md` | none | positive click route plus disabled-region negative replay | Keep route artifact hashes fresh when chrome hit maps change. |
| `mouse.double-click.command-palette` | double-click | command palette/list activation | `ratcore::pointer_input_routing` | complete | complete | complete | `PointerMouseReplayTarget`; `mouse_adapter_sequence_smoke_covers_representative_event_classes` | none | double-click route and unsupported button diagnostics | Keep Ratzilla fallback smoke aligned with backend event names. |
| `mouse.context.table` | context/nonprimary | table/spreadsheet/tree rows | `ratcore::pointer_input_routing` | complete | complete | complete | full-mouse replay positive; `normalize_subwayrat_mouse_input`; `normalize_ratzilla_mouse_input`; `normalize_dom_pointer_input` | none | secondary/nonprimary route plus unknown-button diagnostics | Add app-owned visual context menu screenshots when shells own them. |
| `mouse.hover.workspace-shell` | hover/move/enter/exit | workspace shell/overlay affordances | `ratcore::pointer_input_routing` | complete | complete | complete | full-mouse replay positive; Ratzilla moved/entered/exited fallback smoke; DOM/TUI route artifacts | none | stale target, disabled region, unsupported event diagnostics | Keep hover route summaries stable as workspace shell hit maps evolve. |
| `mouse.wheel.tree` | wheel/scroll | tree/table/scroll regions | `ratcore::pointer_input_routing` | complete | partial | complete | full-mouse replay positive and negative; terminal adapter wheel tests; DOM wheel adapter tests | Ratzilla/browser wheel synthesis is environment-dependent in the maintained smoke runner, so the web boundary keeps unsupported-wheel diagnostics visible instead of claiming browser smoke completion. | unsupported backend diagnostic plus route-summary artifact | Add headless wheel dispatch proof when Ratzilla exposes stable wheel events. |
| `mouse.drag.docking` | drag/capture/release/cancel | docking splitters/tabs/floating panels | `ratcore::pointer_input_routing`; `ratcore::docking` | complete | partial | complete | `pointer_outcome_to_session_event`; full-mouse replay positive/negative; `docs/docking-shared-core.md` | Ratzilla smoke proves shared pointer route labels, while drag-session visual replay remains renderer-owned. | `MissingDragStart`, `StaleCapture`, `ImpossibleGeometry` negative replay | Add browser drag session smoke when a stable Ratzilla drag synthesis path is available. |
| `mouse.selection.modifiers` | shift/control/meta selection | spreadsheet/table/tree ranges | `ratcore::pointer_input_routing` | complete | partial | complete | full-mouse replay positive; adapter modifier fields; `ratzilla_adapter_preserves_modifier_metadata`; `mouse_adapter_preserves_ratzilla_modifier_metadata`; `docs/pointer-input-routing.md`; `docs/subwayrat-web-renderer.md` | Ratzilla 0.3.1 exposes mouse `ctrl`, `alt`, and `shift` but not mouse `meta`, so web parity stays partial only for the missing meta-key field. | modifier route coverage, ctrl/alt/shift browser smoke evidence, unsupported modifier diagnostics, and explicit meta-unavailable evidence | Track Ratzilla mouse meta-key exposure or decide whether shared selection parity can omit meta for the web backend. |

## Shared-core candidate inventory

Shared-core candidates use the same evidence discipline as renderer parity rows, but the decision axis is where the pure contract should live. `ratcore` accepts only deterministic data, validation, reducers, projections, and layout helpers; renderer event loops, terminal/browser handles, DOM/ratatui buffers, filesystem/process integration, and component lifecycles stay in renderer-owned shells.

| Feature ID | Family | Subwayrat owner/status | Meteorite owner/status | Proposed Ratcore owner | Extraction status | Evidence links | Renderer-owned / divergent reason | Next action |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `renderer.parity.shared-core-inventory` | Parity evidence | `docs/renderer-parity-matrix.md` inventory | `docs/renderer-parity-matrix.md` inventory | `ratcore::renderer_parity::ContractCandidate` | extracted | `validate_contract_candidates`; positive and negative `ratcore::renderer_parity` tests |  | Keep inventory rows fresh when shared-core decisions change. |
| `workspace.shell.core` | Terminal IDE kit | `rat-showcase` Terminal IDE tab consumes `ratcore::terminal_ide_kit` | `met-showcase` Workspace Shell consumes workspace shell projections | `ratcore::terminal_ide_kit` | extract-now | `docs/terminal-ide-kit-showcase.md`; workspace shell unit tests; replay snapshots |  | Split workspace shell into responsibility-focused pure modules while preserving public re-exports. |
| `chrome.menu.navigation-layout` | Chrome primitives | `rat-chrome` owns menu bar navigation/layout/rendering | Meteorite has semantic desktop chrome but not ratatui menu rendering | `renderer-owned: rat-chrome` | renderer-owned | `rat-chrome` menu bar tests; `rat-showcase` Chrome tab | Menu/dropdown rendering depends on ratatui buffers and terminal chrome style, while only the pure navigation/layout seam is shareable by pattern. | Keep model/nav/layout renderer-free inside `rat-chrome`; do not move ratatui rendering into `ratcore`. |
| `pointer.mouse.routing` | Pointer input | Subwayrat terminal and Ratzilla adapters delegate to shared routes | Meteorite DOM adapter delegates to shared routes | `ratcore::pointer_input_routing` | extracted | `docs/pointer-input-routing.md`; full mouse support matrix; positive/negative replay fixtures |  | Keep route diagnostics stable when renderer adapters add event classes. |
| `theme.tokens.palette` | Theme tokens | Subwayrat consumes generated token previews | Meteorite consumes generated token previews | `ratcore::theme_tokens` | extracted | `docs/theme-token-previews.md`; `ratcore` theme-token tests |  | Keep generated tokens and drift guards aligned with renderer palettes. |

Extraction status vocabulary: `extract-now`, `extracted`, `renderer-owned`, `blocked`, `intentionally-divergent`, and `needs-evidence`. Extracted rows must cite positive and negative tests. Renderer-owned and intentionally divergent rows must include a reason. Incomplete rows must include a next action.

## Validation

The pure validator lives in `ratcore::renderer_parity` and enforces the row contract:

- duplicate feature IDs are rejected;
- missing `subwayrat` or `meteorite` renderer entries are rejected;
- unknown statuses are rejected;
- `complete` renderer statuses require evidence;
- `unsupported` and `divergent` statuses require reasons;
- rows with parity gaps require a next action.

The full mouse validator additionally enforces stable capability IDs, required `subwayrat-terminal`, `subwayrat-ratzilla`, and `meteorite-dom` renderer cells, diagnostic coverage, complete/partial evidence, unsupported/blocked/divergent reasons, and next actions for gaps.

The shared-core candidate validator is exposed as `ratcore::renderer_parity::validate_contract_candidates`; it enforces duplicate feature IDs, required family/renderer-status/proposed-owner/status fields, known extraction status vocabulary, extracted rows with evidence and tests, renderer-owned/divergent reasons, and next actions for incomplete extraction decisions.

The embedded Ratzilla validator is exposed as `ratcore::renderer_parity::validate_embedded_ratzilla_surface_rows`; it enforces separate Subwayrat terminal, Subwayrat Ratzilla, Meteorite embedded-Ratzilla, and Meteorite native-DOM columns, diagnostics coverage, gap next actions, and rejects native DOM completion based only on embedded evidence.

Positive coverage validates a complete shared row with evidence, animation parity rows, a valid full-mouse matrix, valid embedded Ratzilla rows, and valid shared-core candidate rows for extracted and renderer-owned decisions. Negative coverage validates duplicate feature IDs, missing evidence, missing tests, unknown statuses, missing unsupported/divergent reasons, missing renderer labels, missing diagnostics coverage, invalid embedded/native DOM status relationships, missing proposed owners, and missing next actions.

Evidence for this slice:

```bash
./tools/check-workspace.sh ratcore
./tools/check-workspace.sh met-showcase
nix develop ./ratcore -c cargo test -p rat-ratzilla
nix develop ./ratcore -c cargo test -p rat-showcase
./tools/check-workspace.sh quality
```

Both checks passed after adding the pure `ratcore::renderer_parity` validator and matrix rows.
