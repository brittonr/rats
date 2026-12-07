# Active Cairn task counts

Recomputed 2026-12-07 against `bcc798f` after Wave 8. Counts are parsed from the
six active `.cairn/changes/*/tasks.md` lists. `docs/cairn-closeout.md` records
the acceptance behind every checked task and the exact gap for every unchecked
task.

| Change | Tasks | Complete | Remaining |
| --- | ---: | ---: | ---: |
| `adopt-rats-in-folio-and-facade-crates` | 23 | 16 | 7 |
| `automate-portability-ci-and-unblock-iced-upstream` | 19 | 12 | 7 |
| `build-rats-sim-deterministic-harness` | 27 | 22 | 5 |
| `complete-core-ten-headless-and-input-authority` | 23 | 20 | 3 |
| `ship-multi-surface-workbench-demo-and-docs` | 23 | 18 | 5 |
| `split-ratcore-governance-into-xtask` | 22 | 10 | 12 |
| **Total** | **137** | **98** | **39** |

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
