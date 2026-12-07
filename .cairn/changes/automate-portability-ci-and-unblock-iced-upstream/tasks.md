## Phase 1: Freshness and ingestion

- [x] [serial] r[portability_ci.freshness] Split `cargo xtask matrix check` into policy validity (fails) and freshness reporting (counts), and add `--require-fresh <profile>`.
- [x] [parallel] r[portability_ci.freshness.scenario] After a local Ratcore edit, `matrix check` passes reporting `pure-core` stale; `--require-fresh pure-core` fails.
- [x] [serial] r[portability_ci.ingest] Implement `cargo xtask matrix ingest` with full `rats-verify` re-validation and receipt-only commit output.
- [x] [parallel] r[portability_ci.ingest.scenario] RED: the ingest test with a relabeled WASM receipt fails before re-validation is wired; GREEN: ingest drops it with a binding-mismatch diagnostic and keeps the Linux cell.

## Phase 2: Runners

- [x] [serial] r[portability_ci.runner_receipts] Switch `.github/workflows/host-portability.yml` to `cargo xtask matrix run`, add `push` to `main`, a nightly schedule, and an ingest job that pushes receipt-only commits with a scoped bot identity.
- [x] [parallel] r[portability_ci.runner_receipts.scenario] A Windows grade run on a Linux runner emits a host/target mismatch and no `Supported` receipt.
- [ ] [serial] r[portability_ci.fleet_runners] Register `kiln-fleet` self-hosted runners for WASM compile, exact-Chromium mounted grades, and Linux Wayland smoke, each labeled by exact target and grade set.
- [ ] [parallel] r[portability_ci.fleet_runners.scenario] Refresh the six stale `wasm32-unknown-unknown` cells and the stale `native-iced`/`native-iced-wayland` Linux cells from runs on `main`; record any failed or blocked grade as such.

## Phase 3: Goldens

- [x] [serial] r[portability_ci.golden_bless] Route every checked semantic, replay, and visual golden through `cargo xtask bless` with exact-target enforcement for visual artifacts; add `bless --check` to CI.
- [x] [parallel] r[portability_ci.golden_bless.scenario] `bless` on `aarch64-apple-darwin` refuses to overwrite a Linux-bound `iced-visual` artifact.

## Phase 4: Iced upstream

- [ ] [serial] r[iced_upstream.single_pin] Extend the Iced boundary check to the root, `mobile/folio/app`, and `mobile/iced-showcase-mobile` manifests.
- [ ] [parallel] r[iced_upstream.single_pin.scenario] Drifted `mobile/iced-showcase-mobile` revision fails naming both manifests.
- [ ] [serial] r[iced_upstream.fork_audit] Write `docs/iced-fork-delta.md` from the commit range up to `12964902550c35bd984d7628d646cd8190a92af6`; file upstream pull requests for `upstreamable` commits; teach the boundary check to compare the table with the pinned range.
- [ ] [parallel] r[iced_upstream.fork_audit.scenario] An omitted fork commit fails the check naming it.
- [ ] [serial] r[iced_upstream.tracking_decision] Record the track-upstream or isolate-glue decision in `docs/iced-native-renderer.md`, then execute it with the five-step upgrade procedure.
- [ ] [parallel] r[iced_upstream.tracking_decision.scenario] `cargo tree -p iced-widgets` shows only upstream Iced sources; regenerate Iced artifacts and pass `cargo xtask check iced-showcase` and both Linux native smokes.
- [x] [serial] r[iced_upstream.accesskit_boundary] Document the AccessKit boundary, evidence requirements, owner, and revisit trigger in `docs/iced-native-renderer.md`; reject semantic receipts in the native accessibility role.
- [ ] [parallel] r[iced_upstream.accesskit_boundary.scenario] With only a semantic receipt, the Iced matrix publishes native accessibility `unsupported` with owner and trigger.

## Phase 5: Closeout

- [ ] [serial] r[portability_ci.ingest] Update `docs/host-portability.md` with the current cell counts from ingested receipts. Verify: `cargo test -p rats-verify -p rats-xtask`, `cargo xtask matrix check`, `cargo xtask bless --check`, `cargo xtask check iced-showcase host-portability-matrix-policy`, a dispatched workflow run with ingest, and the Cairn gates.
