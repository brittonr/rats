# Cairn closeout audit

Audited 2026-12-07 against `ce04ef9` (`feat(folio): finish the seek and
rollover cutovers`) after Wave 10: the Iced accessibility and ingest record
(`39d9652`, `d2c6c7a`, `97a7d69`), the aggregate Chromium fail-closed scenario
and check-parity manifest (`e85fe5c`), the Folio shared-model authority
closeout (`41cda96`), and the Java seek/retry, voice/speed, and chapter
rollover cutovers (`2edeecf`, `5d4df81`, `70f6ff1`, `4e52c7c`, `499de56`,
`ce04ef9`). A task is checked only when its acceptance is present in the tree
and covered by a checked-in test, probe, or generated artifact.
Device, browser, runner-registration, CI-run, and owner-publish evidence is
never inferred; an unchecked task below names the exact remaining gap.

| Change | Tasks | Complete | Remaining |
| --- | ---: | ---: | ---: |
| `adopt-rats-in-folio-and-facade-crates` | 23 | 22 | 1 |
| `automate-portability-ci-and-unblock-iced-upstream` | 19 | 13 | 6 |
| `build-rats-sim-deterministic-harness` | 27 | 22 | 5 |
| `complete-core-ten-headless-and-input-authority` | 23 | 21 | 2 |
| `ship-multi-surface-workbench-demo-and-docs` | 23 | 19 | 4 |
| `split-ratcore-governance-into-xtask` | 22 | 16 | 6 |
| **Total** | **137** | **113** | **24** |

## adopt-rats-in-folio-and-facade-crates

- `folio_adoption.behavior_parity`: the posture, back-stack, and task-slot host
  tests pass, but there is no Pixel 9 Pro Fold posture run through
  `tools/build-mobile-folio-reader-android.sh`.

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

Wave 9 (`db1a42a`..`99a0a87`, docs `2412e59`) completed the reading-theme,
scrubber, and saved-locator parity tasks. `appearance.rs` declares Paper,
Sepia, Night, and Black as explicit `page`/`ink`/`text`/`muted`/`accent` role
tokens and runs `ratcore::theme_tokens::validate_authored_contrast` at every
Folio text-contrast level;
`shipped_reading_themes_pass_ratcore_contrast_at_every_text_level` and
`a_lowered_sepia_ink_fails_naming_theme_level_pair_and_ratio` cover the GREEN
and RED paths, and `authored_tokens_match_the_palette_values` pins each hex
token to its parsed color. `ratcore::scrubber::Scrubber` now owns page and
chapter drag state through the `iced-widgets::scrubber` track, and
`linked_page_scrub_previews_then_commits_once_to_page_and_narration` replays
30% → 70% → 50%, commits one page/narration target on release, rejects a second
release, and commits nothing on cancel.
`folding_and_contents_leave_the_saved_locator_byte_identical` is the single
host test that keeps `library.json` byte-identical across flat → tabletop →
flat refits and a Contents open/close.

Wave 10 (`41cda96`) completed the authority closeout. The commit updates
`mobile/folio/README.md`, `docs/mobile-applications.md`, and
`docs/headless-component-contracts.md` with the posture, back-stack,
task-slot, and downstream-authority contracts, and records the named command
set passing: `cargo test -p ratcore -p iced-widgets -p rat-showcase` with zero
failures, package formatting, Folio `cargo test --locked` with 117 passed and
1 ignored, and `cargo xtask check iced-showcase hygiene downstream-authority
mobile-folio`. The Wayland smoke cell stayed blocked as not requested. The
Pixel 9 Pro Fold posture run is not claimed and remains the separate
`behavior_parity` gap.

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

Wave 8 (`6b044b2`) completed the Iced pin and fork-audit scenarios.
`tools/check-iced-boundaries.sh` compares the root, `mobile/folio/app`, and
`mobile/iced-showcase-mobile` manifests; the self-test fails a divergent
showcase-mobile revision naming both manifests and both revisions, and fails a
fork table that omits the pinned commit naming it. `docs/iced-fork-delta.md`
records the one pinned commit, its five hunks, and their classifications.

- `iced_upstream.fork_audit`: the page and rail are complete, but no upstream
  pull request has been filed for the `upstreamable` hunks. Filing remains
  external: there is no upstream remote or owner authorization in this
  environment.
- `iced_upstream.tracking_decision`: `docs/iced-native-renderer.md` records the
  `promote` decision and its five-step upgrade procedure. The 2026-11-01 fork
  upgrade completed steps 1–4; step 5 is pending because the source-bound
  host-portability receipts were not regenerated. Wave 10 (`39d9652`) records
  the path decision as **track upstream** and names the blockers: no upstream
  release contains the three upstreamable hunks, no upstream pull request can
  be filed without upstream remote or owner authorization, and the mobile
  manifests still need the fork's Android behavior, so the one-pin rule
  prevents moving only the root workspace. The checked
  `docs/generated/host-portability-matrix/receipt.txt` now reports source hash
  `3a747bedf6389039a74c4394c8777163a017bb33`, zero supported cells, and
  `verdict=BLOCKED`.
- `iced_upstream.tracking_decision.scenario`: no checked artifact runs
  `cargo tree -p iced-widgets` to show only upstream Iced sources, so the
  scenario stays unproven even though `cargo xtask check iced-showcase` now
  passes formatting, `iced-widgets`/`iced-showcase` tests, the native build,
  checked evidence validation, the boundary rail, and both Linux native smokes
  (X11 under Xvfb and Wayland against niri).

Wave 10 (`39d9652`) completed `iced_upstream.accesskit_boundary.scenario`.
`rats_verify::renderer_parity::publish_iced_accessibility_matrix` publishes
`iced.accessibility.projection` as `complete` from a passing semantic receipt
only, and publishes `iced.accessibility.native` as `unsupported` with owner
`iced-maintainers` and the revisit trigger.
`only_a_semantic_receipt_publishes_native_accessibility_unsupported_with_owner_and_trigger`
proves that state, and
`relabeling_a_semantic_receipt_as_runtime_evidence_is_rejected_and_never_promotes_native`
proves a semantic receipt relabeled as native runtime evidence is rejected and
never promotes the native row.

- `portability_ci.ingest` (closeout): all named checks, including
  `iced-showcase`, are now ported. Wave 10 re-ingested the checked receipt
  table with `cargo xtask matrix ingest`: accepted 0 and dropped 0 candidates,
  because no downloaded receipts exist and no dispatched workflow run with
  ingest has happened. The refresh wrote only the matrix views at the current
  source hash; `docs/host-portability.md` records 11 stale and 8 missing cells,
  0 supported, and `verdict=BLOCKED`. A real dispatched run with downloaded
  receipts remains the external gap.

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

Wave 8 (`6b044b2`) completed `rats_sim.migration.scenario`:
`crates/rats-verify/src/interaction_replay/doc_hashes.rs` recomputes every
BLAKE3 value in `docs/interaction-replay-fixtures.md` — the pilot probe and
receipt bytes, every replay state and snapshot hash, the legacy collection
receipt, and every checked renderer artifact — and requires exact set equality.
It also rejects a `ratcore/src/lib.rs` that declares either moved module.

Wave 10 (`2edeecf`, `5d4df81`, `70f6ff1`, `4e52c7c`, `499de56`, `ce04ef9`)
added `narration::seek`, `narration::voice`, and `narration::rollover`, the
`nativeSeekDecision`, `nativeVoiceDecision`, and `nativeRolloverDecision`
bridges, and checked-in static Java-forwarding tests. The JNI surface now
exposes seven decision bridges. The extraction remains incomplete: four
decision groups still keep Java decision branches, including the route-change
pause, the transport and retry fallbacks, the switch-candidate validation, and
the segment and part-end fallbacks, so the service does not yet execute only
returned commands.

- `folio_narration_sim.injected_inputs.scenario`: host and Android profile
  equality is tested through the same injected request and capability inputs;
  no on-device instrumentation test has run.
- `folio_narration_sim.model_authority`: partial. Wave 8 (`f810c7c`,
  `a99b11a`, `370b050`) cut over audio focus (`narration::focus`,
  `nativeFocusDecision`), the sleep timer (`narration::sleep`,
  `nativeSleepDecision`, including the chapter-end hold), and buffering/media
  buttons (`narration::media`, `nativeMediaDecision` and
  `nativeBufferDecision`); Wave 10 added seek/retry, voice/speed, and rollover.
  Four of the six groups still hold Java decision branches as described above,
  so the full extraction is not complete.
- `folio_narration_sim.model_authority.scenario`: every group now has a
  checked-in Java-forwarding assertion, but the four groups above still decide
  in Java and the tests pin only selected expressions, so the per-group "no
  Java decision branch remains" contract is not met.
- `folio_narration_sim.device_evidence`: no emulator or test-phone
  `LISTENING.md` run exists for any decision group.
- `rats_sim.migration` (closeout): all named checks are ported, and
  `docs/workspace-validation.md` records the Wave 8 receipt:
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

Wave 8 (`857ecb2`..`494d2d9`) completed six input-authority tasks.
`met-showcase` now routes every live gallery key through `CatalogInput`
(`live_gallery_keyboard_routes_event_facts_through_the_catalog`,
`live_gallery_rebinding_retires_the_old_chord`), joining `rat-starter`,
`rat-showcase`, and `iced-showcase`. `rat-leaderkey` and `met-leaderkey`
expose catalog-backed leader adapters over the transient leader layer, with
adapter-level tests that a stale generation produces no action or shell
message. `tools/check-backend-neutral-input.sh` plants and rejects a
reintroduced descriptor `shortcut` field and `ActionShortcut`, and
`LayeredKeyStack`/`validate_layered_key_status` keep a stack with remaining
local dispatch `partial` while naming the authority.

Wave 9 (`5b8b8f1`, `dbefa7a`) completed the per-application rebinding
scenario. `two_stroke_workspace_save_rebinding_retires_the_old_chord` exists in
both `rat-starter` and `rat-showcase`, alongside the existing `met-showcase`
`two_stroke_save_rebinding_is_dispatched_from_the_catalog`/
`live_gallery_rebinding_retires_the_old_chord` and `iced-showcase`
`catalog_rebinding_retires_the_old_chord`. Each rebinds `workspace.save` to the
two-stroke `g s`, proves the old `Ctrl+s` chord inert, and dispatches the save
only after the complete sequence.

- `core_ten_headless.conformance_kit` (closeout): `headless-components`,
  `mounted-tabs-policy`, `backend-neutral-input`, and `iced-showcase` are now
  ported checks, but the full package test/fmt/check list has not been run
  through xtask, so the closeout verification is still unrecorded.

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
  Iced mobile shared update path as pass. Iced Wayland and Pixel 9 Pro Fold are
  `blocked`; exact-Chromium Meteorite and Ratzilla, the portal exact-Chromium
  keyboard test, and Windows/macOS/iOS are `missing`.
- `workbench_demo.portal.scenario`: the exact-Chromium portal test is blocked;
  only the host portal tests exist.

Wave 8 (`89a3749`..`b403c94`, `7e5ae61`) completed the publication rails.
`cargo xtask check ratcore-publication` runs
`cargo package -p ratcore --list`, validates the manifest metadata and include
list, regenerates the public-API baseline in memory against
`ratcore/public-api.tsv` and its changelog binding, parses the README `targets`
block against the `pure-core` cells, audits `docs/publication-decisions.tsv`
and the inventory row, and scans workflows and tools for automated
`cargo publish`. Tests name an unrecorded `query::validate_query` removal, a
declared stale `wasm32-unknown-unknown` cell, a `published` row without a
matching publish decision, and a restored `src/host_portability.rs`. The
package scenario, semver, semver scenario, fresh targets, fresh-target
scenario, owner decision, and owner-decision scenario are checked.

Wave 9 (`10ba0a1`, `a90c74a`) completed the model-receipt rule.
`rats-verify::workbench_evidence` classifies each evidence cell, rejects a
model, compile, host-test, test-backend, or semantic receipt in a runtime cell,
and admits such a claim as `missing` with the exact mounted run.
`model_receipt_alone_leaves_meteorite_runtime_missing` asserts the
meteorite-exact-chromium cell stays missing and names its exact-Chromium next
action, `omitted_runtime_cells_are_rejected` requires every registered cell,
and `checked_table_is_admitted` requires the checked runtime table to keep
Meteorite non-pass while the model-receipt row passes.

- `ratcore_publication.package`: package metadata and the include list are
  present, but `cargo xtask check ratcore-publication` runs only
  `cargo package -p ratcore --list`; it does not run the named
  `cargo publish --dry-run -p ratcore` verification build.
- `workbench_demo.surface_evidence` (closeout): `cargo xtask check workbench
  readme-quickstart ratcore-publication hygiene` is now fully ported, but the
  full verification command and the test/fmt list have not been run, and the
  runtime cells remain blocked.

## split-ratcore-governance-into-xtask

- `ratcore_kernel_boundary.governance_eviction`: `host_portability`,
  `renderer_parity`, `ratatui_integration`, `snapshot_docs`, and
  `interaction_replay` now live in `rats-verify`. Wave 6 (`cc4c07c`) moved
  showcase fixture validation, parity summaries, and edge-case policy to
  `rats_verify::showcase_fixtures`, but deliberately retained the
  renderer-neutral fixture schema and built-in catalog in
  `ratcore::showcase_fixtures`; `ratcore::arlan_vault` and the
  `ratcore::showcase_renderers` vocabulary are also still exported because the
  public fixture catalog and `rat-ratzilla` consume them at runtime, and
  `rats-verify` publishes no `renderer_target_policy` alias. The accepted
  splits are recorded by MODIFIED deltas for `renderer-target-policy`,
  `renderer-parity-matrix`, `ratatui-integration`, `arlan-vault-port-catalog`,
  `subwayrat-web-renderer`, and `host-portability-evidence`.
- `ratcore_kernel_boundary.governance_eviction.scenario`: `cargo xtask hygiene`
  rejects a re-added `pub mod host_portability`, a leftover moved source tree,
  and any Ratcore source naming `rats_verify`; the fixture probe re-adds the
  module and a clean-kernel control proves the rule is the cause. Moved-test
  names are unchanged and confirmed with `cargo test -p rats-verify -- --list`;
  no automated name check is added.
- `rats_xtask.check_parity`: all 53 named profiles declared in
  `tools/check-workspace.sh` (omitting the `all` aggregate) are ported to
  `cargo xtask check <name>`;
  `list_marks_every_newly_ported_check`,
  `list_covers_every_script_supported_check`,
  `script_wrapper_delegates_every_ported_expansion_profile`, and
  `ported_checks_emit_typed_blocked_receipts_without_prerequisites` cover
  registration, wrapper delegation, and the typed `blocked` receipt for every
  expansion profile. `docs/generated/check-parity/manifest.tsv` now names every
  registered check with clean and negative evidence, and
  `check_parity_manifest_names_every_check_with_clean_and_negative_evidence`
  enforces exact coverage plus resolution of every script, command, path,
  record, and test token. Per-check clean-tree receipt recordings against the
  remaining scripts and their named negative probes are still absent.
- `rats_xtask.check_parity.scenario`: the downstream-authority check now runs
  natively; `docs/generated/downstream-authority/script-parity.txt` records the
  clean-tree and planted-probe results, and the shell rail is deleted in the
  same commit. The parity manifest records the remaining delegated scripts as
  authoritative for their clean and negative paths; per-check planted-probe
  receipts beyond `downstream-authority` are not recorded.
- `ratcore_kernel_boundary.governance_eviction` (closeout deltas): MODIFIED
  deltas are authored for the six capability files whose ownership changed;
  `deterministic-simulation-hooks` remains out of scope because this change
  does not move the simulation or replay runner.
- `rats_xtask.check_parity` (closeout verification): `cargo test -p
  rats-xtask` passed 11 unit, 23 CLI, and 8 portability tests, and `cargo xtask
  hygiene` passed. The full `ratcore` and `rats-verify` test lists, the
  workspace fmt check, `cargo xtask bless --check`, the remaining xtask check
  list, the Cairn gates, the stale `pure-core` report, and the per-check
  receipt parity remain outstanding.

**Wave 11 parity update.** `docs/generated/check-parity/receipts.tsv` now
records one ledger row per registered check: 19 passing, 2 passing with a typed
blocked scope, 3 failing on the clean tree, 17 typed `blocked`, and 19
explicitly `unverified`. The terminal-glyph boundary check was ported natively
and its shell rail retired in the same recording commit. The "still absent"
wording above is superseded; the 19 unverified checks and full closeout command
list remain.

Wave 9 (`d8fb164`..`45b96fd`) completed five split tasks.
`cargo xtask check runtime-contracts` resolves the full `cargo metadata`
closures for `rat-ratzilla` and `iced-widgets`, rejects `rats-verify` or
`rats-xtask` in either tree, and builds `rat-ratzilla` for
`wasm32-unknown-unknown` and `iced-widgets` for the host.
`xtask_sources_never_invoke_workspace_wide_test_fmt_or_clippy` rejects
`--workspace` anywhere in `xtask/src` and every unscoped `fmt --check`.
`bless_snapshot_leaves_receipts_and_stale_matrix_views_unchanged` runs
`cargo xtask bless snapshot`, proves `receipts.tsv` and `matrix.tsv` stay
byte-identical, and requires the checked view to report `pure-core` stale.
The downstream-authority, application-runtime, and command-model shell rails
are deleted and replaced by native typed checks; the workflow now runs
`cargo xtask check application-runtime command-model runtime-contracts`, and
`docs/workspace-validation.md` names the xtask commands. The hygiene rail
rejects every reference to a retired shell path outside `.cairn/` history and
its parity record; `retired_script_reference_is_reported_except_for_registry_and_parity_record`
covers the rejection and the exemptions, and no non-exempt tracked file names
a retired path. `docs/generated/downstream-authority/script-parity.txt` records
matching clean-tree and planted-probe results and the script-deleted claim.

Wave 10 (`e85fe5c`) completed the exact fail-closed scenario and added the
representative browser aggregate member. `meteorite-showcase-web` now runs
inside `check all` and declares a Chromium prerequisite.
`missing_chromium_blocks_the_showcase_web_check_with_a_typed_receipt` removes
only Chromium from `PATH` while keeping `bash` and asserts exit 65 with
`blocker=missing-prerequisite:command:chromium`;
`aggregate_without_chromium_reports_the_showcase_web_blocked_receipt` drives
`cargo xtask check all` in a workspace fixture without Chromium and asserts
exit 1 plus the `meteorite-showcase-web` blocked receipt. A fresh run exited 1
with 31 blocked receipts, including the browser receipt. The parity manifest
and the closeout receipt live under
`docs/generated/check-parity/`, and `check_parity_manifest_names_every_check_with_clean_and_negative_evidence`
plus `closeout_receipt_names_remaining_split_tasks` pin both records. Native
`metadata`, `ratcore`, `ratcore-format`, `workbench`, `readme-quickstart`,
`ratcore-publication`, and `hygiene` now emit typed prerequisite blockers
instead of untyped process failures.
