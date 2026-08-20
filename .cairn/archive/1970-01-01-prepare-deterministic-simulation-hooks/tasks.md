## Phase 1: Source audit and nondeterminism inventory

- [x] [serial] r[deterministic_simulation_hooks.source_adoption] Record the reviewed `../chaoscontrol` revision, `chaoscontrol-sdk` version/license/features/public APIs, local/full/no-op semantics, transitive dependencies, Rust/toolchain compatibility, distribution options, and the no-default-sibling-path decision.
- [x] [parallel] r[deterministic_simulation_hooks.source_adoption.scenario] Add a compatibility note proving the SDK local random fallback is host-random, workload scenario duration is ambient telemetry, and `chaoscontrol-evidence` is AGPL reference material rather than a Rats dependency.
- [x] [serial] r[deterministic_simulation_hooks.inventory] Inventory ambient clock, timer, randomness, scheduler/event arbitration, filesystem, process, environment, clipboard, browser, network-like, persistence, renderer, and effect-completion paths across Ratcore, Subwayrat, Meteorite, showcases, examples, and tests.
- [x] [parallel] r[deterministic_simulation_hooks.inventory.scenario] Classify each path as explicit deterministic input, replaceable effect port, observable semantic probe, externally controlled VM behavior, unsupported/unbound nondeterminism, or non-semantic telemetry, with owner and next action.
- [x] [serial] r[deterministic_simulation_hooks.readiness] Publish a readiness matrix for representative headless, Subwayrat, Meteorite, and browser scenarios that names bound and unbound time/RNG/scheduling/I/O sources without claiming VM replay readiness.

## Phase 2: Provider-neutral hook contracts

- [x] [serial] r[deterministic_simulation_hooks.identities] Define checked semantic IDs and a registry for scenarios, probes, invariants, choice points, state projections, effect classes, and adapter versions, including deterministic ChaosControl `u32` projection and collision detection.
- [x] [parallel] r[deterministic_simulation_hooks.identities.scenario] Add duplicate, collision, rename/alias, unknown-ID, and unstable source-location negative fixtures while preserving accepted semantic identifiers.
- [x] [serial] r[deterministic_simulation_hooks.probe_contract] Define the versioned bounded probe record, semantic event vocabulary, logical sequence/tick rules, deterministic encoding, metadata allowlist, truncation/drop policy, and stable diagnostics.
- [x] [parallel] r[deterministic_simulation_hooks.probe_contract.scenario] Test byte-stable ordering and reject unknown versions, duplicate/out-of-order sequence, invalid event/outcome combinations, oversized fields, unordered metadata, ambient timestamps in deterministic fields, and forbidden sensitive values.
- [x] [serial] r[deterministic_simulation_hooks.control_inputs] Define explicit logical clock, finite choice, event-selection, and typed effect-result inputs separately from read-only observers, with scripted, recording, and no-op test implementations.
- [x] [parallel] r[deterministic_simulation_hooks.control_inputs.scenario] Prove empty choice sets, out-of-range choices, regressing ticks, unknown scheduler sources, duplicate effect results, host random, host wall clock, and direct external I/O fail with classified diagnostics rather than fallback values.

## Phase 3: Application/effect/state instrumentation

- [x] [serial] r[deterministic_simulation_hooks.transition_hooks] Instrument the typed application-runtime pilot at normalized message, update result, diagnostic, invalidation, and state-checkpoint boundaries without storing observer handles in authoritative domain state.
- [x] [parallel] r[deterministic_simulation_hooks.transition_hooks.scenario] Compare no observer, no-op observer, and recording observer for accepted, rejected, ignored, resize, logical timer, and shutdown messages and require identical state/effect/diagnostic/invalidation outcomes.
- [x] [serial] r[deterministic_simulation_hooks.effect_hooks] Give adopted effects stable request identities/classes and observe request, start, completion, failure, cancellation, replacement, timeout, and source-closure outcomes returned through typed messages.
- [x] [parallel] r[deterministic_simulation_hooks.effect_hooks.scenario] Use scripted adapters to cover success, failure, cancellation, replacement, late/duplicate completion, missing adapter, and externally controlled fault outcomes without raw handles, paths, payloads, or process output in probes.
- [x] [serial] r[deterministic_simulation_hooks.state_coverage] Define bounded canonical state projections and BLAKE3 hashes for the pilot, plus allowlisted semantic state pairs suitable for `chaoscontrol_sdk::coverage::record_state`.
- [x] [parallel] r[deterministic_simulation_hooks.state_coverage.scenario] Test ordered collection normalization, equivalent-state hash stability, projection-version drift, bounds/truncation, renderer-state exclusion, and text/path/secret redaction.
- [x] [serial] r[deterministic_simulation_hooks.oracles] Map existing pure validators, invariant facts, reachability points, and optional finite guidance distances into provider-neutral oracle records with stable categories and details.
- [x] [parallel] r[deterministic_simulation_hooks.oracles.scenario] Cover always pass/fail, sometimes observed/unobserved, reachable/unreached, diagnostic stability, invalid/non-finite guidance, duplicate IDs, and cataloged-but-unobserved invariants.

## Phase 4: ChaosControl bridge and headless pilot

- [x] [serial] r[deterministic_simulation_hooks.chaoscontrol_bridge] Implement a private opt-in bridge using only public APIs from the pinned Apache-2.0 `chaoscontrol-sdk`, mapping lifecycle, categorized oracles, finite choices, guidance, and state coverage while keeping SDK types out of Ratcore and reusable default APIs.
- [x] [parallel] r[deterministic_simulation_hooks.chaoscontrol_bridge.scenario] Compile/test the bridge in reviewed full/local-output and no-op configurations, parse local output with the SDK report model, verify stable-ID/catalog behavior, and record an upstream blocker instead of using hidden APIs if the public SDK is insufficient.
- [x] [parallel] r[deterministic_simulation_hooks.boundary] Prove root metadata, normal tests, reusable package feature trees, and public APIs do not require `../chaoscontrol`, `chaoscontrol-sdk`, `chaoscontrol-evidence`, VMM, explorer, VM transport, guest runtime, libc mount setup, or AGPL dependencies.
- [x] [serial] r[deterministic_simulation_hooks.headless_pilot] Build a bounded terminal/browser-free scenario over a representative typed transition with logical time, finite choice or event selection, declarative effect success/failure, diagnostics, oracle facts, and canonical state checkpoints.
- [x] [parallel] r[deterministic_simulation_hooks.headless_pilot.scenario] Run identical controlled histories twice for byte-identical normalized probes/state hashes, perturb clock/choice/order/effect result independently for classified divergence, and validate a ChaosControl local instrumentation dry-run without labeling it deterministic replay.

## Phase 5: Security, validation, and future promotion

- [x] [parallel] r[deterministic_simulation_hooks.security] Verify allowlisted bounded probe metadata excludes raw user text, clipboard/terminal/process output, credentials, environment values, unrestricted paths, renderer objects, pointers, and arbitrary debug strings; test overflow, drop, and reentrancy behavior.
- [x] [serial] r[deterministic_simulation_hooks.verification] Run focused Ratcore/application-runtime/showcase/renderer formatting and tests, SDK compatibility checks, dependency searches, metadata, hygiene/quality, and Cairn validation; record exact commands, source identity, probe schema/registry versions, and remaining unbound entropy.
- [x] [serial] r[deterministic_simulation_hooks.promotion] Decide whether the hooks are ready for a follow-up in-process or ChaosControl VM workload campaign; require separate Cairn/evidence for initrd packaging, fault profiles, VM execution, snapshots, minimization, replay verdicts, CI promotion, or public/default SDK adoption.
