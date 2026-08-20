## Phase 1: Baseline and dependency split

- [x] [serial] r[subwayrat_web_renderer.baseline_wasm_evidence] Record current wasm evidence for `ratcore`, `rat-canvas`, and at least one failing Subwayrat widget crate.
- [x] [serial] r[subwayrat_web_renderer.backend_neutral_widgets] Update reusable Subwayrat widget crate manifests so ratatui default crossterm features are not enabled by library crates.
- [x] [parallel] r[subwayrat_web_renderer.backend_neutral_widgets.scenario] Add or update positive and negative build/test coverage proving widget crates compile for wasm while native crossterm shells still opt in explicitly.

## Phase 2: Ratzilla web shell

- [x] [serial] r[subwayrat_web_renderer.ratzilla_shell] Add a Ratzilla-backed Subwayrat web showcase package with Trunk-compatible assets and a minimal render loop.
- [x] [parallel] r[subwayrat_web_renderer.input_adapters] Implement platform-neutral Ratzilla key and mouse event adapters at the web shell boundary.
- [x] [parallel] r[subwayrat_web_renderer.input_adapters.scenario] Add positive and negative adapter tests for supported keys, unsupported keys, mouse coordinates, modifier handling, and no-op unsupported events.

## Phase 3: Fixture/parity evidence and validation

- [x] [serial] r[subwayrat_web_renderer.web_showcase_evidence] Render selected Subwayrat fixtures/widgets in the Ratzilla web showcase and keep unsupported native-only paths visible with reasons.
- [x] [parallel] r[subwayrat_web_renderer.web_showcase_evidence.scenario] Add smoke or build evidence proving the web showcase compiles for `wasm32-unknown-unknown` and names rendered fixture/widget IDs.
- [x] [parallel] [depends:renderer-parity-matrix] Update renderer parity or showcase fixture evidence to include the Subwayrat Ratzilla web backend status.
- [x] [serial] [depends:verification] Run focused wasm checks, native Subwayrat checks, the Ratzilla web build/smoke check, and Cairn validation/gates.
