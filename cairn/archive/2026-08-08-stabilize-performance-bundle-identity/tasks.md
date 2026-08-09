## Phase 1: Contract and baseline

- [x] [serial] r[performance_evidence.measurement_protocol] Record the path-dependent bundle-hash failure and define the stable build-path contract.
- [x] [parallel] r[performance_evidence.measurement_protocol.scenario] Add checks that reject missing remap rules, absolute identity paths, and content-insensitive bundle hashes.

## Phase 2: Deterministic bundle identity

- [x] [serial] r[performance_evidence.browser_baseline] Remap host build paths and hash ordered relative-path and content-hash pairs.
- [x] [parallel] r[performance_evidence.browser_baseline.scenario] Build the same source in two checkout paths and require one exact bundle identity.

## Phase 3: Evidence and closeout

- [x] [serial] r[performance_evidence.browser_baseline] Refresh the reviewed browser baseline without changing ceilings, datasets, or semantic identities.
- [x] [parallel] r[performance_evidence.browser_baseline.scenario] Prove stale, missing-marker, and changed-content evidence cannot rewrite or pass the baseline.
- [x] [serial] r[performance_evidence.measurement_protocol] Run focused format, lint, native, exact Chromium, hygiene, and Cairn checks.
- [x] [parallel] r[performance_evidence.measurement_protocol.scenario] Record the pre-existing workspace quality blocker without widening claims or lint exceptions.
