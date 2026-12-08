## Phase 1: Move existing simulation and replay

- [x] [serial] r[rats_sim.crate_boundary] Add `crates/rats-sim` (inventory: `public-library`, `preview`, `not-approved`) depending on `ratcore` and `blake3` only; add the hygiene rule.
- [x] [parallel] r[rats_sim.crate_boundary.scenario] Negative probes adding `ratatui` and `iced` to `rats-sim` fail `cargo xtask hygiene`.
- [x] [serial] r[rats_sim.migration] Move `ratcore/src/simulation/` and the replay runner from `ratcore/src/evidence/` into `rats-sim` with no re-export; update `iced-showcase`, `met-showcase`, `rat-performance-evidence`, `tools/chaoscontrol-bridge-harness`, and the moved example.
- [x] [parallel] r[rats_sim.migration.scenario] Assert the pilot probe and receipt hashes and every replay state hash in `docs/interaction-replay-fixtures.md` are unchanged; assert `ratcore` no longer exports `deterministic_simulation`.

## Phase 2: Scheduler, invariants, shrinker

- [x] [serial] r[rats_sim.interleaving] Implement the seeded scheduler, choice recording, virtual clock, and consumer-declared lifecycle facts.
- [x] [parallel] r[rats_sim.interleaving.scenario] Test seed-free replay from a choice sequence twice for byte-identical traces, and single-choice perturbation behavior.
- [x] [serial] r[rats_sim.effect_lifecycle] Implement the generation-tagged pending effect ledger with complete, fail, cancel, and supersede choices.
- [x] [parallel] r[rats_sim.effect_lifecycle.scenario] Test late delivery of a superseded generation and the recorded rejection.
- [x] [serial] r[rats_sim.invariants] Implement stable-ID invariants evaluated after every transition with first-violation stop.
- [x] [parallel] r[rats_sim.invariants.scenario] Test that a step-7 violation stops at step 7 and reports ID and choices.
- [x] [serial] r[rats_sim.shrinking] Implement budgeted choice-sequence shrinking and the versioned fixture writer.
- [x] [parallel] r[rats_sim.shrinking.scenario] RED: planted pause/seek/late-completion bug is found; GREEN: shrunk fixture is 1-minimal and reproduces its hash; budget exhaustion is reported.
- [x] [serial] r[rats_sim.fixture_drift] Implement fixture replay with schema, subject, invariant, and hash checks; route rewrites only through `cargo xtask bless`.
- [x] [parallel] r[rats_sim.fixture_drift.scenario] Test that a changed subject fails the fixture and leaves the file unchanged.
- [x] [serial] r[rats_sim.evidence_role] Register the deterministic-simulation evidence role in `rats-verify` and reject it for native, device, visual, browser, and host-portability grades.
- [x] [parallel] r[rats_sim.evidence_role.scenario] Offer a simulation receipt as `native-runtime-smoke` and assert rejection.

## Phase 3: Folio narration model

- [x] [serial] r[folio_narration_sim.injected_inputs] Replace `Listening::request_position`'s `static NEXT: AtomicU64` and `Listening::command`'s `cfg!` branch with injected request IDs and capability.
- [ ] [parallel] r[folio_narration_sim.injected_inputs.scenario] Host and Android instrumentation tests produce the same command sequence for the same inputs.
- [x] [serial] r[folio_narration_sim.model_authority] Extract narration decisions from `AudioService.java` into `mobile/folio/app/src/narration/` and route them through the JNI bridge in `android.rs`, one decision group per commit: audio focus and route, seek and retry, voice switch and speed, sleep timer, buffering and media buttons, chapter rollover.
- [x] [parallel] r[folio_narration_sim.model_authority.scenario] For each group, assert no Java decision branch remains and the service executes only returned commands.
- [x] [serial] r[folio_narration_sim.properties] Declare the narration invariants and a `rats-sim` subject with lifecycle facts for focus, route, foreground/background, and late player completions.
- [x] [parallel] r[folio_narration_sim.properties.scenario] Run focus-loss/user-pause/regain exploration with a pending buffer completion and assert no unrequested resume.

## Phase 4: Regression corpus and closeout

- [x] [serial] r[folio_narration_sim.regression_corpus] For `af783d1`, `7e04371`, `63607e1`, `f82f753`, `a1c295a`, `554cf20`, `fc4994d`, and `3909763`, write a model mutant, record the RED violation, check in the shrunk fixture, and record GREEN on the fixed model.
- [x] [parallel] r[folio_narration_sim.regression_corpus.scenario] Verify the `af783d1` mutant fixture is shrinker output, fails the user-pause invariant, and passes on the fixed model.
- [ ] [serial] r[folio_narration_sim.device_evidence] Run the matching `LISTENING.md` steps on an isolated emulator or test phone for every decision group before ticking its cutover. Host-only: no Pixel or isolated emulator is attached to this wave; the missing run is `mobile/folio/app/android-test/LISTENING.md` steps 1-5 with the imported fixture voice, focus loss/gain, media buttons, seek/retry, sleep timer, chapter rollover, and buffered playback.
- [x] [parallel] r[folio_narration_sim.device_evidence.scenario] Keep any group without a device run unchecked and listed as host-only.
- [ ] [serial] r[rats_sim.migration] Update `docs/deterministic-simulation-hooks.md` (scheduler and minimization now exist; VM campaigns still deferred), `docs/interaction-replay-fixtures.md`, and `docs/package-inventory.tsv`. Verify: `cargo test -p rats-sim`, `cargo test -p ratcore`, `cargo fmt --check -p rats-sim`, `cd mobile/folio/app && cargo test --locked`, `cargo xtask check simulation-hooks hygiene`, and the Cairn gates.
