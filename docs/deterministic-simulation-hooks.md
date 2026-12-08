# Deterministic simulation hook readiness

This document records `r[deterministic_simulation_hooks.*]` and `r[rats_sim.*]` evidence. The accepted result is **hook-ready for the bounded provider-neutral headless pilot, with a local seeded scheduler and shrinker; defer every VM campaign**. It does not claim VM execution, fault application, snapshot restore, device audio behavior, or that simulation proves the absence of bugs.

## Reviewed source and dependency boundary

The reviewed source is the clean sibling `../chaoscontrol` at immutable Git revision `c6d8ec98c222f1a60b86a94f3a734e0d78676ff1` (dated 2026-07-16). Rats adapts ideas from these public surfaces:

| Surface | Reviewed identity | Rats use | Rejected coupling |
| --- | --- | --- | --- |
| `chaoscontrol-sdk` | package `0.1.0`, Rust 2021, Apache-2.0 | `chaoscontrol_init`, lifecycle setup, explicit-ID categorized assertions, `coverage::record_state`, VM-only `random_choice`, guidance compatibility, `WorkloadHarness`/`LocalDryRunReport` review | no SDK type in Ratcore, renderer props, or reusable default features; no default sibling path |
| full SDK feature | default `full`: `libc`, `rand 0.8`, `serde_json`, `linkme`, and `chaoscontrol-protocol/std` | private compatibility compile and local-output dry-run only | `/dev/mem`, transport, catalog linker slice, host fallback entropy, and output files remain outside authoritative state |
| no-op SDK | `default-features = false`, `no_std` stubs | private compile/equivalence check | a no-op SDK build is not replay or coverage evidence |
| workload harness | `docs/rust-workload-harness.md`; public `WorkloadHarness`, `WorkloadAdapterIdentity`, and `LocalDryRunReport` | report parser and evidence-class conventions | `WorkloadHarness::scenario` measures ambient `Instant::elapsed`; `elapsed_ms` is host telemetry and never enters deterministic history |
| guided random | `random_choice`, `ChaosControlRng` | only callable by the private bridge when `is_in_vm()` is true | local transport intentionally falls back to host entropy; the Rats bridge returns `LocalChoiceUsesHostEntropy` instead |
| assertion catalog | public compile-time `linkme` catalog and explicit-ID runtime assertion calls | Ratcore validates stable semantic IDs and FNV-1a `u32` collisions before calls | the public SDK cannot dynamically register Ratcore's runtime registry as a complete compile-time catalog; `DynamicCatalogRegistrationUnavailable` remains a promotion blocker |
| host/controller crates | `chaoscontrol-evidence`, VMM, explorer, replay, dashboard, fault and trace crates; AGPL-3.0-or-later under the reviewed licensing map | source concepts only: entropy classification and evidence-role separation | never a Rats library or private bridge dependency |

The compatibility graph compiled with Rust/Cargo `1.96.0` and contained `chaoscontrol-sdk`, Apache-2.0 `chaoscontrol-protocol`, and the full feature's ordinary crates.io dependencies. No `chaoscontrol-evidence`, VMM, explorer, guest runtime, mount setup, or AGPL package entered it. The reviewed workspace does not declare a lower `rust-version`, so this proves compatibility only with the current Rats toolchain, not a broader MSRV.

`tools/check-chaoscontrol-bridge.sh` requires `CHAOSCONTROL_SOURCE` explicitly, verifies the clean exact revision, then generates a temporary standalone manifest under `target/`. There is deliberately no checked `Cargo.toml` in `tools/chaoscontrol-bridge-harness/`, no root workspace member, no Git or sibling SDK dependency in normal metadata, and no SDK resolution when the command is not selected. This keeps a mutable sibling checkout out of default Cargo behavior while still compiling the reviewed bytes.

## Nondeterminism inventory

The checked family-level inventory is `docs/generated/simulation/nondeterminism-inventory.tsv`. It names owner, paths, semantic impact, current evidence, required seam, and next action for Ratcore, Subwayrat, Meteorite, showcases, browser paths, examples, tests, private bridge behavior, and future VM-controlled effects. Its classifications are exactly:

- `explicit-deterministic-input`;
- `replaceable-effect-port`;
- `observable-semantic-probe`;
- `externally-controlled-vm-behavior`;
- `unsupported-unbound-nondeterminism`;
- `non-semantic-telemetry`.

Important current boundaries:

- Ratcore reducers, animation elapsed input, interaction replay, and the new pilot remain pure and explicit.
- `rat-showcase` already normalizes physical events, explicit observation instants, elapsed timers, and typed `WorkOutcome` values, but its Crossterm event order and waits are not controlled by this change.
- Direct notification convenience clocks, command-history/path/diff filesystem access, system clipboard process/OSC52 output, image environment/device behavior, Typst processes, and interactive examples remain shell ports, test telemetry, or unbound.
- `met-cache` domain methods receive `web_time::Instant` explicitly; its tests' ambient helper is not campaign evidence. Dioxus scheduling, Gloo timeouts, toast/search timers, browser storage, DOM ordering, and paint remain unbound.
- A future VM may perturb real filesystem/process/device behavior, but hook readiness proves only stable request/start/typed-result observation. It does not prove a fault happened.

No number of probes upgrades an unbound row. A scenario remains partial or blocked until every behavior-affecting source is explicit, externally controlled with a typed observation point, or excluded as non-semantic telemetry.

## Provider-neutral contract

`rats_sim::deterministic_simulation` (moved out of Ratcore by `build-rats-sim-deterministic-harness`) owns no SDK, clock, RNG, executor, terminal, DOM, filesystem, process, environment, network, or renderer type. Ratcore retains only the kernel `hash::blake3_hex` contract used by evidence tooling; it no longer exports `deterministic_simulation` or `interaction_replay`.

### Identities

The registry covers scenario, probe, invariant, finite choice-point, state-projection, effect-class, and adapter-version namespaces. IDs are bounded lowercase semantic strings, ordered by namespace and ID, and may carry reviewed aliases. Current evidence must use the current ID; aliases are migration lookup only. Source paths and `.rs`/line identities fail. The public `project_simulation_id` uses the same 32-bit FNV-1a convention as the reviewed SDK, and registry construction rejects collisions across all namespaces. Tests use the real `costarring`/`liquid` FNV collision.

Current pilot identities use version suffix `v1`, including:

- scenario `simulation.scenario.workspace-effect-v1`;
- adapter `simulation.adapter.provider-neutral-v1`;
- choice `simulation.choice.initial-pane-v1`;
- effect `simulation.effect.persist-layout-v1`;
- state projection `simulation.state.workspace-effect-v1`;
- eight message/transition/invalidation/effect/choice/state/diagnostic/oracle probes;
- three always/sometimes/reachable invariant IDs.

A rename requires an alias or migration note plus a registry/schema review. Source movement alone does not change identity.

### Controls versus observations

`SimulationControlInput` is the only behavior-changing hook surface. It carries explicit logical ticks, finite choices with non-zero bounds, strictly ordered ready-event sources and selected source, typed effect results, or an explicit forbidden-source observation. Validation rejects regressing ticks, empty/out-of-range choices, bad scheduling sources, duplicate effect results, host clock, host randomness, and direct external I/O. Scripted, recording, and fail-closed no-input providers never sleep, poll, scrape output, or fall back to host values.

`SimulationProbeObserver` receives immutable, already validated records and returns no value. No-op and recording observers cannot insert, remove, retry, replace, or reorder messages. The Rust mutable callback boundary prevents safe concurrent reentry; the bounded session also records a reentrant/drop diagnostic if the boundary is entered while active.

### Probe schema and security

Probe schema `1` contains current probe/scenario IDs, supplied monotonic sequence, optional logical tick, semantic event, safe subject, outcome, optional lowercase canonical BLAKE3 identity, and a strictly key-ordered metadata vector. The metadata allowlist is limited to adapter, choice, diagnostic, effect, fault-control, invalidation, message, oracle, request, state-projection, and transition classes.

Bounds are 96 bytes per semantic value, 48 bytes per metadata key, 12 metadata pairs, 256 recorded probes, and 64 bounded diagnostics. Unknown schema/IDs, duplicate or regressing sequence, event/outcome mismatch, unordered/duplicate metadata, and overflow fail with stable codes. Raw text, clipboard/terminal/process output, credentials, secrets, environment values, unrestricted paths, debug strings, renderer objects, pointers, and ambient timestamp keys are rejected. Overflow and valid-history drops are counted; invalid probe data never changes accepted application state.

### Effect, state, and oracle seams

The pilot's declarative effect has request `request.persist-layout-1` and a registered operation class. `SimulationEffectTracker` checks request, start, and one terminal result and reports duplicate request/start, unknown adapter request, class drift, and duplicate/late completion. Tests cover completion, failure, cancellation, replacement, timeout, source closure, and an externally controlled typed failure. Raw operation payloads, commands, paths, handles, output, and credentials are absent.

State projection schema `1` contains at most 32 strictly ordered allowlisted semantic pairs. It includes the truncation marker in canonical bytes and BLAKE3. It excludes renderer/cache/DOM/terminal/handle state and sensitive text. Reject and deterministic truncate policies are explicit; version drift, unordered pairs, bad keys, renderer values, and overflow remain distinct.

Pure oracle rows map existing facts to always, sometimes, reachable, and unreachable categories with finite non-negative optional guidance. Summaries distinguish always pass/fail, sometimes observed/false-only, reached/unreached, unreachable preserved/violated, and cataloged-but-unobserved. NaN, infinity, negative guidance, duplicate IDs, unknown IDs, category drift, and unsafe details fail before bridge emission.

## Headless pilot and checked artifacts

The terminal/browser-free pilot applies a normalized semantic resize, drives explicit logical time and pane choice in either controlled order, emits a declarative persistence request, applies typed completion or failure, reports diagnostics and invalidation, performs orderly shutdown, evaluates oracles, and checkpoints canonical state. It does not instantiate Ratatui, Dioxus, a browser, a terminal, a filesystem, a process, a network client, or a host clock/RNG.

Tests compare no observer, no-op observer, and recording observer. Accepted state, effects, diagnostics, invalidation trace, and behavior/state identities match. Repeated controls produce byte-identical probe bytes. Independent clock, choice, event-order, and effect-result perturbations produce different classified behavior identities.

Checked artifacts:

| Artifact | Role | BLAKE3 |
| --- | --- | --- |
| `docs/generated/simulation/headless-probes.txt` | normalized provider-neutral success/failure observation history | `6fdf8fe05c927c7daa40469f81c2559ea1f1d5a2aa505daff977f793797c0d0e` |
| `docs/generated/simulation/headless-receipts.txt` | state/oracle/behavior identities and effect-result divergence | `5c34442f8d9e4b53d827a6070c03f6a17559bb973c417ac8667899dd30061750` |
| `docs/generated/simulation/chaoscontrol-local-receipt.txt` | public SDK full/local-output report parse | `e01074562c90bd37fa22f1b176b83007c5b68f44d5d8cf921ef350b4ddbaf11b` |
| `docs/generated/simulation/nondeterminism-inventory.tsv` | reviewed readiness inventory; no runtime/replay role | `b5f17ce1dccf60e6efc34289fe544cb8f5a982988941218d211130caec98c7d4` |

The local SDK receipt shows setup, three explicit-ID oracle calls, zero failures, zero random-choice calls, and two named compatibility blockers. It is labeled `instrumentation-dry-run`; ambient `elapsed_ms` and local random are excluded. No-op and full configurations compile. Local-output parsing proves public API wiring only.

## Seeded scheduler, invariants, and shrinking

`rats_sim::harness` adds the simulator around the provider-neutral hooks. A consumer builds a `SimSubject` value carrying its own model, `update`, effect-to-message adapter, lifecycle-fact-to-message adapter, observation function, and named invariants. `rats-sim` defines no universal `App` or `Runtime` trait.

- Every scheduler decision is a recorded `Choice`: deliver an external message or lifecycle fact by stable index, advance the virtual clock to an exact tick, or resolve a pending effect by complete, fail, cancel, or supersede. A seeded `SplitMix64` generator draws choices; replay uses only the recorded sequence and never the seed.
- The generation-tagged effect ledger keeps superseded entries. Issuing a newer effect for the same slot marks older unresolved generations as superseded, and a late completion of a superseded generation is still delivered with `stale = true` so the subject's rejection is observable in the trace.
- Invariants are evaluated after every accepted and rejected transition. The first violation stops the run and records the one-based step, stable invariant ID, and choices executed up to that step; no later transition runs.
- The shrinker performs delta-debugging chunk removal, single-choice removal, and resolution/index minimization while requiring the same invariant ID, under an explicit replay budget. It emits a versioned text fixture containing the schema version, subject identity and version, expected invariant, choice sequence, and BLAKE3 of the observation trace. An exhausted budget is reported and the best fixture found is still emitted.
- Fixture replay fails closed with a stable diagnostic on schema, subject, invariant, choice, or trace-hash drift and never rewrites the fixture. The replay API has no file writer. Checked fixtures are written only by an explicit bless path; `cargo xtask bless` currently fails closed with `bless-policy-module-not-linked`, so until that rail links a consumer's ignored generator is the only writer.

The harness tests cover seed-free byte-identical replay, single-choice perturbation reporting, a late superseded-generation completion, a step-7 invariant violation that stops at step 7, virtual clock and lifecycle facts, shrinker 1-minimality, fixture drift, and budget exhaustion. This is local model evidence; it is not device audio evidence and does not satisfy a native, visual, browser, or host-portability grade.

### Folio narration regression corpus

Folio's pure narration decision model is the first application subject. `mobile/folio/app/src/narration/` owns the decisions and `sim.rs` adapts it as a `SimSubject` with subject ID `folio.narration` and version `v1`; the module is test-only and `rats-sim` remains a path dev-dependency of the reader.

Eight historical `fix(folio)` bugs are encoded as mutant subjects. For each, the implementation mutates the model, finds the first failing seed in `0..4096`, shrinks it under a `4096`-replay budget, and checks in the shrinker's fixture under `mobile/folio/app/src/narration/fixtures/<commit>.txt`:

| Commit | Invariant | Fixture BLAKE3 | Choices |
| --- | --- | --- | --- |
| `af783d1` | `folio.narration.no-unrequested-resume` | `b711a49fac59bffba61a450a0c5ab872fec97cfcd3fdf6378cff7fb31f42c791` | 6 |
| `7e04371` | `folio.narration.loading-pause-holds` | `d9df4619921453bd206f7399e91f9ce8ede7c5646853f0e46c4a619907253a4a` | 4 |
| `63607e1` | `folio.narration.paused-seek-stays-paused` | `8d74c9c7226422f76caf955b3677bb550d75f0444c755cda51985bd5c0718491` | 4 |
| `f82f753` | `folio.narration.switch-defers-to-seek` | `1323322e8b1de8ead392f3509e905ebdc97b7557ae5d273da1a9f32fe9ac35dd` | 6 |
| `a1c295a` | `folio.narration.reselect-cancels-switch` | `dc2fbc9fb2c76f21ea58d4ddcae520604251bdb59d94a4f442bf7fceb59ab1c8` | 4 |
| `554cf20` | `folio.narration.read-here-settles` | `8f0a3fb3c37bce669f939e8775618846d4725d1547d9415ea639fce9af3a2d3e` | 5 |
| `fc4994d` | `folio.narration.rollover-keeps-timeline` | `4cbc417301de94de0d0f000055b9ebc357ebe8708f1170f77b5118cfe6443217` | 4 |
| `3909763` | `folio.narration.loading-keeps-skips` | `1c30860ece0c7d9965e7074140c118d991e542a62300475d74e9f2a8a7d25b35` | 1 |

`fixtures/receipts.tsv` records one row per commit with the same invariant, fixture BLAKE3, observation-trace hash, and choice count. The checked test parses every fixture, requires its canonical rendering to equal the checked-in text, requires the receipt row to match, replays it against the mutant and observes the named invariant, replays it against the fixed model without failure or choice rejection, and re-runs the shrinker to require the same bytes. The ignored `generate_regression_fixtures` test is the only writer; running it twice leaves every fixture and the receipt file byte-identical.

### Folio narration authority cutover

`mobile/folio/app/src/narration/` now owns all six decision groups through eight JNI bridges. `AudioService.java` forwards facts and executes the returned actions and commands; it keeps no duplicate rule for these groups:

- audio focus and route: `focus` and `route` decide pause, gain-resume, and noisy-output resume clearing;
- seek and retry: `seek` decides accepted seeks, retry tokens, resume actions, and an interrupted-transport command list;
- voice switch and speed: `voice` decides selection, prepared-candidate validation, first-commit scheduling, speed, and retry anchors;
- sleep timer: `sleep` decides set, clear, expiry, chapter-end hold, and the replacement-narrator request;
- buffering and media buttons: `media` decides loading toggles and whether a delivered part starts playback;
- chapter rollover: `rollover` decides segment, part-end, empty-chapter, retry, continuation, skip, and anchor actions plus `commit_switch`.

The residual Java branches named in the Wave 12 audit are gone: the route-change pause, the transport and retry defaults, switch-candidate validation (including TTS readiness, cues, token, and phase), the segment and part-end fallbacks, and the `switchWanted`/`pendingSwitch` rollover branch. Host tests assert every group's decisions, and structural scans deny the removed decision tokens in the forwarding methods. The transport action returns an ordered command list that Java dispatches without mutating focus, wake-lock, or phase state itself.

This is still model evidence only. No emulator or test-phone `LISTENING.md` run exists, and the checked-in `android-test/NarrationDecisionInstrumentedTest.java` compiles against `android.jar` and JUnit 4 but has not run on a device. `folio_narration_sim.device_evidence` therefore remains unchecked.

## Readiness matrix

| Scenario | Bound controls/probes | Unbound entropy | State/oracles | SDK status | Evidence class | Status / next action |
| --- | --- | --- | --- | --- | --- | --- |
| provider-neutral headless workspace/effect pilot | logical tick, finite choice, event order, typed effect result; semantic transition/effect/diagnostic/invalidation probes | none inside bounded scenario | v1 canonical projection; always/sometimes/reachable rows | full/no-op compile and local-output parse | local controlled hook evidence | **hook-ready**; still not an in-process simulator or VM workload |
| Folio narration model (`folio.narration` v1) | injected request IDs and capability, seed-free choice replay, virtual clock, typed player completions, focus/route/chapter lifecycle facts, ten named invariants; eight JNI decision bridges | `AudioManager` focus and route requests, `MediaSession`, and real player execution remain outside the model | full observation projection; eight shrunk mutant fixtures plus fixed-model pass; host decisions for all six groups | not mounted | local controlled model evidence | **model-complete (host-only)**; `AudioService.java` executes returned actions/commands; `LISTENING.md` device and instrumentation runs remain required |
| Subwayrat `rat-showcase` runtime | normalized messages, explicit elapsed/observation instant, typed work outcomes | Crossterm readiness/order, wall waiting, draw/backend failures, direct export/filesystem/process paths | no adopted app-state projection/catalog yet | not mounted | ordinary unit/runtime evidence | **partial**; map stable work IDs and bind event/timer ordering in a separate change |
| Meteorite application | pure Ratcore models and command-model transition shape | Dioxus scheduler/signals, Gloo timeout order, local storage and browser completion | no adopted app projection/catalog | not mounted | ordinary component evidence | **blocked**; add typed timer/storage results before campaign work |
| Ratzilla/browser shell | normalized Ratcore input/replay and browser smoke | browser event arbitration, timers/storage, DOM/runtime scheduling | renderer-neutral replay only | not mounted | browser smoke, not simulation | **blocked**; control semantic source order and effect completions |
| ChaosControl VM campaign | stable provider-neutral bridge inputs and IDs designed | initrd, VM runtime, transport, device schedule, fault profile, snapshots, minimization, accepted replay absent | bounded pilot projection available | dynamic catalog and local-choice blockers remain | none | **defer**; requires separate Cairn and campaign evidence |

## Promotion decision

**Defer campaign promotion.** The hook contract, bounded headless pilot, and local seeded scheduler are ready for future adapter work, but no ChaosControl VM campaign is enabled. A follow-up Cairn must bind workload/adapter/scenario identity, immutable SDK/package source, initrd/runtime, seed or schedule, execution/resource bounds, fault profile, artifact digests, snapshot lineage, and replay acceptance verdict. Public/default SDK adoption requires an independent license/dependency/MSRV/update-owner decision and resolution of dynamic catalog and deterministic local-choice gaps.

## Verification

Focused commands:

```text
./subwayrat/.cargo-check.sh fmt --check -p rats-sim
./subwayrat/.cargo-check.sh test -p rats-sim
./subwayrat/.cargo-check.sh run -p rats-sim --example deterministic_simulation_evidence -- --check
(cd mobile/folio/app && cargo test --locked --lib narration::)
nix develop . -c bash tools/check-simulation-boundaries.sh
CHAOSCONTROL_SOURCE=../chaoscontrol ./tools/check-workspace.sh simulation-hooks
./tools/check-workspace.sh metadata
./tools/check-workspace.sh hygiene
./tools/check-workspace.sh all
./tools/check-workspace.sh quality
cairn gate proposal prepare-deterministic-simulation-hooks --root .
cairn gate design prepare-deterministic-simulation-hooks --root .
cairn gate tasks prepare-deterministic-simulation-hooks --root .
cairn validate --root . --strict
```

The explicit simulation profile, moved `rats-sim` suite (provider-neutral hooks, interaction replay, and harness scheduler tests), evidence freshness, SDK full/no-op/local-output compatibility, metadata, and `cargo xtask hygiene` pass. Omitting `CHAOSCONTROL_SOURCE` fails closed with a supported setup path. The `rats-sim` dependency, source, migration, and inventory rules live in `cargo xtask hygiene`, whose negative probes reject `ratatui` and `iced`. Cairn results are recorded in `docs/workspace-validation.md`.
