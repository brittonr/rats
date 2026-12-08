# Active Cairn task counts

Recomputed 2026-12-07 against `ce04ef9` after Wave 10. Counts are parsed from the
six active `.cairn/changes/*/tasks.md` lists. `docs/cairn-closeout.md` records
the acceptance behind every checked task and the exact gap for every unchecked
task.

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

Wave 11 completed the check-parity recording work at the evidence level. The
manifest now points every registered check at one row of
`docs/generated/check-parity/receipts.tsv`; native checks carry native negative
probes, delegated checks name script-owned negatives, external checks carry
typed blockers, and unrun checks are explicitly `unverified`. The
terminal-glyph boundary rail is native and its retired shell script was deleted
with matching script/native receipts. The `.cairn` checkboxes for this lane are
left for the integrating owner because this worker was scoped out of editing
task files; the recorded failures and 19 unverified checks are listed in
`docs/generated/check-parity/closeout.txt`.
