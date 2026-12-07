# Cairn closeout audit

Audited 2026-12-07 against `6106705` (`refactor(met-widgets): derive
follow-request suppression from the snapshot`) after the Wave 6 catalog split,
xtask profile ports, effect-seed classification, motion and render-progress
contracts, splat benchmarks, and pointer-target floors. A task is checked only
when its acceptance is present in the tree and covered by a checked-in test,
probe, or generated artifact. Device, browser, runner-registration, and CI-run
evidence is never inferred; an unchecked task below names the exact remaining
gap.

| Change | Tasks | Complete | Remaining |
| --- | ---: | ---: | ---: |
| `adopt-rats-in-folio-and-facade-crates` | 23 | 10 | 13 |
| `automate-portability-ci-and-unblock-iced-upstream` | 19 | 9 | 10 |
| `build-rats-sim-deterministic-harness` | 27 | 14 | 13 |
| `complete-core-ten-headless-and-input-authority` | 23 | 9 | 14 |
| `ship-multi-surface-workbench-demo-and-docs` | 23 | 4 | 19 |
| `split-ratcore-governance-into-xtask` | 22 | 10 | 12 |
| **Total** | **137** | **56** | **81** |

## adopt-rats-in-folio-and-facade-crates

- `folio_adoption.reading_themes`: `mobile/folio/app/src/appearance.rs` keeps
  raw color arrays and validates contrast locally; it does not project Paper,
  Sepia, Night, and Black through `ratcore::theme_tokens`.
- `folio_adoption.reading_themes.scenario`: no RED lowered-Sepia contrast test
  naming theme, level, pair, and ratio.
- `folio_adoption.scrubber`: no shared scrubber model or Iced adapter; Folio
  still uses its local progress-preview and release-to-seek code.
- `folio_adoption.scrubber.scenario`: no 30% → 70% → 50% commit-once/cancel test.
- `folio_adoption.behavior_parity`: the posture, back-stack, and task-slot host
  tests pass, but there is no Pixel 9 Pro Fold posture run through
  `tools/build-mobile-folio-reader-android.sh`.
- `folio_adoption.behavior_parity.scenario`: `tabletop_refits_the_exact_saved_passage_and_keeps_the_deck_out_of_page_input`
  asserts a byte-identical `library.json` across posture changes and
  `three_backs_close_display_then_contents_and_keep_the_saved_locator` asserts
  it across a Contents open/close; no single host test covers both.
- `facade_crates.set`: `subwayrat/crates/subwayrat` and `iced/crates/rats-iced`
  are absent, as are facade inventory rows.
- `facade_crates.set.scenario`: no rail rejecting an unlisted re-export-only
  package.
- `facade_crates.reexport_only`: no facade content rule in `cargo xtask hygiene`.
- `facade_crates.reexport_only.scenario`: no `pub struct App;` facade probe.
- `facade_crates.graduation`: `docs/package-inventory.md` is absent and
  `rats-verify` has no monotone promotion or facade-minimum enforcement.
- `facade_crates.graduation.scenario`: no under-evidenced promotion test.
- `folio_adoption.authority` (closeout): the Folio cutover docs now describe the
  posture, back-stack, and task-slot contracts, and `8078bcd` ported
  `downstream-authority`, `mobile-folio`, and `hygiene`; `iced-showcase` remains
  unported, and `subwayrat/crates/subwayrat` and `iced/crates/rats-iced` are
  still absent.

## automate-portability-ci-and-unblock-iced-upstream

- `portability_ci.fleet_runners`: no `kiln-fleet` self-hosted runners are
  registered; `.github/workflows/host-portability.yml` still falls back to
  GitHub-hosted runners, and `docs/host-portability.md` records registration as
  external work.
- `portability_ci.fleet_runners.scenario`: the matrix still marks the six
  `wasm32-unknown-unknown` cells and the Linux `native-iced` and
  `native-iced-wayland` cells `stale`; `native-terminal`, `pure-core`, and
  `reusable-subwayrat` Linux cells are also stale. No run on `main` refreshed
  them.
- `iced_upstream.single_pin`: `tools/check-iced-boundaries.sh` compares the
  root with `mobile/folio/app` only; `mobile/iced-showcase-mobile` declares its
  own matching pin but is not scanned.
- `iced_upstream.single_pin.scenario`: no showcase-mobile drift probe naming
  both manifests.
- `iced_upstream.fork_audit`: `docs/iced-fork-delta.md` is absent; no upstream
  pull requests are filed and the boundary check has no fork table.
- `iced_upstream.fork_audit.scenario`: no omitted-fork-commit failure test.
- `iced_upstream.tracking_decision`: `docs/iced-native-renderer.md` records the
  `promote` decision and its five-step upgrade procedure. The 2026-11-01 fork
  upgrade completed steps 1–4; step 5 is pending because the source-bound
  host-portability receipts were not regenerated at the new source hash.
- `iced_upstream.tracking_decision.scenario`: `cargo xtask check iced-showcase`
  is unported, and no checked artifact runs `cargo tree -p iced-widgets` to show
  only upstream Iced sources. Both Linux native smoke receipts exist but were
  not regenerated for step 5.
- `iced_upstream.accesskit_boundary.scenario`: `docs/iced-native-renderer.md`
  records native accessibility `unsupported` with the `iced-maintainers` owner
  and the revisit trigger, but no test or generated matrix derives that state
  from a semantic receipt.
- `portability_ci.ingest` (closeout): no dispatched workflow run with ingest;
  `8078bcd` ported `host-portability-matrix-policy`, but `iced-showcase` remains
  unported and `docs/host-portability.md` has not been refreshed from ingested
  receipts.

## build-rats-sim-deterministic-harness

- `rats_sim.migration` is complete and was later reorganized: `be0b400` moved
  the replay evidence from `rats-sim` to `rats-verify`; `ratcore` exports
  neither module.
- `rats_sim.crate_boundary`: complete. `cargo xtask hygiene` now enforces the
  `rats-sim` dependency allowlist, renderer/ambient source ban, moved-module
  layout, and the `public-library`/`preview`/`not-approved` inventory row.
- `rats_sim.crate_boundary.scenario`: complete. `ratatui` and `iced` negative
  probes fail the `rats-sim-boundary` rule in `rats-verify` and through the
  `rats-xtask` metadata path; the duplicate shell script is deleted.
- `rats_sim.migration.scenario`: `cargo xtask hygiene` asserts
  `ratcore` no longer owns or exports the moved modules, but the pilot, receipt, and
  replay hashes in `docs/interaction-replay-fixtures.md` are only documented,
  not re-asserted by a check.
- `rats_sim.evidence_role`: complete. `rats-verify::evidence` registers the
  `deterministic-simulation` role and rejects every native, device, visual,
  browser, compile, and host-portability grade, including the
  `HostEvidenceGrade` bridge.
- `rats_sim.evidence_role.scenario`: complete. A simulation receipt offered as
  `native-runtime-smoke` is rejected with the role and grade named.
- `folio_narration_sim.injected_inputs`: complete. `Listening::command` uses a
  shell-supplied `PlaybackCapability`; no `cfg!` or process-global counter
  remains in the listening transition.
- `folio_narration_sim.injected_inputs.scenario`: host and Android profile
  equality is tested through the same injected request and capability inputs;
  no on-device instrumentation test has run.
- `folio_narration_sim.model_authority`: partial. The audio-focus group is cut
  over: `narration::focus::decide` is shared by the model, the
  `nativeFocusDecision` JNI bridge, and `AudioService.handleFocusChange`, with a
  static assertion that no Java resume branch remains. Seek/retry, voice
  switch/speed, sleep timer, buffering/media buttons, and chapter rollover still
  decide in Java.
- `folio_narration_sim.model_authority.scenario`: focus group passes; the other
  five groups still need their Java-free assertions.
- `folio_narration_sim.properties`: complete. Focus, route,
  foreground/background, and late player-completion facts feed the subject; the
  lifecycle invariant is checked after every transition.
- `folio_narration_sim.properties.scenario`: complete. The harness explores
  focus loss, user pause, focus regain, background/foreground, and a pending
  buffer completion, and asserts no unrequested resume across 2048 seeds.
- `folio_narration_sim.device_evidence`: no emulator or test-phone
  `LISTENING.md` run exists for any decision group.
- `rats_sim.migration` (closeout): `8078bcd` ported `simulation-hooks` and
  `hygiene`, but `simulation-hooks` fails closed without `CHAOSCONTROL_SOURCE`,
  and no checked receipt records the full `cargo test -p rats-sim`,
  `cargo test -p ratcore`, Folio `cargo test --locked`, and
  `cargo xtask check simulation-hooks hygiene` list.

## complete-core-ten-headless-and-input-authority

- `core_ten_headless.family_registry`: the declarations and the
  `PilotWording` validator exist, but `docs/headless-component-contracts.md`
  still uses "Tabs pilot" wording; the code validator only rejects pilot wording
  inside declarations.
- `core_ten_headless.mounted`: only the two tabs cells are complete; the other
  28 cells remain `partial` in
  `docs/generated/headless/mounted-family-cells.tsv`.
- `canonical_input_authority.single_catalog`: descriptor defaults are still a
  compatibility input (`binding_catalog_from_registry_defaults`), and the four
  applications are not all on catalog dispatch.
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
- `core_ten_headless.conformance_kit` (closeout): `headless-components`,
  `mounted-tabs-policy`, `backend-neutral-input`, and `iced-showcase` remain
  unported checks, so the full package test/fmt/check list cannot run through
  xtask.

## ship-multi-surface-workbench-demo-and-docs

- `workbench_demo.model`: the crate exists, but the dependency rule is only an
  in-crate manifest test, not a `cargo xtask hygiene` rule.
- `workbench_demo.model.scenario`: the probes are not run through
  `cargo xtask hygiene`.
- `workbench_demo.four_surfaces`: the four shells and their shared receipt
  comparison exist, but there is no cross-surface `rats-sim` fixture;
  `cargo xtask check workbench` runs per-package tests and the wasm32 compile,
  not a cross-surface fixture.
- `workbench_demo.four_surfaces.scenario`: `compare_receipts` names the surface,
  step, and field, and its test mutates an `iced-workbench` receipt, but there is
  no shell-local row-filter probe and no single four-surface receipt
  comparison.
- `workbench_demo.surface_evidence`: `docs/generated/workbench/runtime-status.tsv`
  records Subwayrat PTY, Iced X11, wasm32 compile, portal host tests, and the
  Iced mobile shared update path as pass. Iced Wayland, Pixel 9 Pro Fold, exact-
  Chromium Meteorite and Ratzilla, and the portal exact-Chromium keyboard test
  are `blocked`; Windows, macOS, and iOS are `missing`.
- `workbench_demo.surface_evidence.scenario`: the runtime table records
  Meteorite as `blocked`, not `missing`, and no test enforces the
  model-receipt-without-mounted-run rule.
- `workbench_demo.portal.scenario`: the exact-Chromium portal test is blocked;
  only the host portal tests exist.
- `workbench_demo.time_travel`: the append-only log, scrubbing, return-to-live,
  and branch exist, but export/import uses the local `rats-workbench-log-v1`
  schema; there is no `rats-sim` export/import path.
- `workbench_demo.readme`: `cargo xtask check readme-quickstart` does not exist.
- `workbench_demo.readme.scenario`: no missing-package command failure check.
- `ratcore_publication.package`: package metadata exists, but there are no
  include/exclude lists and no `cargo xtask check ratcore-publication`.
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
- `workbench_demo.surface_evidence` (closeout): `cargo xtask check workbench
  readme-quickstart ratcore-publication hygiene` cannot pass because
  `readme-quickstart` and `ratcore-publication` do not exist; the runtime cells
  remain blocked.

## split-ratcore-governance-into-xtask

- `ratcore_kernel_boundary.runtime_contracts.scenario`: hygiene applies the
  public-library tool-exclusion rule generically, but there is no named test for
  `rat-ratzilla` and `iced-widgets` plus both declared-target builds.
- `ratcore_kernel_boundary.governance_eviction`: `host_portability`,
  `renderer_parity`, `ratatui_integration`, `snapshot_docs`, and
  `interaction_replay` now live in `rats-verify`, and `renderer_target_policy`
  is a `rats-verify` re-export of `ratcore::showcase_renderers`. Wave 6
  (`cc4c07c`) moved showcase fixture validation, parity summaries, and edge-case
  policy to `rats_verify::showcase_fixtures`, but deliberately retained the
  renderer-neutral fixture schema and built-in catalog in
  `ratcore::showcase_fixtures`; `ratcore::arlan_vault` is also still exported.
  The signed requirement forbids both module names in Ratcore, so the eviction
  is incomplete until either the exports move or a MODIFIED delta records the
  accepted split.
- `ratcore_kernel_boundary.governance_eviction.scenario`: no hygiene probe for a
  re-added `pub mod host_portability`, and the moved-test name check is absent.
- `rats_xtask.check_parity`: 13 of the 53 named profiles declared in
  `tools/check-workspace.sh` (omitting the `all` aggregate) are ported
  (`metadata`, `ratcore`, `ratcore-format`, `mobile-android`,
  `mobile-iced-android`, `mobile-folio`, `host-portability-matrix-policy`,
  `host-portability-matrix`, `browser-accessibility-runtime`,
  `downstream-authority`, `terminal-integrity`, `simulation-hooks`, and
  `hygiene`); the other 40 emit `blocked`. `workbench` is an additional
  xtask-only ported check that is not in the script list.
- `rats_xtask.check_parity.scenario`: `tools/check-downstream-authority.sh`
  still exists; no per-check receipt and negative-probe recording or deletion.
- `rats_xtask.fail_closed`: `8078bcd` added typed `blocked` receipts and
  nonzero exits for the command, environment, and file prerequisites of the
  prerequisite-bearing ported profiles, but unported profiles still emit the
  generic `check-not-ported-to-xtask` receipt; missing-browser/display/PTY
  handling is not implemented per check, and no rule forbids workspace-wide
  test/fmt/clippy invocations.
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
- `ratcore_kernel_boundary.governance_eviction` (closeout deltas): no MODIFIED
  deltas are authored for the seven accepted requirement files.
- `rats_xtask.check_parity` (closeout verification): the full test/fmt/xtask
  list is not run; 40 script profiles remain unported, and the unported
  `iced-showcase` and `headless-components` profiles block the related closeout
  commands.
