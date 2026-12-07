# Active Cairn task counts

Recomputed 2026-12-07 against `432e136` after Wave 7. Counts are parsed from the
six active `.cairn/changes/*/tasks.md` lists. `docs/cairn-closeout.md` records
the acceptance behind every checked task and the exact gap for every unchecked
task.

| Change | Tasks | Complete | Remaining |
| --- | ---: | ---: | ---: |
| `adopt-rats-in-folio-and-facade-crates` | 23 | 16 | 7 |
| `automate-portability-ci-and-unblock-iced-upstream` | 19 | 9 | 10 |
| `build-rats-sim-deterministic-harness` | 27 | 21 | 6 |
| `complete-core-ten-headless-and-input-authority` | 23 | 14 | 9 |
| `ship-multi-surface-workbench-demo-and-docs` | 23 | 11 | 12 |
| `split-ratcore-governance-into-xtask` | 22 | 10 | 12 |
| **Total** | **137** | **81** | **56** |

The previous audit at `6106705` recorded 56 complete and 81 remaining. Wave 7
completed 25 tasks: six facade tasks (`cfdac6f`), seven simulator tasks
(`5f592ec`, `8d73406`, `167e063`, `0314127`, `d53c6c6`), five CoreTen/catalog
tasks (`4758a66`, `69cacc1`, `5761972`, `2c4a8ba`), and seven Workbench tasks
(`08cd05a`, `8ba127d`, `dfd5089`). No blocked, device, browser, runner, CI-run,
or leader-adapter task was inferred complete.
