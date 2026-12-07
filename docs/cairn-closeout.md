# Cairn closeout audit

Audited 2026-12-07 against `bcc798f` (`fix(ratcore): keep renderer keywords
out of the pure core`) after Wave 8: the forty validation-profile ports
(`09dd474`..`d028940`), the Ratcore publication rails
(`89a3749`..`b403c94`), CoreTen leader and live input
(`857ecb2`..`494d2d9`), the simulation replay hash re-assertion and Iced fork
audit (`6b044b2`), the Folio sleep and media cutovers
(`f810c7c`, `a99b11a`, `370b050`), and the effect/package fixes
(`daddb64`, `1affc4c`, `7e5ae61`). A task is checked only when its acceptance
is present in the tree and covered by a checked-in test, probe, or generated
artifact. Device, browser, runner-registration, CI-run, and owner-publish
evidence is never inferred; an unchecked task below names the exact remaining
gap.

| Change | Tasks | Complete | Remaining |
| --- | ---: | ---: | ---: |
| `adopt-rats-in-folio-and-facade-crates` | 23 | 16 | 7 |
| `automate-portability-ci-and-unblock-iced-upstream` | 19 | 12 | 7 |
| `build-rats-sim-deterministic-harness` | 27 | 22 | 5 |
| `complete-core-ten-headless-and-input-authority` | 23 | 20 | 3 |
| `ship-multi-surface-workbench-demo-and-docs` | 23 | 18 | 5 |
| `split-ratcore-governance-into-xtask` | 22 | 10 | 12 |
| **Total** | **137** | **98** | **39** |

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

- `folio_adoption.authority` (closeout): the Folio cutover docs describe the
  posture, back-stack, and task-slot contracts, and all four named checks
  (`iced-showcase`, `hygiene`, `downstream-authority`, `mobile-folio`) are now
  ported; no recorded run of the full package test/fmt/check list exists, so the
  closeout verification is still unrun.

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
  host-portability receipts were not regenerated. The checked
  `docs/generated/host-portability-matrix/receipt.txt` reports source hash
  `3be2b3b8768e4ce536c284cf143659f3cc0f17bb`, zero supported cells, and
  `verdict=BLOCKED`.
- `iced_upstream.tracking_decision.scenario`: no checked artifact runs
  `cargo tree -p iced-widgets` to show only upstream Iced sources, and the
  Linux X11 and Wayland native receipts have not been refreshed at the new
  source hash, so `cargo xtask check iced-showcase` cannot record the specified
  passing run.
- `iced_upstream.accesskit_boundary.scenario`: `docs/iced-native-renderer.md`
  records native accessibility `unsupported` with the `iced-maintainers` owner
  and the revisit trigger, but no test or generated matrix derives that state
  from a semantic receipt.
- `portability_ci.ingest` (closeout): all named checks, including
  `iced-showcase`, are now ported, but no dispatched workflow run with ingest
  exists and `docs/host-portability.md` has not been refreshed from ingested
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

Wave 8 (`6b044b2`) completed `rats_sim.migration.scenario`:
`crates/rats-verify/src/interaction_replay/doc_hashes.rs` recomputes every
BLAKE3 value in `docs/interaction-replay-fixtures.md` — the pilot probe and
receipt bytes, every replay state and snapshot hash, the legacy collection
receipt, and every checked renderer artifact — and requires exact set equality.
It also rejects a `ratcore/src/lib.rs` that declares either moved module.

- `folio_narration_sim.injected_inputs.scenario`: host and Android profile
  equality is tested through the same injected request and capability inputs;
  no on-device instrumentation test has run.
- `folio_narration_sim.model_authority`: partial. Three groups are cut over:
  audio focus (`narration::focus`, `nativeFocusDecision`), sleep timer
  (`narration::sleep`, `nativeSleepDecision`, including the chapter-end hold),
  and buffering/media buttons (`narration::media`, `nativeMediaDecision` and
  `nativeBufferDecision`); Wave 8 (`f810c7c`, `a99b11a`, `370b050`) added the
  sleep module and made the sleep and buffering/media decisions authoritative.
  Seek/retry, voice switch/speed, and the continuation/rollover decision in
  `finishSegment` still decide in Java; the JNI surface exposes only the four
  decision bridges above.
- `folio_narration_sim.model_authority.scenario`: focus, sleep, and
  buffering/media pass their static Java-free assertions; seek/retry, voice
  switch/speed, and chapter rollover still need assertions and cutovers.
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

- `canonical_input_authority.single_catalog.scenario`: `met-showcase` and
  `iced-showcase` replay the two-stroke `workspace.save` rebinding and retire
  the old chord; `rat-showcase` has no rebinding test, and `rat-starter` rebinds
  `increment` rather than `workspace.save`, so the per-application scenario is
  incomplete.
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
  Iced mobile shared update path as pass. Iced Wayland, Pixel 9 Pro Fold, exact-
  Chromium Meteorite and Ratzilla, and the portal exact-Chromium keyboard test
  are `blocked`; Windows, macOS, and iOS are `missing`.
- `workbench_demo.surface_evidence.scenario`: the runtime table records
  Meteorite as `blocked`, not `missing`, and no test enforces the
  model-receipt-without-mounted-run rule.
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

- `ratcore_publication.package`: package metadata and the include list are
  present, but `cargo xtask check ratcore-publication` runs only
  `cargo package -p ratcore --list`; it does not run the named
  `cargo publish --dry-run -p ratcore` verification build.
- `workbench_demo.surface_evidence` (closeout): `cargo xtask check workbench
  readme-quickstart ratcore-publication hygiene` is now fully ported, but the
  full verification command and the test/fmt list have not been run, and the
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
- `rats_xtask.check_parity`: all 53 named profiles declared in
  `tools/check-workspace.sh` (omitting the `all` aggregate) are ported to
  `cargo xtask check <name>`;
  `list_marks_every_newly_ported_check`,
  `list_covers_every_script_supported_check`,
  `script_wrapper_delegates_every_ported_expansion_profile`, and
  `ported_checks_emit_typed_blocked_receipts_without_prerequisites` cover
  registration, wrapper delegation, and the typed `blocked` receipt for every
  expansion profile. The per-check clean-tree receipt parity test against each
  script and its named negative probes is still absent.
- `rats_xtask.check_parity.scenario`: the downstream-authority check now runs
  natively; `docs/generated/downstream-authority/script-parity.txt` records the
  clean-tree and planted-probe results, and the shell rail is deleted in the
  same commit.
- `rats_xtask.fail_closed`: typed `blocked` receipts and nonzero exits now
  cover every expansion profile's command, environment, and file prerequisites
  (`ported_checks_emit_typed_blocked_receipts_without_prerequisites`), but no
  rule forbids workspace-wide test/fmt/clippy invocations, and the
  missing-browser/display/PTY paths are not exercised per check.
- `rats_xtask.fail_closed.scenario`: `meteorite-showcase-web` is now ported and
  declares a Chromium prerequisite, but no test removes only Chromium from
  `PATH` while leaving `bash` available; the blocked-receipt test clears the
  whole environment and stops at the earlier `bash` prerequisite.
- `rats_xtask.bless.scenario`: no test that a source edit leaves `receipts.tsv`
  unchanged while the view reports `pure-core` stale.
- `rats_xtask.script_retirement`: the downstream-authority,
  application-runtime, and command-model shell rails are deleted and ported to
  `cargo xtask check`; docs name the xtask commands.
- `rats_xtask.script_retirement.scenario`: `cargo xtask hygiene` rejects
  references to retired script paths outside `.cairn/` history.
- `ratcore_kernel_boundary.governance_eviction` (closeout deltas): no MODIFIED
  deltas are authored for the seven accepted requirement files.
- `rats_xtask.check_parity` (closeout verification): all named profiles are
  ported, so the closeout commands are no longer blocked by unported checks,
  but the full test/fmt/xtask list is not run, `pure-core` receipts are not
  reported as stale in that run, and the per-check receipt parity and script
  retirement remain.
