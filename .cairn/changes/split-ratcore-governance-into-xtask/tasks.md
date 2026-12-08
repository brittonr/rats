## Phase 1: Scaffold and classify

- [x] [serial] r[rats_xtask.cli] Add `xtask/` (package `rats-xtask`, `publish = false`), `crates/rats-verify` (`publish = false`), root workspace members, and the `.cargo/config.toml` `xtask` alias; implement `list` and argument parsing.
- [x] [parallel] r[rats_xtask.cli.scenario] Test that an unknown check exits nonzero, lists supported names, and runs nothing.
- [x] [serial] r[ratcore_kernel_boundary.runtime_contracts] Classify every public item of `subwayrat_web_renderer` and `interaction_replay` as kernel contract, library-local, or evidence, and check the table into `docs/workspace-validation.md`.
- [x] [parallel] r[ratcore_kernel_boundary.runtime_contracts.scenario] Assert from `cargo metadata` that `rat-ratzilla` and `iced-widgets` trees exclude `rats-verify` and `rats-xtask`; build both for their declared targets.

## Phase 2: Move governance modules

- [x] [serial] r[ratcore_kernel_boundary.behavior_preserved] Capture every generated view from the moved modules before moving (`docs/generated/host-portability/`, `docs/generated/host-portability-matrix/`, `docs/generated/snapshot-manifest.md`, Arlan Vault and showcase fixture outputs).
- [x] [serial] r[ratcore_kernel_boundary.governance_eviction] Move `host_portability`, `renderer_parity`, `renderer_target_policy`, `ratatui_integration`, `snapshot_docs`, and the evidence-classified items of `interaction_replay` into `rats-verify`, one module per commit, updating every caller with no re-export or old-name alias; retain the renderer-neutral `showcase_fixtures` fixture schema and built-in catalog, the `showcase_renderers` vocabulary, and the `arlan_vault` catalog in Ratcore as classified runtime contracts because `public-library` consumers require them; move `ratcore/examples/host_portability_*.rs` into `cargo xtask matrix`.
- [x] [parallel] r[ratcore_kernel_boundary.behavior_preserved.scenario] RED: plant a one-byte policy change and confirm `cargo xtask bless --check` fails naming the view; GREEN: remove it and confirm no drift after each module move.
- [x] [parallel] r[ratcore_kernel_boundary.governance_eviction.scenario] Add a hygiene probe that re-adds each evicted module (`host_portability`, `renderer_parity`, `renderer_target_policy`, `ratatui_integration`, `snapshot_docs`) to Ratcore and confirm the rail fails for every one while the clean kernel and the retained fixture, vocabulary, and Vault modules pass; confirm `cargo test -p ratcore` and `cargo test -p rats-verify` pass with the moved tests' names unchanged.

## Phase 3: Boundary rails

- [x] [serial] r[ratcore_kernel_boundary.dependency_direction] Implement `cargo xtask hygiene` dependency-graph rules over `cargo metadata` and `docs/package-inventory.tsv` roles.
- [x] [parallel] r[ratcore_kernel_boundary.dependency_direction.scenario] Negative probes: `rats-verify` in `rat-widgets`, `ratatui` in `ratcore`, `iced` in `rats-verify`; each fails with package, dependency, and rule.
- [x] [serial] r[ratcore_kernel_boundary.ambient_effects] Add the Ratcore ambient-effect scan and the `no_std` + `alloc` readiness report.
- [x] [parallel] r[ratcore_kernel_boundary.ambient_effects.scenario] RED probe with `std::time::Instant::now()` in a Ratcore reducer fails naming file and path; report contains no `no_std` support claim.

## Phase 4: Port checks and retire scripts

- [ ] [serial] r[rats_xtask.check_parity] Port each `SUPPORTED_CHECKS` entry to `cargo xtask check <name>` with identical receipt columns; add a parity test per check against its script on the clean tree and its named negative probes.
- [ ] [parallel] r[rats_xtask.check_parity.scenario] Record matching receipts for `downstream-authority` and its planted violation, then delete `tools/check-downstream-authority.sh` in the recording commit; repeat per check.
- [x] [serial] r[rats_xtask.fail_closed] Implement `blocked` receipts and nonzero exits for missing tools, targets, browsers, displays, PTYs, toolchains, and private dependencies; forbid workspace-wide test, fmt, and clippy invocations.
- [x] [parallel] r[rats_xtask.fail_closed.scenario] With Chromium removed from `PATH`, `cargo xtask check meteorite-showcase-web` exits nonzero with a `blocked` receipt and `check all` reports failure.
- [x] [serial] r[rats_xtask.bless] Implement `bless` and `bless --check` for generated views; keep receipt writing exclusive to `cargo xtask matrix run`.
- [x] [parallel] r[rats_xtask.bless.scenario] After a Ratcore source edit, run `bless` and confirm `docs/generated/host-portability-matrix/receipts.tsv` is unchanged and the view shows `pure-core` stale.
- [x] [serial] r[rats_xtask.script_retirement] Delete the retired scripts; port `subwayrat/check-application-runtime-boundaries.sh` and `meteorite/check-command-model-boundaries.sh`; update `AGENTS.md`, `docs/workspace-validation.md`, `docs/host-portability.md`, and `.github/workflows/host-portability.yml`.
- [x] [parallel] r[rats_xtask.script_retirement.scenario] `cargo xtask hygiene` finds no retired script path outside `.cairn/archive/`.

## Phase 5: Closeout

- [x] [serial] r[ratcore_kernel_boundary.governance_eviction] Author MODIFIED deltas for accepted requirements in `renderer-target-policy`, `renderer-parity-matrix`, `ratatui-integration`, `arlan-vault-port-catalog`, `subwayrat-web-renderer`, `host-portability-evidence`, and `deterministic-simulation-hooks` whose wording names Ratcore as owner of moved policy.
- [ ] [serial] r[rats_xtask.check_parity] Verify: `cargo test -p ratcore`, `cargo test -p rats-verify`, `cargo test -p rats-xtask`, `cargo fmt --check -p ratcore -p rats-verify -p rats-xtask`, `cargo xtask check ratcore hygiene host-portability-matrix-policy`, `cargo xtask bless --check`, and the Cairn gates; report `pure-core` receipts as stale.
