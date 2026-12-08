## Phase 1: Model

- [x] [serial] r[workbench_demo.model] Add `crates/rats-workbench` with `AppModel`, `AppMessage`, effects, `update`, `subscriptions`, projections, and a deterministic built-in dataset; add the hygiene rule.
- [x] [parallel] r[workbench_demo.model.scenario] Probes adding `ratatui` and `dioxus` to the model crate fail hygiene.
- [x] [serial] r[workbench_demo.features] Implement docking, palette, virtualized table, tree, query filter, modal dialog, and theme switching via Core 10 families, `ratcore::query`, `ratcore::theme_tokens`, and catalog bindings.
- [x] [parallel] r[workbench_demo.features.scenario] Model test: palette theme command changes theme only; table selection and dialog state unchanged.

## Phase 2: Shells and cross-surface proof

- [x] [serial] r[workbench_demo.four_surfaces] Add `subwayrat/crates/rat-workbench` (TUI and Ratzilla entry), `iced/crates/iced-workbench`, `mobile/iced-workbench-mobile`, and `meteorite/crates/met-workbench`; add the cross-surface `rats-sim` fixture and receipt comparison as `cargo xtask check workbench`.
- [x] [parallel] r[workbench_demo.four_surfaces.scenario] RED: probe shell-local row filter in `iced-workbench` fails naming surface and step; GREEN: four identical receipts.
- [ ] [serial] r[workbench_demo.surface_evidence] Add Workbench runtime smokes (Linux PTY, Iced X11 and Wayland, Pixel 9 Pro Fold, exact-Chromium Meteorite and Ratzilla) and publish per-surface status with Windows, macOS, and iOS missing.
- [x] [parallel] r[workbench_demo.surface_evidence.scenario] A model receipt without a mounted run leaves the Meteorite runtime cell missing.

## Phase 3: Portal

- [x] [serial] r[workbench_demo.portal] Build the split-screen portal in `met-workbench` with one host-owned `AppModel` and the embedded Ratzilla pane via the embedding mount contract.
- [x] [parallel] r[workbench_demo.portal.scenario] Exact-Chromium test: keyboard tree selection in Ratzilla appears in the DOM pane after one dispatch; no second model value.
- [x] [serial] r[workbench_demo.time_travel] Add the append-only log, pure replay scrubbing, return-to-live, branch, and `rats-sim` export/import.
- [x] [parallel] r[workbench_demo.time_travel.scenario] 200-message session: scrub 120 → 200 equals live, no effects run, export/import reproduces the receipt; input while scrubbed is rejected.

## Phase 4: README and ratcore readiness

- [x] [serial] r[workbench_demo.readme] Rewrite `README.md` product-first within the onboarding limits; add `cargo xtask check readme-quickstart`.
- [x] [parallel] r[workbench_demo.readme.scenario] A README command naming a missing package fails with command and status.
- [x] [serial] r[ratcore_publication.package] Set Ratcore package metadata and include/exclude lists; add `cargo xtask check ratcore-publication` around `cargo package --list` and `cargo publish --dry-run -p ratcore`.
- [x] [parallel] r[ratcore_publication.package.scenario] Probe restoring `ratcore/src/host_portability.rs` fails naming the file.
- [x] [serial] r[ratcore_publication.semver] Check in the public-API inventory, semver policy, and `ratcore/CHANGELOG.md`; wire the drift check.
- [x] [parallel] r[ratcore_publication.semver.scenario] Unrecorded removal from `ratcore::query` fails naming the item.
- [x] [serial] r[ratcore_publication.fresh_targets] Declare only targets with fresh `pure-core` cells in `ratcore/README.md`; gate readiness on `cargo xtask matrix check --require-fresh pure-core`.
- [x] [parallel] r[ratcore_publication.fresh_targets.scenario] Declared stale `wasm32-unknown-unknown` fails readiness naming target and cell.
- [x] [serial] r[ratcore_publication.owner_decision] Add the inventory rule requiring a recorded owner decision and version before `published`; keep `cargo publish` out of every automated job.
- [x] [parallel] r[ratcore_publication.owner_decision.scenario] A `published` row without a recorded decision fails the inventory rail.

## Phase 5: Closeout

- [ ] [serial] r[workbench_demo.surface_evidence] Update `docs/browser-showcase-portal.md`, `docs/mobile-applications.md`, `docs/renderer-parity-matrix.md`, and `docs/package-inventory.tsv`. Verify: `cargo test -p rats-workbench -p rat-workbench -p iced-workbench -p met-workbench -p ratcore`, package-scoped `cargo fmt --check`, `cargo xtask check workbench readme-quickstart ratcore-publication hygiene`, `cargo xtask matrix check --require-fresh pure-core`, and the Cairn gates.
