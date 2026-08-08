# Subwayrat Web Renderer Evidence

This document records the shared and renderer-owned evidence surface for the Ratzilla-backed Subwayrat web renderer change.

## Implemented contract

`ratcore::subwayrat_web_renderer` provides pure data contracts for:

- focused wasm/native/web check rows with pass, fail, and unsupported states;
- rendered widget and fixture identifiers;
- unsupported native-only paths with explicit reasons;
- deterministic BLAKE3 evidence hashes;
- a Ratzilla web showcase shell descriptor that does not require crossterm;
- backend-neutral widget profile diagnostics for ratatui default features and native crossterm opt-in;
- platform-neutral Ratzilla key and mouse input adapters that return shared action IDs or diagnostics;
- embedded Ratzilla mount descriptors for Meteorite-owned host elements, selected shared fixture IDs, DOM backend choice, lifecycle policy, and deterministic mount diagnostics.

`subwayrat/crates/rat-ratzilla` provides the renderer-owned shell. It keeps browser setup in the package boundary, supplies `index.html`/`Trunk.toml` assets for Trunk, initializes a Ratzilla `DomBackend` on `wasm32`, renders selected Subwayrat ratatui widgets, exposes a thin embedded mount descriptor API for caller-owned host elements, and maps concrete Ratzilla key/mouse events into the Ratcore adapter outcomes. Runtime pointer bounds now come from generation-bound host/cell/grid measurement rather than fixed `80×24` authorization. Mouse `ctrl`, `alt`, and `shift` fields are extracted into shared pointer modifiers. Narrow capture-phase DOM owners handle only omitted wheel, Meta-key, focus, composition, touch, and pointer-lifecycle facts; exact statuses and remaining limitations are in `docs/ratzilla-browser-input-lifecycle.md`.

`docs/browser-showcase-portal.md` is the repo-owned browser landing surface. It is backed by `ratcore::showcase_fixtures::built_in_browser_showcase_index`, lists both `met-showcase` and `rat-ratzilla`, and keeps launch commands, bundle commands, validation profiles, shared fixture IDs, evidence links, and visible gaps in renderer-neutral index data.

## Functional fixture architecture

The Ratzilla shell has a private, validated implementation registry for exactly four maintained fixtures:

- `dialog.basic` renders a real `rat_chrome::DialogModel` and accepts or cancels its local open state;
- `chrome.shell` composes a Ratatui shell with the real `rat_chrome::StatusBar` renderer and toggles bounded active state;
- `knowledge.workflow` consumes the immutable Ratcore knowledge projection and renders capture, outline, tags, backlinks, agenda, Markdown, search, and graph facts;
- `theme.tokens` renders styles from the real `rat_widgets::WidgetTheme` and toggles its local mode.

The knowledge adapter uses `rat-outline`, `rat-tags`, `rat-backlinks`, and `rat-fuzzy` where their contracts match projection data. It owns focus, panel, viewport, measured geometry, generation, and hit rows. It emits typed document intents and has no document or effect authority. See `docs/ratzilla-knowledge-workflow.md`.

Catalog identity, support status, evidence, and launch help remain visible around the implementation viewport, but no catalog label is treated as a render receipt. Registry validation rejects duplicate, missing, unknown, native-only, evidence-free, non-complete, and falsely complete entries. Native raw-mode and interactive nodegraph paths remain unsupported.

Selection, direct fixture-row pointer hits, activation, and cancellation use typed generation-bound messages. The reducer preserves fixture fields on stale generations, unknown IDs, disabled interactions, malformed selection, and coordinates outside rows 5–7 of the fixture list, while returning deterministic diagnostics. Physical Ratzilla events and the private implementation registry stay in `rat-ratzilla`; Ratcore receives no `Frame`, buffer, DOM, callback, or browser lifecycle authority.

## Evidence coverage

Positive tests cover:

- baseline evidence rows and deterministic evidence hashing;
- Ratzilla shell descriptors for browser-only showcase setup;
- Enter/mouse mappings to shared actions, including primary button, secondary/nonprimary button, button release, single-click, double-click, movement, enter, exit, ctrl/alt/shift mouse modifier propagation, and explicit diagnostics;
- `rat-ratzilla` evidence rows naming rendered fixture IDs and unsupported native-only paths;
- browser showcase catalog rows for Meteorite web and Subwayrat Ratzilla web, including positive fixture navigation and negative duplicate/missing/unsupported diagnostics;
- native `TestBackend` buffers with implementation-specific content for all four maintained fixtures, accepted post-reducer state, closed/disabled/malformed states, zero/tiny/clipped geometry, typed knowledge intents, and zero effect authority;
- private registry agreement plus duplicate, missing, unknown, native-only, unsupported-status, evidence-free, and false-completeness seeds;
- headless Chromium smoke coverage that serves the Trunk bundle, rejects unexpected console/runtime output, reconstructs Ratzilla span text from the live DOM, and asserts expected widget labels;
- browser interaction smoke coverage that dispatches Enter, Escape, Arrow keys, and ctrl/alt/shift primary pointer events into measured Ratzilla geometry, directly selects each maintained fixture, activates it, and verifies implementation-specific post-reducer rendered state; each exact scenario has at most three bounded infrastructure attempts;
- exact mounted resize-generation, vertical-wheel, synthetic drag lifecycle, focus, Meta-key, unavailable-touch, composition-event, repeat-rejection, old-cleanup/new-mount replacement, and idempotent cleanup scenarios with one-route, accepted-state, diagnostic, or resource-zero markers as appropriate;
- an exact mounted-browser missing-redraw negative whose intentionally absent accepted-state sentinel must fail validation after a DOM capture; labels, dispatch alone, stale geometry, duplicate routes, or post-unmount callbacks cannot pass;
- maintained ratcore fallback smoke for Ratzilla mouse event classes that are not yet all synthesized by the browser runner: single-click, double-click, movement, enter, exit, release, secondary/nonprimary, out-of-bounds, unknown buttons, and unidentified events.

Negative tests cover:

- widget wasm blocker rows that name crossterm/default-feature causes;
- embedded mount diagnostics for missing host IDs, duplicate mount keys, zero-sized hosts, unsupported backends, unsupported fixtures, and unsupported lifecycle operations;
- backend-neutral profile gaps;
- unsupported keys, unsupported modifier combinations, out-of-bounds mouse coordinates, unknown mouse buttons, unidentified Ratzilla mouse events, unavailable mouse Meta extraction in Ratzilla 0.3.1, direct-owner duplicate routes, non-finite wheel facts, stale/lost drag capture, unsupported touch counts, repeat rejection, and partial wheel-consumer/drag-capture rows in the full mouse matrix.

## Boundary

The checked-in Ratcore pure core intentionally avoids depending on browser APIs, Trunk, crossterm, or Ratzilla types. The `rat-ratzilla` shell translates concrete Ratzilla events into renderer-neutral records at the application boundary, then routes through shared pointer outcomes instead of hard-coding primary-button-only actions. Reusable Subwayrat widget crates depend on `ratatui` with default backend features disabled; native shells opt into the crossterm backend explicitly.

Meteorite embedding uses the same boundary: Meteorite owns a host element and surrounding Dioxus UI, while Ratzilla owns the embedded terminal surface and terminal-cell input. Embedded evidence is tracked separately from native Meteorite DOM parity in `docs/meteorite-ratzilla-embedding.md` and `docs/renderer-parity-matrix.md`.

Unsupported native-only paths remain visible:

- `rat-showcase.native.raw-mode`: requires crossterm terminal process I/O.
- `rat-nodegraph.examples.interactive`: owns a native crossterm event loop.

## Validation

Focused validation evidence now separates typecheck, linked artifact, browser bundle, and native smoke status:

- Baseline linked wasm blocker: `nix develop ./meteorite -c cargo build --target wasm32-unknown-unknown -p rat-ratzilla` failed with unresolved `_critical_section_1_0_acquire` and `_critical_section_1_0_release` symbols from `ratatui_core`.
- Baseline browser-bundle blocker: `nix develop ./meteorite -c trunk --version` failed with `trunk: not found` before the Meteorite dev shell added Trunk.
- Baseline stale-helper blocker: `./subwayrat/.cargo-check.sh metadata` failed with `cargo: command not found` before the helper delegated to the root dev shell.
- Maintained web gate: `./tools/check-workspace.sh subwayrat-web` emits separate receipts for `knowledge-boundary`, `wasm-typecheck`, `wasm-link`, 36-test `native-smoke`, strict Clippy, `browser-bundle`, `browser-smoke-core`, `browser-smoke`, extended `browser-interaction-smoke`, the expected-failure `browser-missing-redraw-negative`, and the source-bound `extended-input-receipt`.
- Browser portal catalog gate: `./tools/check-workspace.sh ratcore` covers positive and negative browser showcase catalog validation, Markdown portal rendering, and shared fixture navigation rows; `nix develop ./ratcore -c cargo test -p rat-ratzilla` covers the Ratzilla shell consuming shared fixture IDs, labels, evidence text, and launch context.
- Full mouse fallback evidence: `./tools/check-workspace.sh ratcore` passed with `mouse_adapter_sequence_smoke_covers_representative_event_classes`, `ratzilla_adapter_preserves_modifier_metadata`, and `mouse_adapter_preserves_ratzilla_modifier_metadata`, proving Ratzilla shared route outcomes for single-click, double-click, movement, enter, exit, release, secondary/nonprimary paths, ctrl/alt/shift modifier propagation, and deterministic diagnostics.
- Browser bundle artifact: Trunk wrote `target/workspace-validation/no-rustc-wrapper/rat-ratzilla-dist/index.html` plus the hashed JavaScript and wasm payloads.
- Browser smoke artifacts remain ignored under `target/workspace-validation/no-rustc-wrapper/`: the render rail writes `rat-ratzilla-browser-smoke/{browser-smoke-dom.html,browser-smoke-stderr.log,browser-smoke-rendered.txt}`; interaction rails write matching bounded artifacts under `rat-ratzilla-browser-interaction-smoke/{enter,escape,pointer,fixture-dialog,fixture-chrome,fixture-knowledge,fixture-theme,geometry-resize,wheel,drag,drag-cancel,focus,meta,touch-unavailable,composition,repeat,remount,lifecycle,missing-redraw}/`. The fixture rails require `Dialog accepted: closed`, `Chrome command accepted`, `intent=activate:other` with generation-bound zero-effect state, and `Theme mode accepted: light`, respectively; the negative must reject an absent redraw sentinel.
- Negative prerequisite diagnostics: `SUBWAYRAT_WEB_BUNDLER=missing-trunk-fixture ./tools/check-workspace.sh subwayrat-web` fails closed with a diagnostic naming the missing bundler, requested profile, browser-bundle scope, and `nix develop ./meteorite` setup path; `SUBWAYRAT_WEB_BROWSER=missing-chromium-fixture ./tools/check-workspace.sh subwayrat-web` does the same for the browser-smoke scope and the browser override setup path.
- Critical-section regression diagnostic: linked wasm failures containing `_critical_section_1_0_acquire` or `_critical_section_1_0_release` are reported as a missing wasm critical-section backend instead of being recorded as web-renderer success.
- Quality report: `./tools/check-workspace.sh quality` remains fail-closed on 1,776 unique unbaselined workspace Octet stable IDs (3,538 emitted findings, including duplicate target observations). It reported no finding in the touched `rat-ratzilla`, browser-smoke harness, or Ratcore browser-catalog files. No baseline, lint, severity, or aggregate exclusion was changed.
