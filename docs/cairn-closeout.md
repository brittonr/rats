# Cairn closeout audit

Audited 2026-12-07 against `aba5212`. A task is checked only when its acceptance
is present in the tree and covered by a checked-in test, probe, or generated
artifact. Device, browser, runner-registration, and CI-run evidence is never
inferred; an unchecked task below names the exact remaining gap.

| Change | Tasks | Complete | Remaining |
| --- | ---: | ---: | ---: |
| `adopt-rats-in-folio-and-facade-crates` | 23 | 9 | 14 |
| `automate-portability-ci-and-unblock-iced-upstream` | 19 | 8 | 11 |
| `build-rats-sim-deterministic-harness` | 27 | 14 | 13 |
| `complete-core-ten-headless-and-input-authority` | 23 | 9 | 14 |
| `ship-multi-surface-workbench-demo-and-docs` | 23 | 4 | 19 |
| `split-ratcore-governance-into-xtask` | 22 | 10 | 12 |

## adopt-rats-in-folio-and-facade-crates

- `folio_adoption.authority`: the scan and its probes live in
  `tools/check-downstream-authority.sh`; `cargo xtask check downstream-authority`
  is still unported and exits `blocked` before running the scan.
- `folio_adoption.reading_themes`: `mobile/folio/app/src/appearance.rs` keeps
  raw color arrays and validates contrast locally; it does not project Paper,
  Sepia, Night, and Black through `ratcore::theme_tokens`.
- `folio_adoption.reading_themes.scenario`: no RED lowered-Sepia contrast test
  naming theme, level, pair, and ratio.
- `folio_adoption.scrubber`: no shared scrubber model or Iced adapter; Folio
  still uses its local progress-preview and release-to-seek code.
- `folio_adoption.scrubber.scenario`: no 30% → 70% → 50% commit-once/cancel test.
- `folio_adoption.behavior_parity`: no Pixel 9 Pro Fold posture run through
  `tools/build-mobile-folio-reader-android.sh`.
- `folio_adoption.behavior_parity.scenario`: no single host test covering both
  posture changes and a Contents open/close; the two cases are separate tests.
- `facade_crates.set`: `subwayrat/crates/subwayrat` and `iced/crates/rats-iced`
  are absent, as are facade inventory rows.
- `facade_crates.set.scenario`: no rail rejecting an unlisted re-export-only
  package.
- `facade_crates.reexport_only`: no facade content rule in `cargo xtask hygiene`.
- `facade_crates.reexport_only.scenario`: no `pub struct App;` facade probe.
- `facade_crates.graduation`: `docs/package-inventory.md` is absent and
  `rats-verify` has no monotone promotion or facade-minimum enforcement.
- `facade_crates.graduation.scenario`: no under-evidenced promotion test.
- `folio_adoption.authority` (closeout): the closeout verification names the
  blocked `downstream-authority` and `mobile-folio` checks and the absent facades.

## automate-portability-ci-and-unblock-iced-upstream

- `portability_ci.ingest`: `matrix ingest` re-validates with
  `ratcore::host_portability`; `rats-verify` does not own the policy or the
  ingest re-validation. The relabel-rejection scenario is covered.
- `portability_ci.fleet_runners`: no `kiln-fleet` self-hosted runners are
  registered; `docs/host-portability.md` records registration as external work.
- `portability_ci.fleet_runners.scenario`: no runs on `main`; the six
  `wasm32-unknown-unknown` and the `native-iced`/`native-iced-wayland` cells
  remain stale.
- `iced_upstream.single_pin`: `tools/check-iced-boundaries.sh` compares the root
  with `mobile/folio/app` only; `mobile/iced-showcase-mobile` is not scanned.
- `iced_upstream.single_pin.scenario`: no showcase-mobile drift probe naming
  both manifests.
- `iced_upstream.fork_audit`: `docs/iced-fork-delta.md` is absent; no upstream
  PRs are filed and the boundary check has no fork table.
- `iced_upstream.fork_audit.scenario`: no omitted-fork-commit failure test.
- `iced_upstream.tracking_decision`: no recorded track-upstream or
  isolate-glue decision and no five-step execution record.
- `iced_upstream.tracking_decision.scenario`: no upstream-only `cargo tree`
  evidence, regenerated artifacts, or both native smokes.
- `iced_upstream.accesskit_boundary.scenario`: no test or artifact derives the
  published `unsupported` matrix state from a semantic receipt; the matrix row
  also omits the owner.
- Closeout: no dispatched workflow run with ingest; `cargo xtask check
  host-portability-matrix-policy` remains unported.

## build-rats-sim-deterministic-harness

- `rats_sim.migration` is complete and was later reorganized: `be0b400` moved
  the replay evidence from `rats-sim` to `rats-verify`; `ratcore` exports
  neither module.
- `rats_sim.crate_boundary`: the crate exists and
  `tools/check-rats-sim-boundary.sh` enforces its dependencies, but no
  `cargo xtask hygiene` rule exists; hygiene would accept `ratatui` or `iced`
  in `rats-sim`.
- `rats_sim.crate_boundary.scenario`: those negative probes run in the shell
  script, not in `cargo xtask hygiene`.
- `rats_sim.migration.scenario`: `tools/check-rats-sim-boundary.sh` asserts
  `ratcore` no longer exports the moved modules, but the pilot, receipt, and
  replay hashes are only documented, not re-asserted by a check.
- `rats_sim.evidence_role`: `rats-verify` has no deterministic-simulation
  evidence role and no rejection for native, device, visual, browser, or
  host-portability grades.
- `rats_sim.evidence_role.scenario`: no simulation-receipt-as-
  `native-runtime-smoke` rejection test.
- `folio_narration_sim.injected_inputs`: `request_position` takes a request id,
  but `Listening::command` still branches on
  `cfg!(any(target_os = "android", test))`; capability is not injected.
- `folio_narration_sim.injected_inputs.scenario`: no host/Android instrumentation
  equality test.
- `folio_narration_sim.model_authority`: `AudioService.java` still owns decision
  branches and the JNI bridge exposes only `nativeOpenNarration`; there is no
  per-group proof that no Java decision branch remains.
- `folio_narration_sim.model_authority.scenario`: no per-group Java-free and
  command-only-execution assertion.
- `folio_narration_sim.properties`: the subject and invariants exist, but the
  facts cover focus, route, and chapter only; there are no foreground/background
  lifecycle facts.
- `folio_narration_sim.properties.scenario`: no focus-loss/user-pause/regain run
  with a pending buffer completion.
- `folio_narration_sim.device_evidence`: no emulator or test-phone
  `LISTENING.md` run exists for any decision group.
- Closeout: `cargo xtask check simulation-hooks` remains unported; the full
  test/fmt list is not recorded.

## complete-core-ten-headless-and-input-authority

- `core_ten_headless.family_registry`: the declarations exist, but
  `docs/headless-component-contracts.md` still uses "Tabs pilot" wording; the
  code validator only rejects pilot wording inside declarations.
- `core_ten_headless.mounted`: only the two tabs cells are complete; the other
  28 cells remain `partial` in
  `docs/generated/headless/mounted-family-cells.tsv`.
- `canonical_input_authority.single_catalog`: descriptor defaults are still a
  compatibility input, and the four applications are not all on catalog
  dispatch.
- `canonical_input_authority.single_catalog.scenario`: no two-stroke rebinding
  replay per application.
- `canonical_input_authority.local_maps`: `rat-keymap::Map` and showcase-local
  maps remain.
- `canonical_input_authority.local_maps.scenario`: no tree-navigation-local plus
  rename-via-catalog test.
- `canonical_input_authority.display_projection`: preformatted palette/help
  strings and desktop-menu accelerators remain.
- `canonical_input_authority.display_projection.scenario`: no shadowed-binding
  inactive projection test.
- `canonical_input_authority.leader_layer`: no transient catalog layer exists in
  Ratcore, `rat-leaderkey`, or `met-leaderkey`.
- `canonical_input_authority.leader_layer.scenario`: no stale-generation leader
  selection test.
- `canonical_input_authority.descriptor_retirement`: `ActionShortcut`,
  `with_shortcut`, the one-shortcut editor API, and
  `binding_catalog_from_registry_defaults` still have callers.
- `canonical_input_authority.descriptor_retirement.scenario`: no reintroduction
  rail probe.
- `canonical_input_authority.parity.scenario`: no test asserts a stack with
  remaining local dispatch stays `partial` and names it.
- Closeout: the full package test/fmt/check list is not run and includes checks
  that remain unported.

## ship-multi-surface-workbench-demo-and-docs

- `workbench_demo.model`: the crate exists, but the dependency rule is only an
  in-crate manifest test, not a `cargo xtask hygiene` rule.
- `workbench_demo.model.scenario`: the probes are not run through
  `cargo xtask hygiene`.
- `workbench_demo.four_surfaces`: the shells and receipt comparison exist, but
  there is no cross-surface `rats-sim` fixture.
- `workbench_demo.four_surfaces.scenario`: no probe of a shell-local row filter
  naming surface and step.
- `workbench_demo.surface_evidence`: the PTY smoke exists, but Iced X11/Wayland,
  Pixel 9 Pro Fold, exact-Chromium Meteorite, and Ratzilla cells are blocked or
  missing.
- `workbench_demo.surface_evidence.scenario`: the runtime table records
  Meteorite as `blocked`, not `missing`, and no test enforces the
  model-receipt-without-mounted-run rule.
- `workbench_demo.portal.scenario`: the exact-Chromium portal test is blocked;
  only the host test exists.
- `workbench_demo.time_travel`: the append-only log, scrubbing, return-to-live,
  and branch exist, but export/import uses the local
  `rats-workbench-log-v1` schema; there is no `rats-sim` export/import path.
- `workbench_demo.readme`: `cargo xtask check readme-quickstart` does not exist.
- `workbench_demo.readme.scenario`: no missing-package command failure check.
- `ratcore_publication.package`: no package metadata/include/exclude lists and
  no `cargo xtask check ratcore-publication`.
- `ratcore_publication.package.scenario`: no probe restoring
  `ratcore/src/host_portability.rs`.
- `ratcore_publication.semver`: no public-API inventory, semver policy,
  `ratcore/CHANGELOG.md`, or drift check.
- `ratcore_publication.semver.scenario`: no unrecorded-removal failure test.
- `ratcore_publication.fresh_targets`: no README target declaration gated on
  `cargo xtask matrix check --require-fresh pure-core`.
- `ratcore_publication.fresh_targets.scenario`: no stale-target readiness test.
- `ratcore_publication.owner_decision`: no inventory rule requiring a recorded
  owner decision and version before `published`.
- `ratcore_publication.owner_decision.scenario`: no `published`-without-decision
  failure test.
- Closeout: `cargo xtask check workbench readme-quickstart ratcore-publication
  hygiene` cannot pass because two checks are unported, and the runtime cells
  remain blocked.

## split-ratcore-governance-into-xtask

- `ratcore_kernel_boundary.runtime_contracts.scenario`: hygiene asserts
  public-library tool exclusion generically, but there is no named test for
  `rat-ratzilla` and `iced-widgets` plus both declared-target builds.
- `ratcore_kernel_boundary.governance_eviction`: `host_portability`,
  `renderer_parity`, `renderer_target_policy`, `showcase_fixtures`, and
  `arlan_vault` remain in `ratcore/src` and are still exported by `ratcore`;
  only `generated_views`, `interaction_replay`, `ratatui_integration`, and
  `snapshot_docs` are in `rats-verify`.
- `ratcore_kernel_boundary.governance_eviction.scenario`: no hygiene probe for a
  re-added `pub mod host_portability`, and the moved-test name check is absent.
- `rats_xtask.check_parity`: only `metadata`, `ratcore`, `ratcore-format`,
  `workbench`, and `hygiene` are ported; the remaining checks emit `blocked`.
- `rats_xtask.check_parity.scenario`: `tools/check-downstream-authority.sh`
  still exists; no per-check receipt and negative-probe recording or deletion.
- `rats_xtask.fail_closed`: `blocked` receipts cover unported checks and runner
  mismatches, but missing-browser/display/PTY handling is not implemented per
  check and no rule forbids workspace-wide test/fmt/clippy invocations.
- `rats_xtask.fail_closed.scenario`: `meteorite-showcase-web` is unported, so a
  missing Chromium cannot exercise the specified path.
- `rats_xtask.bless.scenario`: no test that a source edit leaves `receipts.tsv`
  unchanged while the view reports `pure-core` stale.
- `rats_xtask.script_retirement`: the retired scripts still exist, including
  `tools/check-downstream-authority.sh`,
  `subwayrat/check-application-runtime-boundaries.sh`, and
  `meteorite/check-command-model-boundaries.sh`; docs and the workflow still
  describe them as live.
- `rats_xtask.script_retirement.scenario`: no hygiene rule finds retired script
  paths outside `.cairn/archive/`.
- Closeout deltas: no MODIFIED deltas are authored for the seven accepted
  requirement files.
- Closeout verification: the full test/fmt/xtask list is not run; several named
  checks remain unported.
