## Why

**Receipt rot.** The host-portability matrix defines 40 required grades across 19 maintained profile/target cells. Receipts bind a bounded source-content hash, so every source change stales them, and they are only refreshed when someone reruns `tools/run-host-portability-profile.sh` by hand on a matching machine and commits the normalized output. `docs/host-portability.md` records the result: 5 of 19 cells have checked supporting receipts, and two of those (`native-iced`, `native-iced-wayland`) must be treated as stale since the 2026-11-01 Iced fork upgrade (step 5 of the upgrade procedure in `docs/iced-native-renderer.md` is still pending), leaving 3 current. Six `wasm32-unknown-unknown` cells are stale because the refreshing machine lacked the WASM target and an exact-Chromium runner, and eight Windows and macOS cells are missing. `.github/workflows/host-portability.yml` already has `native-linux`, `native-windows`, `native-macos`, `wasm-browser`, `browser-delivery`, and `aggregate` jobs, but it runs only on pull requests that touch listed paths or on manual dispatch, and its validated artifacts are never ingested into the checked matrix.

**Iced fork.** Every Iced manifest (`Cargo.toml`, `mobile/folio/app/Cargo.toml`, `mobile/iced-showcase-mobile/Cargo.toml`) pins `https://github.com/ibaryshnikov/iced` revision `1296490` (`0.15.0-dev`, commit `12964902550c35bd984d7628d646cd8190a92af6`) because 0.14.0 cannot create an Android event loop or preserve nested text at phone scale factors. The fork's delta against upstream `iced-rs/iced` is described only as "Android event-loop, font-loading, and key-conversion fixes"; nobody owns tracking it upstream, so `iced-widgets` cannot depend on a publishable release and cannot be published itself.

**Accessibility.** Native platform accessibility for Iced is `unsupported` because the pinned release exposes no accessibility API. There is no documented boundary for how Rats would adopt `accesskit` when upstream does, so the semantic projection (`project_iced_semantics`) risks being stretched into a claim it cannot support.

## What Changes

- Run the existing portability workflow on every push to `main` and on a schedule, invoking `cargo xtask matrix run --profile <p> --target <t> --grade <g>` instead of shell runners.
- Add an ingest step (`cargo xtask matrix ingest`) that validates downloaded receipts with the unchanged fail-closed rules and opens a receipt-only commit on `main` updating `docs/generated/host-portability-matrix/`; humans no longer hand-commit receipts.
- Add `kiln-fleet` self-hosted runners for the Linux WASM and exact-Chromium grades and for Linux Wayland, registered as exact targets; GitHub-hosted runners keep Windows and Apple Silicon macOS.
- Separate policy validity from freshness in the local fast check: `cargo xtask matrix check` must pass on valid policy and report stale and missing counts; `cargo xtask matrix check --require-fresh <profile>` is the release gate.
- Make `cargo xtask bless` the only way to refresh checked semantic and visual golden snapshots, exact-target bound, with `bless --check` in CI.
- Audit the Iced fork delta commit by commit, classify each as already upstream, upstreamable, or Rats-local platform glue, file upstream pull requests for the upstreamable ones, and decide between tracking an upstream release or isolating glue in a Rats-owned Android platform crate so `iced-widgets` depends only on published Iced crates.
- Enforce one Iced pin across all three Iced manifests.
- Document the AccessKit adoption boundary and its evidence requirements; native accessibility stays `unsupported`.

## Out of Scope

- Weakening any evidence rule: cross-compile, simulated, test-backend, semantic, screenshot, experimental, stale, blocked, or missing evidence still never satisfies a direct cell; Chromium and Firefox stay distinct; targets and grades are never conflated.
- Claiming Windows or macOS support before the matching runner produces a fresh direct receipt.
- Implementing AccessKit integration or any native accessibility claim.
- Maintaining a long-lived Rats fork of Iced.
- Publishing crates.

## Impact

- **Files**: `.github/workflows/host-portability.yml`; `xtask/` (`matrix run`, `matrix ingest`, `matrix check`, `bless`); `crates/rats-verify` host-portability policy (freshness reporting only); `docs/generated/host-portability-matrix/`; `docs/host-portability.md`; `docs/iced-native-renderer.md`; `docs/browser-delivery-evidence.md`; root `Cargo.toml`, `mobile/folio/app/Cargo.toml`, `mobile/iced-showcase-mobile/Cargo.toml` (only if the pin changes); possibly a new Android platform crate under `iced/crates/` if glue is isolated.
- **Operations**: `kiln-fleet` runner registration on fleet hosts; a CI bot identity allowed to push receipt-only commits to `main`.
- **Evidence**: refreshed cells only from matching direct runs; an Iced pin change regenerates every Iced artifact per the existing five-step upgrade procedure.
