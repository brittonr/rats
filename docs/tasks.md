# Active Cairn task counts

Recomputed 2026-12-07 against `6106705` after Wave 6. Counts are parsed from the
six active `.cairn/changes/*/tasks.md` lists. `docs/cairn-closeout.md` records
the acceptance behind every checked task and the exact gap for every unchecked
task.

| Change | Tasks | Complete | Remaining |
| --- | ---: | ---: | ---: |
| `adopt-rats-in-folio-and-facade-crates` | 23 | 10 | 13 |
| `automate-portability-ci-and-unblock-iced-upstream` | 19 | 9 | 10 |
| `build-rats-sim-deterministic-harness` | 27 | 14 | 13 |
| `complete-core-ten-headless-and-input-authority` | 23 | 9 | 14 |
| `ship-multi-surface-workbench-demo-and-docs` | 23 | 4 | 19 |
| `split-ratcore-governance-into-xtask` | 22 | 10 | 12 |
| **Total** | **137** | **56** | **81** |

The previous audit at `f485d85` recorded 55 complete and 82 remaining. Wave 6
completed `folio_adoption.authority`: `8078bcd` ported
`cargo xtask check downstream-authority`, which runs
`tools/check-downstream-authority.sh` over both `ratcore` and
`iced/crates/iced-widgets` and their manifests. No blocked or external task was
inferred complete.
