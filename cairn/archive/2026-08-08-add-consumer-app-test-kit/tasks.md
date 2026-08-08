## Phase 1: Contract and baseline

- [x] [serial] [depends:ship-linux-terminal-starter] r[consumer_app_testing.target_contract] Inventory existing replay, application-runtime, snapshot, browser, and PTY harness APIs and define the bounded consumer contract.
- [x] [parallel] r[consumer_app_testing.target_contract.scenario] Add contract negatives for private-state inspection, ambient effects, unbounded history, and renderer-type leakage.
- [x] [serial] r[consumer_app_testing.controlled_driver] Add the headless driver for typed messages, logical input, resize, ticks, effect outcomes, source closure, and quit.
- [x] [parallel] r[consumer_app_testing.controlled_driver.scenario] Test ordered delivery, rejected input, stale generations, capacity limits, and prior-state preservation.

## Phase 2: Waits and assertions

- [x] [serial] r[consumer_app_testing.waits] Add explicit-budget waits over caller-supplied state, effects, diagnostics, focus, and semantic projections.
- [x] [parallel] r[consumer_app_testing.waits.scenario] Test satisfied, unmet, unsupported, stale, and over-budget waits without sleeping.
- [x] [serial] r[consumer_app_testing.assertions] Add typed assertions and bounded failure reports for accepted transitions and projections.
- [x] [parallel] r[consumer_app_testing.assertions.scenario] Test stable step identity, expected/observed summaries, privacy exclusions, and no state mutation after failure.

## Phase 3: Snapshot adapters and adoption

- [x] [serial] r[consumer_app_testing.snapshots] Add deterministic state, semantic, Ratatui-cell, and Meteorite-projection snapshot adapters with explicit evidence roles.
- [x] [parallel] r[consumer_app_testing.snapshots.scenario] Add stale hash, missing adapter, unsupported role, duplicate identity, and implicit rewrite negatives.
- [x] [serial] r[consumer_app_testing.application_adoption] Adopt the test kit in the Linux starter and one `rat-showcase` multi-step flow.
- [x] [parallel] r[consumer_app_testing.application_adoption.scenario] Pair accepted and rejected scripts for both application consumers.

## Phase 4: Evidence and closeout

- [x] [serial] r[consumer_app_testing.verification] Add public usage documentation and a focused validation profile for the test kit and both consumers.
- [x] [parallel] r[consumer_app_testing.verification.scenario] Run focused package tests, snapshots, strict lint, dependency boundaries, hygiene, quality, and Cairn gates on Linux.
