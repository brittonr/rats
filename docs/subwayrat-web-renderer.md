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

`subwayrat/crates/rat-ratzilla` provides the renderer-owned shell. It keeps browser setup in the package boundary, supplies `index.html`/`Trunk.toml` assets for Trunk, initializes a Ratzilla `DomBackend` on `wasm32`, renders selected Subwayrat ratatui widgets, exposes a thin embedded mount descriptor API for caller-owned host elements, and maps concrete Ratzilla key/mouse events into the Ratcore adapter outcomes. Mouse `ctrl`, `alt`, and `shift` fields are extracted into shared pointer modifiers; Ratzilla 0.3.1 does not expose a mouse `meta` field, so that limitation remains explicit.

`docs/browser-showcase-portal.md` is the repo-owned browser landing surface. It is backed by `ratcore::showcase_fixtures::built_in_browser_showcase_index`, lists both `met-showcase` and `rat-ratzilla`, and keeps launch commands, bundle commands, validation profiles, shared fixture IDs, evidence links, and visible gaps in renderer-neutral index data.

## Evidence coverage

Positive tests cover:

- baseline evidence rows and deterministic evidence hashing;
- Ratzilla shell descriptors for browser-only showcase setup;
- Enter/mouse mappings to shared actions, including primary button, secondary/nonprimary button, button release, single-click, double-click, movement, enter, exit, ctrl/alt/shift mouse modifier propagation, and explicit diagnostics;
- `rat-ratzilla` evidence rows naming rendered fixture IDs and unsupported native-only paths;
- browser showcase catalog rows for Meteorite web and Subwayrat Ratzilla web, including positive fixture navigation and negative duplicate/missing/unsupported diagnostics;
- native `TestBackend` smoke rendering for the Ratzilla showcase frame;
- headless Chromium smoke coverage that serves the Trunk bundle, rejects unexpected console/runtime output, reconstructs Ratzilla span text from the live DOM, and asserts expected widget labels;
- browser interaction smoke coverage that dispatches Enter, Escape, and ctrl/alt/shift primary pointer events into the Ratzilla grid and verifies Ratcore action/modifier labels;
- maintained ratcore fallback smoke for Ratzilla mouse event classes that are not yet all synthesized by the browser runner: single-click, double-click, movement, enter, exit, release, secondary/nonprimary, out-of-bounds, unknown buttons, and unidentified events.

Negative tests cover:

- widget wasm blocker rows that name crossterm/default-feature causes;
- embedded mount diagnostics for missing host IDs, duplicate mount keys, zero-sized hosts, unsupported backends, unsupported fixtures, and unsupported lifecycle operations;
- backend-neutral profile gaps;
- unsupported keys, unsupported modifier combinations, out-of-bounds mouse coordinates, unknown mouse buttons, unidentified Ratzilla mouse events, unavailable mouse meta-key extraction in Ratzilla 0.3.1, and backend-missing wheel/drag capabilities recorded as partial rows in the full mouse matrix.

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
- Maintained web gate: `./tools/check-workspace.sh subwayrat-web` passed after the fix and emitted separate receipts for `wasm-typecheck`, `wasm-link`, `native-smoke`, `browser-bundle`, `browser-smoke-core`, `browser-smoke`, and `browser-interaction-smoke`.
- Browser portal catalog gate: `./tools/check-workspace.sh ratcore` covers positive and negative browser showcase catalog validation, Markdown portal rendering, and shared fixture navigation rows; `nix develop ./ratcore -c cargo test -p rat-ratzilla` covers the Ratzilla shell consuming shared fixture IDs, labels, evidence text, and launch context.
- Full mouse fallback evidence: `./tools/check-workspace.sh ratcore` passed with `mouse_adapter_sequence_smoke_covers_representative_event_classes`, `ratzilla_adapter_preserves_modifier_metadata`, and `mouse_adapter_preserves_ratzilla_modifier_metadata`, proving Ratzilla shared route outcomes for single-click, double-click, movement, enter, exit, release, secondary/nonprimary paths, ctrl/alt/shift modifier propagation, and deterministic diagnostics.
- Browser bundle artifact: Trunk wrote `target/workspace-validation/no-rustc-wrapper/rat-ratzilla-dist/index.html` plus the hashed JavaScript and wasm payloads.
- Browser smoke artifacts: the headless render smoke wrote `target/workspace-validation/no-rustc-wrapper/rat-ratzilla-browser-smoke/browser-smoke-dom.html`, `browser-smoke-stderr.log`, and `browser-smoke-rendered.txt`; interaction smoke wrote matching artifacts under `target/workspace-validation/no-rustc-wrapper/rat-ratzilla-browser-interaction-smoke/{enter,escape,pointer}/`, with the pointer mode asserting `modifiers=Ctrl+Alt+Shift` from the live Ratzilla grid.
- Negative prerequisite diagnostics: `SUBWAYRAT_WEB_BUNDLER=missing-trunk-fixture ./tools/check-workspace.sh subwayrat-web` fails closed with a diagnostic naming the missing bundler, requested profile, browser-bundle scope, and `nix develop ./meteorite` setup path; `SUBWAYRAT_WEB_BROWSER=missing-chromium-fixture ./tools/check-workspace.sh subwayrat-web` does the same for the browser-smoke scope and the browser override setup path.
- Critical-section regression diagnostic: linked wasm failures containing `_critical_section_1_0_acquire` or `_critical_section_1_0_release` are reported as a missing wasm critical-section backend instead of being recorded as web-renderer success.
