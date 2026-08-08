## Phase 1: Scenarios and measurement policy

- [x] [serial] [depends:ship-linux-terminal-starter] r[performance_evidence.scenario_inventory] Inventory user-relevant pure, terminal, collection, editor, starter, and browser performance scenarios.
- [x] [parallel] r[performance_evidence.scenario_inventory.scenario] Add missing, duplicate, stale-dataset, unbounded, and effect-executing scenario negatives.
- [x] [serial] r[performance_evidence.measurement_protocol] Define build profiles, warm-up, samples, statistics, dispersion, timeout, runner identity, and blocked-run policy.
- [x] [parallel] r[performance_evidence.measurement_protocol.scenario] Self-test insufficient samples, excessive dispersion, timeout, stale tools, and semantic-output mismatch.

## Phase 2: Native Linux benchmarks

- [x] [serial] r[performance_evidence.pure_core_baseline] Add fixed Ratcore transition, replay, and collection-materialization benchmarks with operation counts and output hashes.
- [x] [parallel] r[performance_evidence.pure_core_baseline.scenario] Cover normal, large, invalid, and repaired datasets without timing rejected work as success.
- [x] [serial] r[performance_evidence.terminal_baseline] Add Linux Ratatui shell, table, tree, editor, and starter render benchmarks at fixed terminal sizes.
- [x] [parallel] r[performance_evidence.terminal_baseline.scenario] Cover idle invalidation, accepted redraw, resize, large collections, and bounded text input.

## Phase 3: Browser benchmarks and budgets

- [x] [serial] r[performance_evidence.browser_baseline] Add exact Chromium release-bundle startup, first accepted render, and representative interaction measurements.
- [x] [parallel] r[performance_evidence.browser_baseline.scenario] Add missing browser, stale bundle, console error, absent accepted marker, timeout, and cleanup negatives.
- [x] [serial] r[performance_evidence.regression_budgets] Publish reviewed scenario ceilings, rationale, baseline identity, and update policy.
- [x] [parallel] r[performance_evidence.regression_budgets.scenario] Prove noisy, undersampled, stale, or over-budget runs cannot publish a passing receipt or rewrite the baseline.

## Phase 4: Evidence and closeout

- [x] [serial] r[performance_evidence.verification] Add short and extended performance profiles, normalized reports, dependency boundaries, and explicit non-claims.
- [x] [parallel] r[performance_evidence.verification.scenario] Run Linux and exact Chromium evidence, report blocked infrastructure, and complete Cairn gates without Windows or macOS work.
