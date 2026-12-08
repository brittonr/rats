# Active Cairn task counts

Recomputed 2026-12-07 against `23e2217` after Wave 12. Counts are parsed from
the six active `.cairn/changes/*/tasks.md` lists. `docs/cairn-closeout.md`
records the acceptance behind every checked task and the exact gap for every
unchecked task.

| Change | Tasks | Complete | Remaining |
| --- | ---: | ---: | ---: |
| `adopt-rats-in-folio-and-facade-crates` | 23 | 22 | 1 |
| `automate-portability-ci-and-unblock-iced-upstream` | 19 | 13 | 6 |
| `build-rats-sim-deterministic-harness` | 27 | 22 | 5 |
| `complete-core-ten-headless-and-input-authority` | 23 | 21 | 2 |
| `ship-multi-surface-workbench-demo-and-docs` | 23 | 19 | 4 |
| `split-ratcore-governance-into-xtask` | 22 | 16 | 6 |
| **Total** | **137** | **113** | **24** |

The previous audit at `6106705` recorded 56 complete and 81 remaining. Wave 7
completed 25 tasks: six facade tasks (`cfdac6f`), seven simulator tasks
(`5f592ec`, `8d73406`, `167e063`, `0314127`, `d53c6c6`), five CoreTen/catalog
tasks (`4758a66`, `69cacc1`, `5761972`, `2c4a8ba`), and seven Workbench tasks
(`08cd05a`, `8ba127d`, `dfd5089`). No blocked, device, browser, runner, CI-run,
or owner-publish task was inferred complete.

Wave 8 completed 17 tasks: three Iced upstream tasks (`6b044b2`: single pin,
single-pin scenario, fork-audit scenario), one simulator scenario (`6b044b2`:
replay hash re-assertion), six CoreTen input tasks (`857ecb2`..`494d2d9`:
single catalog, display-projection scenario, leader layer, leader-layer
scenario, descriptor-retirement scenario, parity scenario), and seven Ratcore
publication tasks (`89a3749`..`b403c94`, `7e5ae61`: package scenario, semver,
semver scenario, fresh targets, fresh-target scenario, owner decision,
owner-decision scenario). No blocked, device, browser, runner, CI-run, or
owner-publish task was inferred complete.

Wave 9 completed 12 tasks: five Folio tasks (`db1a42a`..`99a0a87`, `2412e59`:
reading themes, theme scenario, scrubber, scrubber scenario, saved-locator
parity scenario), one CoreTen task (`5b8b8f1`, `dbefa7a`: per-application save
rebinding), one Workbench task (`10ba0a1`, `a90c74a`: model receipt leaves the
Meteorite runtime cell missing), and five split tasks (`d8fb164`..`45b96fd`:
runtime-contracts scenario, fail-closed implementation, bless scenario, script
retirement, script-retirement scenario). No blocked, device, browser,
runner-registration, CI-run, or owner-publish task was inferred complete.

Wave 10 completed 3 tasks: one Folio closeout (`41cda96`: the three authority
docs and the recorded `ratcore`/`iced-widgets`/`rat-showcase`, package format,
Folio `cargo test --locked`, and `iced-showcase hygiene downstream-authority
mobile-folio` run; the Pixel posture pass remains the separate
`behavior_parity` gap), one portability scenario (`39d9652`: a semantic
receipt publishes native Iced accessibility as `unsupported` with owner and
trigger), and one split scenario (`e85fe5c`: `check all` in a Chromium-free
fixture emits the `meteorite-showcase-web` blocked receipt and exits 1). The
ingest closeout, tracking-decision execution, check-parity receipts,
governance eviction and deltas, mounted/device surfaces, the Meteorite portal
scenario, and the `CHAOSCONTROL_SOURCE`-gated simulation closeout remain
unchecked; no blocked, device, browser, runner-registration, CI-run, or
owner-publish task was inferred complete.

Wave 11 added the governance-eviction hygiene rail and six MODIFIED deltas
(`5672ba6`, `68984aa`), the 60-record check-parity ledger and native
terminal-glyph rail (`4da3cc0`, `3293b9d`, `f097751`), libghostty-vt/Relax
execution receipts (`8836860`), the Folio About notice (`e26e061`), the
Meteorite legacy workspace repair (`451d41e`), and the pinned Chrome for
Testing provisioner (`4001799`). The audit flipped no boxes. The governance
scenario is close but still lacks the full `cargo test -p rats-verify` run and
a moved-test-name assertion; the parity serial task still has 19 explicit
`unverified` records, 3 clean-tree failures, and 29 delegated scripts, and its
scenario still lacks matching script-side receipts for the retired
`application-runtime` and `command-model` rails. Six of the seven named
MODIFIED deltas exist. The device, browser, mounted, runner-registration,
dispatched-ingest, and owner-publish gaps are unchanged. No blocked, device,
browser, runner-registration, CI-run, or owner-publish task was inferred
complete.

Wave 12 added the checked dev-only libghostty-vt oracle (`4d72774`, `a64007b`,
`2760c1d`), the rat-starter-only Relax live-edit receipt (`cf659bc`), the
browser-harness alignment and missing-build-global fixes (`67e4e61`,
`023033b`), the first exact-WASM CI ingest run (`7dcdc35`), the Chrome for
Testing accessibility receipt (`2a6a5fe`), and the iced-showcase
public-vocabulary repair after the alias removal (`4a4ddcc`). The audit
flipped no boxes. The oracle is issue evidence and does not satisfy a Cairn
task; the Relax receipt leaves `rat-showcase` and `iced-showcase` state
preservation unmeasured and keeps the `no-go` decision; the CI run was
produced by an ephemeral runner, leaves the Linux `native-iced`/
`native-iced-wayland` cells stale, and its receipts no longer bind HEAD after
`67e4e61`/`023033b` changed source-hash inputs; the browser receipt is a
Chrome for Testing accessibility receipt, not the missing Workbench
exact-Chromium or portal scenario; and Ratcore still exports
`showcase_fixtures`/`arlan_vault`, with the parity ledger unchanged. No
blocked, device, browser, runner-registration, CI-run, or owner-publish task
was inferred complete.
