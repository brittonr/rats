## Why

Rats already has the pieces of a deterministic simulator but not the simulator. `ratcore::deterministic_simulation` (`ratcore/src/simulation/`, ~4.2k lines) is accepted as **hook-ready for the bounded provider-neutral headless pilot**: `run_headless_pilot` drives normalized resize, explicit logical ticks, finite choice, event order, and typed effect results. `docs/deterministic-simulation-hooks.md` explicitly does not claim a scheduler, fault application, minimization, or replay reproduction. `ratcore::interaction_replay` (`ratcore/src/evidence/`) replays hand-written logical scripts against pure targets, but cannot explore interleavings or shrink a failure.

The cost of that gap is visible in history. The repository has 42 `fix(folio)` commits; the latest 25 each touch `mobile/folio/app/android/AudioService.java` (3,405 lines) and the manual device script `mobile/folio/app/android-test/LISTENING.md`, for example `af783d1` (honor Pause during audio focus loss), `7e04371` (honor Android play/pause during buffering), `63607e1` (keep Resume available during a paused seek), `f82f753` (preserve unfinished seeks when changing narrators), `a1c295a` (cancel a voice switch when reselecting the current voice), `554cf20` (cancel pending narration seeks on Read here), `fc4994d` (keep the chapter seekable during rollover), and `3909763` (keep chapter skips available during loading). Every one is an ordering bug between a user input, an in-flight effect, and a platform event. None had a host-executable reproduction because the narration decisions live in Java, and the Rust side (`mobile/folio/app/src/listening.rs`) draws request IDs from a process-global `static NEXT: AtomicU64` and branches on `cfg!(target_os = "android")`.

## What Changes

- Add `crates/rats-sim`, a reusable deterministic simulation and property-testing crate depending only on Ratcore and `blake3`.
- Move `ratcore::deterministic_simulation` and the replay runner of `ratcore::interaction_replay` into `rats-sim` by clean cutover, keeping every checked BLAKE3 hash in `docs/interaction-replay-fixtures.md` and `docs/generated/simulation/` identical. Kernel contracts classified by `split-ratcore-governance-into-xtask` (for example `blake3_hex`) stay where that change put them.
- Add a seeded scheduler that interleaves consumer messages, effect completion, cancellation, failure, and supersession, virtual clock ticks, and consumer-declared lifecycle facts (resize, fold posture, audio focus loss and gain, audio route change, foreground and background).
- Add per-transition invariant checks, choice-sequence shrinking to a minimal failing trace, and a versioned text replay fixture that reproduces the failure byte for byte.
- In Folio, extract the narration decision rules from `AudioService.java` into a Folio-owned pure Rust module `mobile/folio/app/src/narration/` that the service calls through the existing JNI bridge; Java keeps only effect execution (player, `AudioManager` focus requests, `MediaSession`, noisy-route receiver) and forwards facts.
- Replace `Listening`'s global request counter and target `cfg!` branch with injected values so the model runs identically on host and device.
- Prove the harness by encoding the listed `fix(folio)` bugs as shrunk regression fixtures that fail against mutants reintroducing each bug and pass on the fixed model.

## Out of Scope

- An in-process async executor, threads, VM campaigns, or ChaosControl execution; the private bridge in `tools/chaoscontrol-bridge-harness` stays private and opt-in.
- Replacing Android device verification. `LISTENING.md` and device runs remain required evidence for the Folio cutover.
- Moving any Folio type, EPUB, audio, or Android concept into Ratcore or `rats-sim`.
- A universal `App` or `Runtime` trait.
- Renderer, visual, or host-portability evidence.

## Impact

- **Files**: new `crates/rats-sim/`; `ratcore/src/simulation/` and the replay-runner part of `ratcore/src/evidence/` (moved); `ratcore/examples/deterministic_simulation_evidence.rs` (moved); callers in `iced/crates/iced-showcase`, `meteorite/crates/met-showcase`, `subwayrat/crates/rat-performance-evidence`, `tools/chaoscontrol-bridge-harness`; `mobile/folio/app/src/narration/`, `listening.rs`, `reader_audio.rs`, `android.rs`, `mobile/folio/app/android/AudioService.java`; `docs/deterministic-simulation-hooks.md`, `docs/interaction-replay-fixtures.md`, `docs/package-inventory.tsv`.
- **Dependencies**: `rats-sim` → `ratcore`, `blake3`. `folio-reader` gains `rats-sim` as a path dev-dependency only.
- **Evidence**: simulation evidence is its own role; it never satisfies native runtime, device, visual, or host-portability grades.
- **Testing**: moved-hash identity tests, scheduler determinism tests, shrinker tests, fixture drift tests, Folio narration properties and regression fixtures with mutant runs, `cargo test -p rats-sim`, Folio host tests, and a device run of `LISTENING.md` for the JNI cutover.
