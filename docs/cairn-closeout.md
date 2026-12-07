# Cairn closeout audit

Audited 2026-12-07 against `432e136` (`style(input): format the catalog and app
cutover files`) after Wave 7: the facade crates, `rats-sim` governance and
Folio focus authority, the Workbench model and cross-surface fixture, the
CoreTen catalog cutover, and the prior Wave 6 code. A task is checked only when
its acceptance is present in the tree and covered by a checked-in test, probe,
or generated artifact. Device, browser, runner-registration, CI-run, and
leader-adapter evidence is never inferred; an unchecked task below names the
exact remaining gap.

| Change | Tasks | Complete | Remaining |
| --- | ---: | ---: | ---: |
| `adopt-rats-in-folio-and-facade-crates` | 23 | 16 | 7 |
| `automate-portability-ci-and-unblock-iced-upstream` | 19 | 9 | 10 |
| `build-rats-sim-deterministic-harness` | 27 | 21 | 6 |
| `complete-core-ten-headless-and-input-authority` | 23 | 14 | 9 |
| `ship-multi-surface-workbench-demo-and-docs` | 23 | 11 | 12 |
| `split-ratcore-governance-into-xtask` | 22 | 10 | 12 |
| **Total** | **137** | **81** | **56** |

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

Wave 7 (`cfdac6f`) completed the facade phase. `subwayrat/crates/subwayrat`,
`iced/crates/rats-iced`, and the curated `meteorite` facade are explicit
workspace members with `facade` inventory rows; `cargo xtask hygiene` enforces
the content, membership, dependency, and re-export-agreement rules and calls
the graduation rail; and `docs/package-inventory.md` documents the maturity and
publication ladders, the maintained and approved criteria, and the facade
minimum. The named scenarios are covered by
`facade_defined_item_fails_naming_package_and_item`,
`unlisted_reexport_only_package_fails_the_inventory_rail`,
`under_evidenced_promotion_lists_every_unmet_maintained_criterion`, and
`facade_cannot_exceed_its_least_mature_member`.

- `folio_adoption.authority` (closeout): the Folio cutover docs now describe the
  posture, back-stack, and task-slot contracts, and `8078bcd` ported
  `downstream-authority`, `mobile-folio`, and `hygiene`; `iced-showcase` remains
  unported, so the closeout verification command cannot pass.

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
- `iced_upstream.single_pin`: complete in Wave 8:
  `tools/check-iced-boundaries.sh` compares the root, `mobile/folio/app`, and
  `mobile/iced-showcase-mobile`, and fails naming both manifests and revisions.
- `iced_upstream.single_pin.scenario`: complete; the self-test rejects a
  divergent showcase-mobile revision and names both manifests, both revisions.
- `iced_upstream.fork_audit`: `docs/iced-fork-delta.md` classifies the single
  fork commit and its five hunks; `tools/check-iced-boundaries.sh` compares the
  table with the pinned `74ac7fc6..12964902` range. Filing upstream pull
  requests remains external: no upstream remote or owner authorization exists.
- `iced_upstream.fork_audit.scenario`: complete; a table missing the pinned
  commit fails the rail and names the commit.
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

Wave 7 completed the boundary and evidence/governance tasks. `5f592ec` added
the `rats-sim` hygiene rule (dependency allowlist, renderer/ambient source ban,
moved-module layout, and the `public-library`/`preview`/`not-approved`
inventory row); `a835c95` and `2c99006` added the `ratatui` and `iced` negative
probes through the `rats-xtask` metadata path; `8d73406` registered the
`deterministic-simulation` evidence role and rejects every native, device,
visual, browser, compile, and host-portability grade, including the
`HostEvidenceGrade` bridge, with a `native-runtime-smoke` rejection test;
`167e063` replaced the listening statics and `cfg!` with a shell-supplied
request id and `PlaybackCapability`; and `0314127` and `d53c6c6` added focus,
route, foreground/background, and late-completion facts with the 2048-seed
lifecycle exploration that asserts no unrequested resume.

- `rats_sim.migration.scenario`: complete in Wave 8;
  `crates/rats-verify/src/interaction_replay/doc_hashes.rs` recomputes every
  BLAKE3 value in `docs/interaction-replay-fixtures.md` and requires exact set
  equality, and asserts `ratcore/src/lib.rs` declares neither moved module.
- `folio_narration_sim.injected_inputs.scenario`: host and Android profile
  equality is tested through the same injected request and capability inputs;
  no on-device instrumentation test has run.
- `folio_narration_sim.model_authority`: partial. Three groups are cut over:
  audio focus (`narration::focus`, `nativeFocusDecision`), sleep timer
  (`narration::sleep`, `nativeSleepDecision`, including the chapter-end hold),
  and buffering/media buttons (`narration::media`, `nativeMediaDecision` and
  `nativeBufferDecision`). Seek/retry, voice switch/speed, and the
  continuation/rollover decision in `finishSegment` still decide in Java.
- `folio_narration_sim.model_authority.scenario`: focus, sleep, and
  buffering/media pass their static Java-free assertions; seek/retry, voice
  switch/speed, and chapter rollover still need assertions and cutovers.
- `folio_narration_sim.device_evidence`: no emulator or test-phone
  `LISTENING.md` run exists for any decision group.
- `rats_sim.migration` (closeout): `8078bcd` ported `simulation-hooks` and
  `hygiene`, and `docs/workspace-validation.md` now records the Wave 8 receipt:
  `cargo fmt --check -p rats-sim`, 47 `rats-sim` tests, the checked pilot
  evidence, 635 Ratcore unit plus 36 integration tests, 200 `rats-verify`
  tests, Folio `cargo test --locked` with 112 tests, and the Iced boundary
  self-test. `cargo xtask check simulation-hooks hygiene` remains unrun because
  `simulation-hooks` fails closed without `CHAOSCONTROL_SOURCE`.

## complete-core-ten-headless-and-input-authority

Wave 7 completed the family registry and most of the catalog input authority.
`ratcore::headless::families` declares all ten families with their owner
modules and rejects retired pilot wording; `docs/headless-component-contracts.md`
and the tabs adapter comments now describe the maintained tabs contract. Tree
arrow navigation remains the only local `rat-keymap::Map` because it produces no
`ActionId`, while `rat-showcase` rename and terminal actions dispatch through
`CatalogInput` (`tree_navigation_stays_local_while_rename_uses_catalog_dispatch`).
Desktop menus, shortcut help, palette rows, and Meteorite shortcut labels carry
`BindingInspection` winners, and the preformatted accelerator/shortcut fields
are removed (`shadowed_binding_is_marked_and_the_winner_is_displayed`).
`ActionShortcut`, `with_shortcut`, the one-shortcut editor API, and
`binding_catalog_from_registry_defaults` are removed, with a reintroduction
rail in `tools/check-backend-neutral-input.sh`.

- `core_ten_headless.mounted`: only the two tabs cells are complete; the other
  28 cells remain `partial` in
  `docs/generated/headless/mounted-family-cells.tsv`.
- `canonical_input_authority.single_catalog`: `rat-starter`, `rat-showcase`, and
  `iced-showcase` dispatch through `CatalogInput`, but `met-showcase` exposes
  only a catalog authority in `input.rs`; its live gallery keyboard handler
  still routes only Enter, so the fourth application is not switched.
- `canonical_input_authority.single_catalog.scenario`: `met-showcase` and
  `iced-showcase` replay the two-stroke `workspace.save` rebinding and retire
  the old chord; `rat-showcase` has no rebinding test, and `rat-starter` rebinds
  `increment` rather than `workspace.save`, so the per-application scenario is
  incomplete.
- `canonical_input_authority.display_projection.scenario`: no shadowed-binding
  palette test; the menu projection test covers only the menu side.
- `canonical_input_authority.leader_layer`: Ratcore provides the generation-bound
  transient leader layer and stale-selection dispatch, but `rat-leaderkey` and
  `met-leaderkey` still use their own menu state machines; the adapter wiring is
  the remaining gap.
- `canonical_input_authority.leader_layer.scenario`: Ratcore has
  `stale_leader_selection_produces_no_invocation`, but no adapter-level test
  proves a stale generation emits no shell message.
- `canonical_input_authority.descriptor_retirement.scenario`: the rail rejects a
  reintroduced `ActionShortcut`, `with_shortcut`,
  `binding_catalog_from_registry_defaults`, or descriptor `shortcut` field, but
  no checked negative probe records that failure.
- `canonical_input_authority.parity.scenario`: no test asserts a stack with
  remaining local dispatch stays `partial` and names it.
- `core_ten_headless.conformance_kit` (closeout): `headless-components`,
  `mounted-tabs-policy`, `backend-neutral-input`, and `iced-showcase` remain
  unported checks, so the full package test/fmt/check list cannot run through
  xtask.

## ship-multi-surface-workbench-demo-and-docs

Wave 7 completed the model, cross-surface, README, and time-travel tasks.
`08cd05a` added the `rats-workbench` hygiene rule, the checked
`docs/generated/workbench/cross-surface.rats-sim` fixture, and the conformance
package whose tests produce four identical receipts and name a shell-local row
filter by surface and step; `8ba127d` added `cargo xtask check workbench` and
`cargo xtask check readme-quickstart`; `dfd5089` exposed the README policy; and
`met-workbench::PortalHost` exports and imports the session log as a `rats-sim`
replay fixture with subject, initial, step, and hash drift rejection.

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
  `ratcore-publication` does not exist; `readme-quickstart` is ported, and the
  runtime cells remain blocked.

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
