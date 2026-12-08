# Cairn closeout audit

Audited 2026-12-07 against `23e2217` (`docs(cairn): avoid a retired script
path in the closeout`) after Wave 12: the checked dev-only libghostty-vt
oracle (`4d72774`, `a64007b`, `2760c1d`), the measured rat-starter live-edit
receipt (`cf659bc`), the browser-harness activation/package-source alignment
and missing-build-global fix (`67e4e61`, `023033b`), the Chrome for Testing
accessibility receipt (`2a6a5fe`), the exact-WASM CI ingest run (`7dcdc35`),
the iced-showcase public-vocabulary repair after the alias removal (`4a4ddcc`),
and a re-check of the Folio About notice (`e26e061`, already recorded in Wave
11). A task is checked only when its acceptance is present in the tree and
covered by a checked-in test, probe, or generated artifact. Device, browser,
runner-registration, CI-run, and owner-publish evidence is never inferred; an
unchecked task below names the exact remaining gap. Wave 12 flipped no task
boxes. Wave 13 (`9ffff064`) advanced the
`split-ratcore-governance-into-xtask` governance tasks and the
`build-rats-sim-deterministic-harness` narration model-authority tasks, and
added the combined mounted-browser, libghostty real-PTY, and Relax receipts;
the table reflects that re-check. The checked CI ingest no longer binds HEAD:
the matrix receipts bind
source hashes `6b8dda8f30419425dcd5b6b346966b09a42340eb` and
`dd44836d88a76f6bc54d70a4c2a5d31adc90cb6f`, while
`tools/host-portability-source-hash.sh` reports
`c2fdd26dc139401e46dba4789b7a3ede40c95290` at `23e2217`, because later
commits changed `tools/browser-accessibility-harness` and
`meteorite/crates/met-showcase`.

| Change | Tasks | Complete | Remaining |
| --- | ---: | ---: | ---: |
| `adopt-rats-in-folio-and-facade-crates` | 23 | 22 | 1 |
| `automate-portability-ci-and-unblock-iced-upstream` | 19 | 13 | 6 |
| `build-rats-sim-deterministic-harness` | 27 | 24 | 3 |
| `complete-core-ten-headless-and-input-authority` | 23 | 21 | 2 |
| `ship-multi-surface-workbench-demo-and-docs` | 23 | 21 | 2 |
| `split-ratcore-governance-into-xtask` | 22 | 19 | 3 |
| **Total** | **137** | **120** | **17** |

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

Wave 11 (`e26e061`) extends Folio's About notice to the linked Rats crates.
It is an attribution fix, not a Pixel 9 Pro Fold posture run through
`tools/build-mobile-folio-reader-android.sh`, so `behavior_parity` remains
unchecked and the rest of this section stands.

Wave 12 re-checked `e26e061`, which predates the Wave 11 baseline.
`mobile/folio/app/prepare-about.py` now admits the in-repo `ratcore`,
`iced-widgets`, and `rats-sim` MIT crates in the Rats licence section, so the
About stage no longer fails closed before `aapt2`. No Pixel 9 Pro Fold posture
run through `tools/build-mobile-folio-reader-android.sh` is recorded, and no
APK or device receipt was added, so `behavior_parity` remains unchecked.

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

Wave 11 (`4001799`) adds `tools/provision-chrome-for-testing.sh`, which
provisions the pinned browser for exact-Chromium cells. It does not register
`kiln-fleet` runners, dispatch a workflow run with ingest, or refresh the six
`wasm32-unknown-unknown` cells or the Linux `native-iced`/`native-iced-wayland`
cells. `fleet_runners`, `fleet_runners.scenario`, `fork_audit`,
`tracking_decision`, `tracking_decision.scenario`, and the
`portability_ci.ingest` closeout remain unchecked.

Wave 12 (`7dcdc35`) ingests the first dispatched fleet run. Run `47956963532`
on main `caefaf0` produced nine exact `wasm32-unknown-unknown` receipts;
`cargo xtask matrix ingest` accepted nine and dropped zero. `pure-core` and
`meteorite-components-wasm` compile cells are `supported`; `reusable-subwayrat`
compile failed, and the `meteorite-showcase-web`, `meteorite-web`, and
`ratzilla-web` browser-runtime grades failed. The six wasm cells are therefore
refreshed with two passes and four failures, but the Linux `native-iced` and
`native-iced-wayland` cells remain `stale`, and the eight Windows/macOS cells
remain `missing`. The producing runner was ephemeral (`self-hosted`,
`kiln-fleet`, `exact-target-x86_64-unknown-linux-gnu`, `grade-wasm-browser`,
`chromium`); no persistent runner registration, Wayland runner, or fresh
`native-iced` receipt exists. `fleet_runners` and `fleet_runners.scenario`
remain unchecked.

The ingest closeout also remains unchecked. `docs/host-portability.md` still
records the pre-run refresh at source hash
`3a747bedf6389039a74c4394c8777163a017bb33` with 11 stale cells, eight missing
cells, and `supported_cells=0`, while
`docs/generated/host-portability-matrix/receipt.txt` records source hash
`6b8dda8f30419425dcd5b6b346966b09a42340eb` and `supported_cells=2`. The
receipts bind `6b8dda8f...` or `dd44836d...`, and the current source hash is
`c2fdd26d...`, so the later `67e4e61` (`tools/browser-accessibility-harness`)
and `023033b` (`meteorite/crates/met-showcase`) changes already invalidated
the ingested cells at HEAD. The doc update, a HEAD-bound refresh, and the full
verification list remain outstanding. `fork_audit`, `tracking_decision`, and
`tracking_decision.scenario` are unchanged.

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

Wave 11 (`8836860`) records the libghostty-vt oracle provisioning and Relax
execution receipts. The Relax receipt ends `state_preservation=not tested` and
records no live edit, so it is execution evidence only. `e26e061` is the Folio
About-notice fix, not a `LISTENING.md` emulator or test-phone run. The
`injected_inputs.scenario`, `model_authority`, `model_authority.scenario`,
`device_evidence`, and `rats_sim.migration` closeout tasks remain unchecked.

Wave 12 (`4d72774`, `a64007b`) provisions and checks the dev-only
`libghostty-vt 0.2.2` oracle. `tools/check-ghostty-oracle.sh policy` validates
the pinned crates, lock checksums, feature gating, root-workspace exclusion,
and receipt shape; `runtime` requires Zig `0.15.2`, builds the vendored
library, and compares `docs/generated/libghostty-oracle/checked.txt`
(`kitty.cases=11`, `kitty.pass=11`, `typst.result=pass`). `a64007b` adds the
`sha256sum` prerequisite to the terminal-integrity preflight. This is terminal
oracle evidence for the open libghostty issue, not narration model authority
or device evidence, so it does not satisfy any task in this change. The
`simulation-hooks` check still fails closed without `CHAOSCONTROL_SOURCE`.

Wave 12 (`cf659bc`) measures Relax live editing for `rat-starter`: a function
body patches in 92.2 ms while `Model.count` moves 3 -> 4, and the receipt
records `state_preserved=yes` and `restart_observed=no`. A struct-field change
and an added `macro_rules!` still require a relaunch that resets state, so the
decision remains `no-go`. `rat-showcase` aborted on `/tmp` ENOSPC before a
frame or live edit, and `iced-showcase` has no live-edit test; the receipt
leaves both state-preservation cells unmeasured. This is issue #40 evidence,
not a `LISTENING.md` emulator/test-phone run or a model-authority cutover.
`injected_inputs.scenario`, `model_authority`, `model_authority.scenario`,
`device_evidence`, and the `rats_sim.migration` closeout remained unchecked
through Wave 12.

Wave 13 (`1d9dcdc`, `b203f1e`, `31a814d`, `cd1ced0`, `03ddacd`, `9b91e14`)
completes the host-side narration cutover named by the Wave 12 audit. A new
`narration::route` bridge forwards the noisy private-output fact and clears a
focus resume; the interrupted-transport decision returns an ordered command
list (`pause-transport`, `clear-focus-resume`, `release-wake-lock`,
`abandon-focus`, `emit-paused`, `update-session`, `update-notification`);
`narration::voice` validates a fetched candidate (token, phase, continuation,
parse, TTS readiness, cues) and schedules its first commit; `narration::sleep`
returns the chapter-end replacement request; and `narration::rollover` returns
explicit continue/finish/empty/play-next/loading/paused actions plus
`commit_switch` anchors. `AudioService.java` executes the returned actions and
commands, and the host structural scans deny the removed Java decision tokens.
`folio_narration_sim.model_authority` and
`folio_narration_sim.model_authority.scenario` are therefore checked.

`folio_narration_sim.device_evidence` stays unchecked. The checked-in
`android-test/NarrationDecisionInstrumentedTest.java` compiles against
`android.jar` and JUnit 4.13.2, but no Pixel or isolated emulator and no
instrumentation-runner harness are attached to this wave, so no device
sequence has run. The missing run remains `LISTENING.md` steps 1-5 for every
decision group. `rats_sim.migration` stays unchecked because this lane did not
run `cargo test -p rats-sim`, `cargo test -p ratcore`, or the
`simulation-hooks` xtask rail, which still fails closed without
`CHAOSCONTROL_SOURCE`.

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

Wave 11 (`451d41e`) restores Meteorite's legacy workspace files so `dx` builds
resolve again, but it adds no mounted receipts and no full conformance
test/fmt/check run. `core_ten_headless.mounted` remains at 28 partial cells and
the `core_ten_headless.conformance_kit` closeout remains unchecked.

Wave 12 (`67e4e61`, `023033b`, `2a6a5fe`, `7fbd18a`) tightens browser
evidence but does not add mounted family cells. `67e4e61` aligns harness
activation and records package-source evidence; `023033b` keeps a missing
build global unverified; `2a6a5fe` rebinds the accessibility runtime receipt
to the provisioned Chrome for Testing `Chrome/149.0.7827.53`
(`package_source: "chrome-for-testing"`); and `7fbd18a` keeps a committed
searchable select closed. The receipt mounts tabs, listbox, table-edit, and
knowledge-graph scenarios, but
`docs/generated/headless/mounted-family-cells.tsv` is unchanged: only the two
tabs cells are `complete`, and the other 28 cells remain `partial`. The
receipt is not a per-family receipt on the Subwayrat PTY, Meteorite
exact-Chromium, and Iced offscreen paths, and no full conformance
test/fmt/check run is recorded. `core_ten_headless.mounted` and the
`core_ten_headless.conformance_kit` closeout remain unchecked.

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

Wave 11 (`4001799`, `451d41e`) adds the pinned Chrome for Testing provisioner
and restores the Meteorite `dx` workspace, but
`docs/generated/workbench/runtime-status.tsv` still marks
`meteorite-exact-chromium`, `ratzilla-exact-chromium`, and
`portal-exact-chromium-keyboard-tree` as `missing`, with Iced Wayland and
Pixel 9 Pro Fold `blocked`. No browser receipt was refreshed, no portal
exact-Chromium scenario ran, and `ratcore_publication.package` still lacks the
named `cargo publish --dry-run -p ratcore` verification build.

Wave 12 does not refresh a Workbench surface cell.
`docs/generated/workbench/runtime-status.tsv` still marks
`meteorite-exact-chromium`, `ratzilla-exact-chromium`, and
`portal-exact-chromium-keyboard-tree` as `missing`, with `iced-linux-wayland`
and `pixel-9-pro-fold-android` blocked. The browser-harness alignment
(`67e4e61`), the missing-build-global fix (`023033b`), and the Chrome for
Testing receipt (`2a6a5fe`) cover accessibility fixtures, not the Workbench
bundles. No exact-Chromium Workbench or portal scenario ran, so
`workbench_demo.surface_evidence` and `workbench_demo.portal.scenario` remain
unchecked. `ratcore_publication.package` still lacks the named
`cargo publish --dry-run -p ratcore` verification build.

Wave 15 fixed the embedded Ratzilla defect instead of leaving the cells
blocked. `vendor/ratzilla/PATCH.md` records the one-hunk patch to Ratzilla
0.3.1 `DomBackend`: `Backend::size` re-measures the grid parent before
`Terminal::draw` resizes its buffer, and `Backend::draw` reuses that size, so
the allocation and the buffer cannot diverge. `tools/check-workbench-browser.sh`
now builds both production bundles and records three direct receipts:
`ratzilla-exact-chromium`, `meteorite-exact-chromium`, and
`portal-exact-chromium-keyboard-tree`. The portal scenario selects a tree node
with the keyboard in the embedded pane, observes three dispatches for three
events, and requires equal revision, tree, and table projections in both panes
with a rejected forged second-model negative. The bounded facts additionally
require `backend_size == grid_rows x grid_columns == grid_cells`
(`93x28`, 2604 cells). `workbench_demo.portal.scenario` is checked;
`workbench_demo.surface_evidence` remains unchecked because the Pixel 9 Pro
Fold cell still has no device.

## split-ratcore-governance-into-xtask

- `ratcore_kernel_boundary.governance_eviction`: complete in Wave 13
  (`f4911c1`..`697abaf`). Ratcore no longer declares `host_portability`,
  `renderer_parity`, `renderer_target_policy`, `ratatui_integration`, or
  `snapshot_docs`, and the evidence-classified items of `interaction_replay`
  live in `rats-verify`; `ratcore/examples/host_portability_*.rs` are gone and
  the matrix policy is owned by `cargo xtask matrix`. The renderer-neutral
  `showcase_fixtures` schema and built-in catalog, the `showcase_renderers`
  vocabulary, and the `arlan_vault` catalog stay in Ratcore as the classified
  runtime contracts consumed by `rat-ratzilla` and the public fixture catalog,
  while their validation and parity policy live in `rats-verify`. The wildcard
  `pub use ratcore::showcase_fixtures::*` and the private
  `renderer_target_policy` alias are gone: rats-verify imports concrete fixture
  names and reads `ratcore::showcase_renderers` directly.
- `ratcore_kernel_boundary.governance_eviction.scenario`: complete. `cargo
  xtask hygiene` rejects every forbidden module through
  `every_forbidden_governance_module_is_rejected_when_readded` and
  `readding_a_moved_governance_module_fails_the_hygiene_rail`, which loops the
  five names, asserts a clean kernel with the retained contracts passes, and
  checks package, rule, file, and line;
  `checked_in_ratcore_lib_declares_no_forbidden_governance_module` scans the
  checked-in kernel. The 131 pre-move test names are pinned in
  `crates/rats-verify/tests/fixtures/moved-test-names.txt`, and
  `moved_governance_test_names_are_unchanged` fails on a rename or removal.
  Direct runs at `697abaf`: `cargo test -p ratcore` (648 passed plus
  integration and doctests), `cargo test -p rats-verify` (252 lib plus 1
  integration), `cargo test -p rats-xtask` (13 unit, 24 CLI, 8 portability),
  `cargo xtask check ratcore hygiene host-portability-matrix-policy` (four pass
  receipts; the aggregate reports `BLOCKED supported=0/19`), and
  `cargo xtask bless --check` (17 views, 5 artifacts, and 6550 public items
  match). `cargo fmt --check -p ratcore` passes; `-p rats-verify` and
  `-p rats-xtask` remain red only on pre-existing diffs in `generated_views.rs`,
  `graduation.rs`, `manual/doc/assertions.rs`, `workbench_evidence.rs`,
  `commands/bless.rs`, `portability.rs`, and `portability_cli.rs`, none of which
  this change edits.
- `rats_xtask.check_parity`: every registered check now resolves through
  `docs/generated/check-parity/manifest.tsv` to one row of
  `docs/generated/check-parity/receipts.tsv` (`4da3cc0`, `3293b9d`). Of 60
  records, 19 pass, 2 pass with a typed blocked scope, 3 fail on the clean
  tree, 17 are typed `blocked`, and 19 are explicitly `unverified`; 29 checks
  remain delegated to scripts. `check_parity_manifest_names_every_check_with_clean_and_negative_evidence`
  validates coverage and receipt shape, but it does not turn an `unverified`
  row into a clean-tree parity run. The per-check parity tests are therefore
  incomplete and the task remains unchecked.
- `rats_xtask.check_parity.scenario`: Wave 11 (`4da3cc0`, `f097751`) ports the
  terminal-glyph boundary check natively in `xtask/src/checks/glyph.rs`,
  records the retired shell rail's passing clean receipt and the `std::env`
  planted-probe failure, deletes the terminal-glyph shell rail in
  the recording commit, and binds the ledger row to the native clean receipt.
  The prior downstream-authority record remains in
  `docs/generated/downstream-authority/script-parity.txt`. However,
  `application-runtime` and `command-model` scripts were deleted in `d8fb164`
  without matching script-side parity records, and 29 delegated checks still
  own scripts, so `repeat per check` is not met and the scenario remains
  unchecked.
- `ratcore_kernel_boundary.governance_eviction` (closeout deltas): complete.
  Seven MODIFIED deltas now exist under
  `.cairn/changes/split-ratcore-governance-into-xtask/specs/`:
  `renderer-target-policy`, `renderer-parity-matrix`, `ratatui-integration`,
  `arlan-vault-port-catalog`, `subwayrat-web-renderer`,
  `host-portability-evidence`, and `deterministic-simulation-hooks`. The last
  names `rats-sim` ownership of the simulation runtime, seeded scheduler, and
  shrinker, `rats-verify` ownership of replay and evidence policy, and the
  retained `ratcore::hash::blake3_hex` kernel contract.
- `rats_xtask.check_parity` (closeout verification): the receipt lane ran
  `cargo test -p rats-xtask`, `cargo xtask hygiene`, and the directly runnable
  native checks without a network prerequisite; main at `4001799` adds the
  governance rail and workspace/tool fixes but no new full-run receipt. The
  ledger records the exact clean-tree failures (`readme-quickstart` needs the
  README clone remote, `host-portability-matrix` lacks fresh direct cells, and
  `component-ir-pilot` finds decision-evidence drift), the external blockers,
  and the 19 checks whose clean runs were not executed under the shared `/tmp`
  build budget. Wave 13 ran `cargo test -p ratcore`, `-p rats-verify`, and
  `-p rats-xtask`, plus `cargo xtask check ratcore hygiene
  host-portability-matrix-policy` and `cargo xtask bless --check`;
  `cargo fmt --check -p ratcore` passes while `-p rats-verify` and
  `-p rats-xtask` keep the pre-existing diffs named above. The full `check all`
  execution, the Cairn gates, and the per-check parity rows remain outstanding
  for this task.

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

Wave 11 audit at `4001799` flipped no task boxes. The
`docs/generated/check-parity/closeout.txt` receipt marks
`rats_xtask.check_parity` and `rats_xtask.check_parity.scenario` complete; this
audit does not accept those lines because 19 records are explicitly
`unverified`, 3 fail on the clean tree, 29 checks remain delegated to scripts,
and `application-runtime`/`command-model` have no matching script-side parity
record. The governance rule and its probe are checked in (`5672ba6`), but
Ratcore still exports `showcase_fixtures` and `arlan_vault`, `rats-verify`
still keeps a private `renderer_target_policy` alias, only six of the seven
MODIFIED deltas exist, and the full `cargo test -p rats-verify` plus a
moved-test-name assertion are absent. The libghostty/Relax receipts (`8836860`)
are execution evidence only, the Folio About notice (`e26e061`) is not a Pixel
posture or `LISTENING.md` run, the Meteorite workspace repair (`451d41e`) adds
no mounted or browser receipts, and the pinned Chrome provisioner (`4001799`)
does not refresh a browser receipt or register a CI runner.

Wave 12 audit at `23e2217` flipped no split task boxes. `4a4ddcc` updates
`iced-showcase` to the public renderer vocabulary after the private alias
removal; it repairs a consumer, but Ratcore still exports `showcase_fixtures`
and `arlan_vault`, `rats-verify` still keeps a private
`renderer_target_policy` alias, only six of the seven MODIFIED deltas exist,
and the full `cargo test -p rats-verify` plus a moved-test-name assertion are
absent. `4d72774` adds a standalone `tools/check-ghostty-oracle.sh` dev rail;
it is not an xtask `SUPPORTED_CHECKS` entry and has no check-parity row, so it
neither completes nor is counted by `rats_xtask.check_parity`. The ledger is
unchanged at 60 records: 19 pass, 2 pass with a typed blocked scope, 3 fail on
the clean tree, 17 blocked, 19 unverified, and 29 script-authority checks. No
new full `ratcore`/`rats-verify`/`rats-xtask` test, fmt, `check all`, or Cairn
gate run is recorded. The 24 remaining tasks and their exact gaps are listed
above.

Wave 13 at `697abaf` completes the governance eviction, its scenario, and the
seven MODIFIED deltas; the two `rats_xtask.check_parity` tasks and the Phase 5
verification task remain, so the split change is 19 of 22. The eviction is
recorded as the accepted split: the five policy modules and the
`interaction_replay` evidence items are gone from Ratcore, while
`showcase_fixtures`, `showcase_renderers`, and `arlan_vault` remain as
classified runtime contracts for `public-library` consumers. The wildcard
fixture re-export and the old `renderer_target_policy` alias are removed, the
hygiene probe rejects every evicted module and accepts the retained contracts,
and a checked 131-name golden fails if a moved test is renamed or removed.
`docs/generated/check-parity/closeout.txt` still names the governance tasks as
remaining because the parity lane owns its regeneration; that line predates
this audit and is not evidence against the checked tasks.

Wave 13 audit at `d86fe2d` flipped no split task boxes. Two delegated checks
are now natively owned with recorded clean and planted-probe receipts:
`showcase-coverage` (`d76107f`) and `host-portability` (`d86fe2d`). The ledger
stays at 60 records with unchanged clean results (19 pass, 2 pass with a typed
blocked scope, 3 fail, 17 blocked, 19 unverified); authority is now 15 native,
28 script, 16 external, and 1 aggregate. `cargo xtask check host-portability`
replaces the vacuous `cargo fmt --check -p ratcore` and
`cargo test -p ratcore host_portability` filters with `-p rats-verify`, passes
40 focused policy tests, and matches every generated package/effect inventory;
its shell rail is deleted, both shell callers now invoke the xtask check, and
hygiene rejects the retired path. `showcase-coverage` replaces the awk/find/grep
extractor with native source parsing; its `--self-test` is replaced by extractor
unit tests and a fixture that plants a missing example on each of the three
front ends. The remaining 28 script-authority checks split into three groups.
The task's named `downstream-authority` check was already native: its shell
rail was deleted at `d8fb164`, and
`docs/generated/downstream-authority/script-parity.txt` records its matching
clean and planted-probe runs (`4da3cc0`, `f097751`). The 16 external rows keep
their typed blocked receipts for absent Android SDKs, trunk, Chromium, PTYs,
`TILE_SOURCE`, `CHAOSCONTROL_SOURCE`, and `cargo-octet`.
External artifact or private dependency absent: `starter` and
`terminal-integrity` (live PTY), `iced-showcase` (X11/Wayland),
`accessibility-evals` (fixture/browser rebuilds), `application-persistence`
(pinned private Amethystate), `quality` (cargo-octet), and
`host-portability-matrix` (fresh Windows/macOS direct receipts). Portable but
not yet ported or executed under the shared build budget:
`consumer-test-kit`, `performance-short`, `headless-components`,
`headless-conformance`, `date-picker-model`, `mounted-tabs-policy`,
`docking-identities`, `spreadsheet-addresses`, `text-selection`,
`prompt-completion`, `reusable-host-effects`, `backend-neutral-input`,
`wasm-library-coverage`, `host-portability-matrix-policy`,
`terminal-image-boundary`, `editor-document-view-evaluation`,
`component-inspection-evaluation`, and the three Arlan Vault rails whose
scripts still call each other (`arlan-vault-port-catalog`,
`arlan-vault-batches`, `arlan-vault-showcase`). `component-ir-pilot` currently
fails on checked decision-evidence drift, so it must not be converted to a
passing receipt. The per-check parity requirement and its scenario therefore
remain unchecked; the exact next unit is the Arlan Vault cluster or the
date-picker/docking text-scan profiles, both portable without a browser, PTY,
or private dependency.

## Wave 14 parity audit

Wave 14 at `78767b7` added two more natively owned checks with recorded clean
and planted-negative parity receipts:

- `editor-document-view-evaluation` (`82a550d`): the native module validates
  the same nine TSV matrices and special rows, compiles and runs
  `tools/editor-document-view-evaluation.rs`, enforces the same forbidden
  contract, dependency, Emacs/Tile, and pin scans, and compares the same
  regenerated `decision.txt`. `tools/check-editor-document-view-evaluation.sh`
  is deleted. Planting `pub struct EditorDocumentId;` in
  `ratcore/src/editor_document_parity_probe.rs` made both the retired script
  and the native check exit 1 with
  `unapproved production editor contract found: EditorDocumentId`.
- `component-inspection-evaluation` (`82a550d`): the native module validates
  the same fact/alternatives/family matrices, compiles and runs the private
  fixture, enforces the same production API/observer and Ratcore dependency
  scans, keeps the privacy-seed self-check, and compares the same regenerated
  `decision.txt`. `tools/check-component-inspection-evaluation.sh` is deleted.
  Planting `pub struct InspectionEnvelope;` in
  `ratcore/src/component_inspection_parity_probe.rs` made both the retired
  script and the native check exit 1 with
  `forbidden production inspection API/observer found: InspectionEnvelope`.

Both clean and negative receipt sets are recorded in
`docs/generated/check-parity/receipts.tsv`; the manifest marks both checks
native. Clean-result counts are unchanged at 19 pass, 2 pass with a typed
blocked scope, 3 fail, 17 blocked, and 19 unverified, because both checks
already had direct clean script receipts. Authority is now 18 native, 25
script, 16 external, and 1 aggregate.

Verification run in this lane: `cargo test -p rats-xtask` (32 unit, 26 CLI, 8
portability; all pass), `cargo xtask bless --check` (17 target-independent
views, 5 visual artifacts, and the 6550-item public API match),
`cargo xtask check component-inspection-evaluation`, and
`cargo xtask check editor-document-view-evaluation` (both pass clean without
their scripts), and `cargo xtask hygiene`.

The `rats_xtask.check_parity` and `rats_xtask.check_parity.scenario` tasks
remain unchecked: 25 script-authority checks still need a native equivalent,
a clean receipt, a named planted probe with an identical negative receipt, and
script deletion in the recording commit. Typed blockers for each remaining
script-authority check:

| Typed blocker | Checks |
|---|---|
| `blocked:toolchain-format-drift` | `docking-identities`, `spreadsheet-addresses`, `prompt-completion`, `consumer-test-kit` (format; its strict Clippy phase was not rechecked), and `date-picker-model` (its strict adapter Clippy fails on 15 `clippy::assertions_on_constants` findings in `iced-widgets` tests under the lane's Clippy; its first phase also formats) |
| `blocked:toolchain-format-drift+script-call-chain` | `text-selection` (also calls the reusable-host-effects and backend-neutral-input scripts), `terminal-image-boundary` (also invoked by reusable-host-effects) |
| `blocked:script-call-chain` | `reusable-host-effects` (invokes the terminal-image script); `arlan-vault-port-catalog`, `arlan-vault-batches`, `arlan-vault-showcase` (the PTY/Chromium `arlan-vault-runtime` script still invokes them) |
| `blocked:live-pty` | `starter`, `terminal-integrity` |
| `blocked:x11-wayland-smoke` | `iced-showcase` |
| `blocked:missing-prerequisite:command:trunk` | `backend-neutral-input` |
| `blocked:release-perf-samples` | `performance-short` |
| `blocked:adapter-build-budget` | `headless-components` |
| `blocked:family-receipt-rebuild` | `headless-conformance` |
| `blocked:package-test-build-budget` | `mounted-tabs-policy` |
| `blocked:stale-generated-profiles` | `wasm-library-coverage` (checked profiles omit `met-splat` and carry old package-set hashes) |
| `blocked:matrix-policy-not-ported` | `host-portability-matrix-policy` |
| `blocked:fresh-cross-platform-receipts` | `host-portability-matrix` |
| `blocked:checked-evidence-drift` | `component-ir-pilot` (fails today; must not be converted to a pass) |
| `blocked:private-dependency:amethystate` | `application-persistence` |
| `blocked:fixture-browser-rebuilds` | `accessibility-evals` |

The lane's stable `rustfmt 1.10.0` disagrees with the committed nightly
formatting (`cargo fmt --check -p met-docking` demonstrates the drift), so any
check whose first phase is `cargo fmt` needs the gate to run the nightly
rustfmt the tree was formatted with before its clean receipt is meaningful.
That prerequisite is external to this lane; no clean receipt is claimed for
those checks.

## Wave 15 parity ports

Wave 15 at `4be3ec1` retired three more shell rails with native implementations,
checked clean receipts, and planted negative probes whose diagnostics match the
retired scripts:

- `docking-identities` (`xtask/src/checks/docking.rs`): applies the same
  framework/persistence, string-alias, raw-field, and duplicate-ratio scans,
  requires the `flexible_layout/wire.rs` and `wire_v1.rs` conversion markers,
  and compares the checked typed-identity evidence with a fresh
  `met-docking` example run. `tools/check-docking-identities.sh` is deleted.
  Appending `// panel_id: String` to
  `meteorite/crates/met-docking/src/panels.rs` made both the retired script and
  the native check exit 1 with
  `raw semantic docking identity or insertion position re-entered a public domain API`.
- `spreadsheet-addresses` (`xtask/src/checks/spreadsheet.rs`): validates the
  address inventory and compatibility matrices, requires the typed coordinate
  and header markers, rejects raw public coordinates and geometry clamping,
  proves the four compile-fail role-swap fixtures, and compares the checked
  digest receipt. `tools/check-spreadsheet-addresses.sh` is deleted. Appending
  `// pub col: usize` to
  `subwayrat/crates/rat-spreadsheet/src/spreadsheet/coordinate.rs` made both
  rails exit 1 with
  `raw public spreadsheet coordinate or split header target re-entered a typed boundary`.
  Strict Clippy now runs with `--no-deps` so the subject package is checked
  without linting dependency crates that own their own checks.
- `prompt-completion` (`xtask/src/checks/prompt.rs`): validates the four
  checked matrices and replay scenarios, rejects provider/renderer/executor/
  clock dependencies and global prompt ownership, requires both production
  adapters, regenerates the deterministic replay, and compares the digest
  receipt. `tools/check-prompt-completion.sh` is deleted. Appending
  `// dioxus` to `ratcore/src/interaction/core.rs` made both rails exit 1 with
  `provider, renderer, executor, I/O, callback, or clock dependency entered Ratcore prompt`.

The ported format phases resolve a nightly-capable `rustfmt` at runtime
(`RUSTFMT` override, then `PATH`, then installed rustup toolchains) because
`meteorite/rustfmt.toml` enables nightly-only options. The receipts in this
lane were captured with `rustfmt 1.9.0-nightly (ac7f9ec7da 2026-03-20)` from
the installed `nightly-2026-03-21` toolchain; stable `rustfmt 1.10.0` cannot
honor that configuration. The two stale `met-docking` files the nightly
formatter still flagged were formatted with the same toolchain.

Both clean and negative receipt sets are recorded in
`docs/generated/check-parity/receipts.tsv`; the manifest marks all three checks
native. Clean-result counts are now 22 pass, 2 pass with a typed blocked scope,
3 fail, 17 blocked, and 16 unverified. Authority is now 21 native, 22 script,
16 external, and 1 aggregate.

Verification run in this lane: `cargo test -p rats-xtask`,
`cargo xtask bless --check`, `cargo xtask check docking-identities`,
`cargo xtask check spreadsheet-addresses`,
`cargo xtask check prompt-completion`, and `cargo xtask hygiene`.

The `rats_xtask.check_parity` and `rats_xtask.check_parity.scenario` tasks
remain unchecked: 22 script-authority checks still need a native equivalent, a
clean receipt, a named planted probe with an identical negative receipt, and
script deletion in the recording commit. Typed blockers for the remaining
script-authority checks:

| Typed blocker | Checks |
|---|---|
| `blocked:toolchain-format-drift` | `consumer-test-kit` (format; its strict Clippy phase was not rechecked) and `date-picker-model` (its first phase formats; strict adapter Clippy fails on `clippy::assertions_on_constants` in `iced-widgets` tests) |
| `blocked:toolchain-format-drift+script-call-chain` | `text-selection` (also calls the reusable-host-effects and backend-neutral-input scripts), `terminal-image-boundary` (also invoked by reusable-host-effects) |
| `blocked:script-call-chain` | `reusable-host-effects` (invokes the terminal-image script); `arlan-vault-port-catalog`, `arlan-vault-batches`, `arlan-vault-showcase` (the PTY/Chromium `arlan-vault-runtime` script still invokes them) |
| `blocked:live-pty` | `starter`, `terminal-integrity` |
| `blocked:x11-wayland-smoke` | `iced-showcase` |
| `blocked:missing-prerequisite:command:trunk` | `backend-neutral-input` |
| `blocked:release-perf-samples` | `performance-short` |
| `blocked:adapter-build-budget` | `headless-components` |
| `blocked:family-receipt-rebuild` | `headless-conformance` |
| `blocked:package-test-build-budget` | `mounted-tabs-policy` |
| `blocked:stale-generated-profiles` | `wasm-library-coverage` |
| `blocked:matrix-policy-not-ported` | `host-portability-matrix-policy` |
| `blocked:fresh-cross-platform-receipts` | `host-portability-matrix` |
| `blocked:checked-evidence-drift` | `component-ir-pilot` |
| `blocked:private-dependency:amethystate` | `application-persistence` |
| `blocked:fixture-browser-rebuilds` | `accessibility-evals` |
