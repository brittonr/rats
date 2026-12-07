# Portability CI Automation Specification Delta

## Purpose

Moves host-portability receipt production and ingestion to automated runners while keeping every fail-closed evidence rule.

## ADDED Requirements

### Requirement: Automated direct receipt production

r[portability_ci.runner_receipts] The portability workflow MUST run on every push to `main`, on a schedule, and on dispatch, MUST produce receipts only through `cargo xtask matrix run` on a runner whose exact target equals the cell's exact target, and a runner lacking a required capability MUST emit `blocked` rather than skip.

#### Scenario: A Linux runner cannot fill a Windows cell

r[portability_ci.runner_receipts.scenario]
- GIVEN a `native-windows` job scheduled onto a Linux runner by misconfiguration
- WHEN `cargo xtask matrix run --target x86_64-pc-windows-msvc` executes
- THEN it MUST emit a host/target mismatch diagnostic and no `Supported` receipt.

### Requirement: Validated receipt ingestion

r[portability_ci.ingest] `cargo xtask matrix ingest` MUST re-validate every downloaded receipt with the `rats-verify` rules (direct method, matching runner target, current source hash, current profile and command hashes, unique cell), MUST drop any failing receipt with a diagnostic, and MUST write only `docs/generated/host-portability-matrix/` in a receipt-only commit.

#### Scenario: A relabeled receipt is dropped

r[portability_ci.ingest.scenario]
- GIVEN a downloaded `wasm32-unknown-unknown` compile receipt relabeled as `x86_64-unknown-linux-gnu`
- WHEN ingest runs
- THEN the receipt MUST be dropped with a binding-mismatch diagnostic and the Linux cell MUST keep its previous state.

### Requirement: Fleet runners for WASM, Chromium, and Wayland

r[portability_ci.fleet_runners] `kiln-fleet` self-hosted runners MUST provide the `wasm32-unknown-unknown` compile grades, the exact-Chromium mounted grades, and the Linux Wayland compositor smoke, each advertising one exact target and grade set, and Chromium and Firefox receipts MUST remain distinct.

#### Scenario: Stale WASM cells refresh from a fleet run

r[portability_ci.fleet_runners.scenario]
- GIVEN the six stale `wasm32-unknown-unknown` cells and a fleet runner with the pinned toolchain's WASM target and exact Chromium
- WHEN the workflow runs on `main` and ingest completes
- THEN each cell whose grades passed MUST become `Supported` at the current source hash, and any grade that failed MUST be `Failed` or `Blocked`.

### Requirement: Validity and freshness are separate

r[portability_ci.freshness] `cargo xtask matrix check` MUST fail on any policy, schema, binding, or relabel error and MUST report stale and missing counts without failing on them, and `cargo xtask matrix check --require-fresh <profile>` MUST fail unless every declared cell of that profile is `Supported` at the current source hash.

#### Scenario: A local edit does not break the policy check

r[portability_ci.freshness.scenario]
- GIVEN a valid matrix and a local Ratcore source edit
- WHEN `cargo xtask matrix check` runs
- THEN it MUST pass and report `pure-core` cells stale, and `--require-fresh pure-core` MUST fail.

### Requirement: Goldens are blessed, not hand-edited

r[portability_ci.golden_bless] Checked semantic, replay, and visual golden snapshots MUST be refreshed only by `cargo xtask bless`, visual goldens MUST be refreshed only on a runner whose exact target matches the artifact binding, and CI MUST run `cargo xtask bless --check`.

#### Scenario: A visual golden from the wrong target is refused

r[portability_ci.golden_bless.scenario]
- GIVEN an `iced-visual` artifact bound to `x86_64-unknown-linux-gnu`
- WHEN `cargo xtask bless` runs on `aarch64-apple-darwin`
- THEN it MUST refuse to overwrite the artifact and name the target mismatch.
