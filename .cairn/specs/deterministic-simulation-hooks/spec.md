# Deterministic Simulation Hooks Specification

## Purpose

Defines the `deterministic-simulation-hooks` capability.

## Requirements

### Requirement: Reviewed deterministic-simulation source boundary

r[deterministic_simulation_hooks.source_adoption] The system MUST record the immutable ChaosControl revision, Rust SDK package/version/license, selected public APIs and features, transitive dependency/toolchain impact, local/VM/no-op semantics, distribution strategy, adapted concepts, rejected coupling, and promotion criteria before any ChaosControl bridge is accepted.

#### Scenario: Source review distinguishes instrumentation from replay

r[deterministic_simulation_hooks.source_adoption.scenario]
- GIVEN the sibling `../chaoscontrol` source is used to design or test a Rats adapter
- WHEN source-adoption evidence is reviewed
- THEN it MUST identify the exact reviewed revision and Apache-2.0 `chaoscontrol-sdk`, MUST state that local random fallback and scenario elapsed time are ambient, MUST keep local-output evidence distinct from deterministic or VM replay proof, and MUST reject AGPL ChaosControl crates as dependencies of MIT Rats libraries.

### Requirement: Nondeterminism and hook inventory

r[deterministic_simulation_hooks.inventory] The system MUST inventory simulation-relevant clock, timer, randomness, scheduling, event arbitration, filesystem, process, environment, clipboard, browser, persistence, renderer, and effect-completion paths and classify each path as explicit deterministic input, replaceable effect port, observable semantic probe, externally controlled VM behavior, unsupported/unbound nondeterminism, or non-semantic telemetry.

#### Scenario: Unbound entropy remains visible

r[deterministic_simulation_hooks.inventory.scenario]
- GIVEN a Rats path reads host time or randomness, performs direct external I/O, depends on event ordering, or completes work outside typed application messages
- WHEN the readiness inventory evaluates the path
- THEN it MUST name the owner, semantic impact, current evidence, required control or observation seam, and next action and MUST NOT silently classify the scenario as deterministic-simulation ready.

### Requirement: Deterministic-simulation readiness matrix

r[deterministic_simulation_hooks.readiness] The system SHALL publish a deterministic readiness matrix for representative headless, Subwayrat, Meteorite, and browser scenarios, including bound and unbound entropy sources, probe/control/effect coverage, canonical state projection, oracle coverage, SDK bridge status, evidence class, blockers, and next action.

#### Scenario: Readiness status does not overclaim

r[deterministic_simulation_hooks.readiness.scenario]
- GIVEN a scenario has pure reducers and deterministic replay tests but still uses an ambient timer, renderer task, direct I/O path, or unclassified completion order
- WHEN readiness status is generated
- THEN it MUST remain partial or blocked and MUST NOT claim in-process determinism, VM replay, snapshot reproduction, fault coverage, or general ChaosControl support.

### Requirement: Stable simulation identities

r[deterministic_simulation_hooks.identities] Scenarios, probes, invariants, finite choice points, state projections, effect classes, and adapter versions MUST have checked semantic identities with deterministic ordering, documented versioning/rename policy, and collision-checked projection into any narrower ChaosControl SDK identifier space.

#### Scenario: Identity drift fails closed

r[deterministic_simulation_hooks.identities.scenario]
- GIVEN a registry contains a duplicate ID, a conflicting alias, an unknown reference, a source-location-only durable ID, or two semantic IDs that project to the same SDK ID
- WHEN registry validation runs
- THEN it MUST report stable collision/drift diagnostics and MUST NOT emit ambiguous probe, assertion, choice, coverage, or replay evidence.

### Requirement: Versioned bounded probe contract

r[deterministic_simulation_hooks.probe_contract] Observation probes MUST use a versioned provider-neutral record with stable probe/scenario/subject identity, supplied sequence, optional logical tick, semantic event and outcome classes, optional canonical state identity, and bounded allowlisted metadata encoded in deterministic order; observation MUST NOT provide values or decisions back to authoritative application logic.

#### Scenario: Invalid or unsafe probe data is rejected

r[deterministic_simulation_hooks.probe_contract.scenario]
- GIVEN a probe record has an unknown schema, duplicate or regressing sequence, invalid event/outcome combination, oversized or unordered metadata, ambient timestamp in a deterministic field, unsupported identifier, or forbidden sensitive value
- WHEN the probe boundary validates the record
- THEN it MUST reject, truncate, or count the record according to explicit policy with stable diagnostics and MUST NOT mutate accepted application state or silently rewrite accepted evidence.

### Requirement: Explicit controlled inputs

r[deterministic_simulation_hooks.control_inputs] Logical time, finite exploration choices, selected runnable/event sources, and effect outcomes that can change behavior MUST enter through explicit typed control inputs with stable identities and replayable values, separate from read-only observation probes and non-semantic host telemetry.

#### Scenario: Controlled input cannot fall back to ambient entropy

r[deterministic_simulation_hooks.control_inputs.scenario]
- GIVEN a headless simulation requests an empty or out-of-range choice, a regressing logical tick, an unknown scheduler source, a duplicate effect result, host randomness, host wall-clock time, or direct external I/O
- WHEN the deterministic controller handles the request
- THEN it MUST return a classified deterministic diagnostic or unsupported result and MUST NOT silently use a host default, sleep, poll, scrape output, or continue under a deterministic-evidence claim.

### Requirement: Semantic application transition hooks

r[deterministic_simulation_hooks.transition_hooks] The typed application runtime SHALL expose observer calls or immutable probe facts at normalized message delivery, accepted/rejected/no-op update outcome, diagnostic, logical invalidation, and canonical state-checkpoint boundaries while keeping physical backend events, SDK handles, observer objects, and renderer state out of authoritative Ratcore models.

#### Scenario: Observer presence is behavior-neutral

r[deterministic_simulation_hooks.transition_hooks.scenario]
- GIVEN identical initial state and controlled normalized input history
- WHEN the application runs with no observer, a no-op observer, and a recording observer
- THEN accepted state, effects, diagnostics, invalidation, and canonical state hashes MUST match, and the observer MUST NOT insert, remove, reorder, retry, or replace application messages.

### Requirement: Effect lifecycle and fault seams

r[deterministic_simulation_hooks.effect_hooks] Adopted shell-owned effects MUST have stable request identity and operation class, MUST expose request, start, completion, failure, cancellation, replacement, timeout, and source-closure outcomes where applicable, and MUST return semantic results through typed application messages instead of out-of-band state mutation.

#### Scenario: Scripted and external faults have the same semantic completion boundary

r[deterministic_simulation_hooks.effect_hooks.scenario]
- GIVEN an in-process scripted adapter supplies success, failure, cancellation, late or duplicate completion, or a future VM campaign perturbs the corresponding real operation
- WHEN the effect result reaches the application
- THEN the same typed completion boundary MUST preserve or update state deterministically, probes MUST identify the effect and outcome class, and raw handles, commands, paths, payloads, credentials, or process output MUST NOT enter probe metadata.

### Requirement: Canonical state coverage projection

r[deterministic_simulation_hooks.state_coverage] Every adopted simulation scenario MUST define a bounded versioned canonical projection of accepted semantic state with deterministic ordering, BLAKE3 identity, allowlisted state-coverage classes, explicit truncation policy, and exclusion of renderer handles, caches, callbacks, physical timing, and sensitive content.

#### Scenario: Equivalent semantic state produces equivalent evidence

r[deterministic_simulation_hooks.state_coverage.scenario]
- GIVEN two renderer or headless paths reach equivalent accepted semantic state with different allocation, cache, paint, DOM, or terminal details
- WHEN their adopted state projection runs
- THEN normalized projection bytes and BLAKE3 identity MUST match, while a projection-version change, semantic state change, overflow, forbidden field, or unordered value MUST be reported distinctly.

### Requirement: Pure invariant and reachability oracles

r[deterministic_simulation_hooks.oracles] Simulation oracles MUST adapt existing pure validators and invariant facts into stable categorized always, sometimes, reachable, or unreachable observations with bounded details, without replacing authoritative Rats validation or performing I/O, clock reads, randomness, rendering, or state mutation.

#### Scenario: Oracle catalog exposes missing and failing coverage

r[deterministic_simulation_hooks.oracles.scenario]
- GIVEN an invariant passes, fails, is cataloged but unobserved, is observed only false under sometimes semantics, has an unreached reachability point, or supplies invalid guidance
- WHEN oracle evidence is summarized
- THEN each condition MUST retain stable identity/category and a distinct outcome, invalid or non-finite guidance MUST be rejected, and missing coverage MUST NOT be reported as a passing invariant.

### Requirement: Optional public-API ChaosControl bridge

r[deterministic_simulation_hooks.chaoscontrol_bridge] A ChaosControl integration MUST be private or explicitly opt-in, use only supported public APIs from an immutable Apache-2.0 `chaoscontrol-sdk` source, map Rats lifecycle/oracle/choice/guidance/state facts without exposing SDK types through Ratcore or reusable default APIs, and preserve operation when the SDK is absent or configured as no-op.

#### Scenario: SDK incompatibility remains a blocker

r[deterministic_simulation_hooks.chaoscontrol_bridge.scenario]
- GIVEN the reviewed SDK lacks a required stable catalog, identifier, deterministic-local, feature, or transport seam
- WHEN the compatibility bridge is built or tested
- THEN Rats MUST record a named compatibility blocker or propose an upstream public SDK addition, MUST NOT call hidden SDK internals or weaken stable identity/probe requirements, and MUST NOT present local-output or no-op execution as VM replay proof.

### Requirement: Dependency and renderer boundary

r[deterministic_simulation_hooks.boundary] Default root metadata, Ratcore, reusable Subwayrat crates, reusable Meteorite crates, and ordinary renderer builds MUST NOT require a sibling ChaosControl checkout, VM/VMM/explorer/evidence crates, guest mount/runtime setup, ChaosControl transport handles, or AGPL dependencies; clocks, RNGs, executors, physical input, and external I/O MUST remain shell/adapter owned.

#### Scenario: Default build is independent of ChaosControl

r[deterministic_simulation_hooks.boundary.scenario]
- GIVEN `../chaoscontrol` is absent and no deterministic-simulation feature or compatibility command is selected
- WHEN root metadata and normal focused checks run
- THEN dependency resolution and public APIs MUST remain valid, provider-neutral no-op behavior MUST remain available, and no ChaosControl SDK or transport type may leak into Ratcore models, reducers, effects, projections, or renderer component props.

### Requirement: Headless deterministic-simulation pilot

r[deterministic_simulation_hooks.headless_pilot] The system SHALL provide a bounded terminal/browser-free pilot that drives a representative typed application transition through logical time, finite choice or controlled event selection, declarative effect success/failure, diagnostics, oracle observations, and canonical state checkpoints without ambient clock, host randomness, filesystem, process, network, Dioxus, Ratatui buffer, or live browser dependencies.

#### Scenario: Controlled repetition and divergence are classified

r[deterministic_simulation_hooks.headless_pilot.scenario]
- GIVEN identical initial state, logical clock, choices, selected event order, and effect results
- WHEN the headless pilot executes twice
- THEN normalized probe history and final state/effect/diagnostic identities MUST be byte-identical; changing one controlled source MUST produce a classified divergence, and an optional ChaosControl local-output run MUST be labeled instrumentation dry-run rather than deterministic or snapshot-backed replay.

### Requirement: Probe security, bounds, and failure behavior

r[deterministic_simulation_hooks.security] Probe and oracle construction MUST be bounded, deterministic, non-panicking, reentrancy-safe, and governed by allowlisted metadata/redaction rules that exclude raw user text, clipboard and terminal/process output, credentials, unrestricted environment values or paths, renderer objects, pointers, and arbitrary debug strings; dropped or truncated records MUST remain visible in harness evidence.

#### Scenario: Adversarial metadata cannot alter application behavior

r[deterministic_simulation_hooks.security.scenario]
- GIVEN a transition produces oversized, sensitive, recursive, malformed, or high-volume candidate probe data
- WHEN instrumentation is enabled
- THEN the configured bound/drop diagnostic MUST be recorded without unbounded allocation, panic, deadlock, reentrant state mutation, secret emission, or a change to the accepted application transition.

### Requirement: Deterministic-simulation verification and promotion boundary

r[deterministic_simulation_hooks.verification] Hook readiness evidence MUST include source identity, nondeterminism inventory, registry/schema versions, no-op equivalence, controlled repeatability/divergence, effect negative cases, state/oracle coverage, redaction/bounds, SDK compatibility, dependency direction, focused package, lint, and Cairn checks with unresolved entropy and blockers named.

#### Scenario: Verification keeps evidence classes separate

r[deterministic_simulation_hooks.verification.scenario]
- GIVEN provider-neutral hooks and an SDK local instrumentation pilot pass
- WHEN closeout evidence is generated
- THEN it MUST state exactly which scenarios and sources are bound and MUST NOT claim in-process simulator proof, VM execution, deterministic device behavior, fault application, snapshot restore, minimization, replay reproduction, CI coverage, or public/default SDK support without separate evidence.

### Requirement: Explicit future campaign promotion

r[deterministic_simulation_hooks.promotion] Moving from hook readiness to a ChaosControl in-process or VM campaign MUST require an explicit promotion decision and follow-up change that binds workload/adapter/scenario identity, seed or schedule, artifacts, execution bounds, fault profile, evidence class, and replay acceptance criteria.

#### Scenario: Hook readiness does not auto-enable a campaign

r[deterministic_simulation_hooks.promotion.scenario]
- GIVEN the headless pilot, probe registry, and optional SDK bridge are accepted
- WHEN maintainers consider initrd packaging, VM execution, snapshots, replay, or default CI
- THEN those capabilities MUST remain disabled or unsupported until a follow-up Cairn provides the required packaging, runtime, fault, receipt, replay-verdict, resource-bound, and operational evidence.
