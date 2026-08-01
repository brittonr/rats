## Context

Ratcore is already the right deterministic center: it accepts plain data, applies pure reducers/projections, emits stable diagnostics and declarative effects, and has no clock, RNG, filesystem, process, network, or async-runtime dependency. `ratcore::interaction_replay` applies ordered logical events and hashes ordered state snapshots. The workspace-shell reducer returns accepted state, effects, and diagnostics. The active typed application-runtime change standardizes normalized messages, effect completion messages, and logical invalidation.

The remaining nondeterminism is mostly in shells and leaf crates. Examples include ambient `Instant` construction for notifications/cache tests, terminal tick waiting, Dioxus timeout tasks, filesystem-backed history/path completion/diff behavior, process-backed clipboard/export behavior, environment-based backend detection, and renderer event ordering. Some APIs already accept `now` explicitly; others need a port or shell wrapper. Deterministic simulation readiness requires making these boundaries visible and replaceable, not moving them into Ratcore.

## ChaosControl source adoption decision

The reviewed sibling source is `../chaoscontrol` at clean revision `c6d8ec98c222f1a60b86a94f3a734e0d78676ff1`. The supported downstream dependency is the Rust-only, Apache-2.0 `chaoscontrol-sdk`; the AGPL `chaoscontrol-evidence` crate and VMM/explorer crates are not Rats library dependencies.

| ChaosControl surface | Adapt for Rats | Boundary / rejection |
| --- | --- | --- |
| `WorkloadHarness`, `chaoscontrol_init`, `setup_complete`, `send_event` | Map run/scenario lifecycle and stable workload/adapter/scenario identity in an opt-in harness | `WorkloadHarness::scenario` records ambient elapsed milliseconds; those values are shell diagnostics only and never enter deterministic state, history identity, or replay comparison |
| Categorized assertions and assertion catalog | Map reviewed Rats invariant facts to always/sometimes/reachable classes with bounded details and stable IDs | Do not scatter macros through pure reducers; do not rely on source-line IDs for durable cross-version identity without a registry/collision check; do not use private SDK internals to fill public API gaps |
| `random_choice` / `ChaosControlRng` | Implement a simulation choice provider for explicitly declared finite choice points when running in a ChaosControl VM | Local SDK fallback intentionally uses host entropy and is not deterministic; ordinary Rats logic keeps deterministic tie-breakers and does not gain arbitrary randomness |
| `coverage::record_state`, `record_hit`, `record_edge` | Map bounded, allowlisted semantic state classes and transitions to coverage | Never hash raw secrets, unrestricted text, paths, renderer objects, pointers, or unordered debug output into coverage identity |
| `guidance` | Optionally map a pure, finite distance-to-invariant value when a meaningful metric exists | No NaN, infinity, ambient timing, or heuristic callback in Ratcore; absence of guidance is valid |
| Full/local/no-op modes | Check bridge behavior in SDK local-output and no-op configurations and preserve production equivalence | Local-output is instrumentation evidence only; no-op must not alter accepted state, effects, diagnostics, ordering, or redraw |
| `chaoscontrol-evidence::in_process_simulator` | Reference its explicit scheduler/clock/RNG/I/O entropy classification, bounded hooks, receipt separation, and overclaim rejection | Do not depend on the AGPL crate from Rats libraries and do not present a local adapter receipt as VM replay proof |

A mutable `../chaoscontrol` path is suitable for source review and an explicit developer compatibility command, but not for a default Cargo dependency. The implementation must either pin an immutable Git/source identity in an opt-in harness or require an explicitly supplied SDK path that default metadata, tests, and builds do not resolve.

## Decisions

### 1. Separate controls, observations, and oracles

**Choice:** Define three distinct concepts:

1. **Controlled inputs** supply logical time, bounded choices, normalized event selection, and effect outcomes before a transition.
2. **Observation probes** receive immutable facts after an input, transition, or effect boundary and cannot return application decisions.
3. **Oracles** evaluate pure invariant facts and classify them as always, sometimes, reachable, or unreachable evidence.

A probe callback must not double as a fault injector or value provider.

**Rationale:** Observation should be behavior-neutral. Inputs that can change behavior need explicit identity, recording, and replay semantics instead of hiding control flow in instrumentation callbacks.

### 2. Keep hooks at semantic boundaries

**Choice:** Instrument normalized message delivery, pure update output, logical invalidation, effect lifecycle, diagnostics, and canonical state checkpoints. Physical terminal/browser events are first normalized; renderer paint/layout callbacks are not general probe points. Deep Ratcore code may return typed probe facts or invariant results, but domain models do not store observer trait objects or SDK handles.

**Rationale:** Semantic boundaries are stable across Ratatui, Dioxus, headless replay, and a future native renderer. Physical-event and render-call counts are backend details and create noisy, nonportable schedules.

### 3. Use a versioned bounded probe record

**Choice:** The provider-neutral record contains a schema version, stable probe ID, scenario ID, monotonically supplied sequence, optional logical tick, event class, semantic subject ID, outcome class, optional canonical state hash, and an allowlisted bounded metadata map. Every field has size/count limits and deterministic encoding/order. Unknown schema versions, duplicate/out-of-order sequence numbers, unknown IDs, oversized metadata, or disallowed fields produce stable harness diagnostics.

No record contains an ambient timestamp in its deterministic portion. Host timing may be emitted separately as explicitly non-replay telemetry.

**Rationale:** A stable schema lets a recorder, ChaosControl bridge, and future simulator consume the same facts without depending on Rust debug formatting or renderer internals.

### 4. Register durable probe and choice identities

**Choice:** Maintain a checked registry for scenario, probe, invariant, choice-point, state-projection, effect-class, and adapter-version IDs. IDs are semantic strings with a deterministic SDK-ID projection where ChaosControl requires `u32`. Validation rejects duplicates and SDK-ID collisions. Renames are schema changes with aliases or migration notes; source paths/line numbers are evidence, not the durable identity.

**Rationale:** ChaosControl can catalog assertions across runs, but Rats must preserve identity across file moves and refactors. Silent hash collisions or line-derived drift would make coverage and replay evidence misleading.

### 5. Bind all simulation-relevant entropy explicitly

**Choice:** The readiness inventory classifies each ambient source as:

- explicit logical clock input;
- explicit bounded choice input;
- deterministic event/scheduler input;
- typed effect result supplied by an adapter;
- externally controlled VM behavior with a named observation point;
- unsupported/unbound nondeterminism;
- non-semantic shell telemetry excluded from deterministic evidence.

A headless simulation-ready scenario fails closed if it observes host wall-clock values, host randomness, direct external I/O, unordered iteration, or an unclassified source in its deterministic history.

**Rationale:** Probe density cannot compensate for an unbound clock, RNG, scheduler, or effect. Explicit classification mirrors ChaosControl's in-process receipt boundary without importing its implementation.

### 6. Make time and choices replayable data

**Choice:** Timed domain behavior consumes checked logical ticks, elapsed durations, or deadlines supplied in typed messages. Shells may wait on wall time but convert the result into a recorded logical timer event. Finite exploration choices name a stable `choice_point`, declare a non-zero bound or closed alternatives, record the selected value, and support scripted/recording/no-op or ChaosControl-backed providers.

Deterministic sorting, disabled-state repair, and tie-breaking remain fixed logic rather than exploration choices.

**Rationale:** The same message history must be executable without sleeping. Constraining choice points avoids turning every implementation detail into unstable state-space branching.

### 7. Expose effect lifecycle and fault seams through messages

**Choice:** Shell-owned effects receive stable request IDs and operation classes. Probes observe requested, started, completed, failed, cancelled, replaced, timed-out, and source-closed outcomes. In-process tests may supply typed results from scripted adapters; a future VM campaign may perturb real filesystem/process/network behavior externally. In both cases, results re-enter authoritative state as typed messages.

Raw handles, commands, paths, payloads, and process output remain outside probe metadata. Safe aliases, lengths, outcome classes, and content digests may be used under explicit policy.

**Rationale:** Fault testing is only useful when the application can observe the request and resulting semantic outcome. The effect port, not an instrumentation callback, owns execution and failure injection.

### 8. Project state and invariants rather than serialize live models

**Choice:** Each adopted scenario defines a bounded canonical projection from accepted state to stable key/value classes and a BLAKE3 digest. Projections use ordered collections and semantic IDs, exclude renderer/cache/handle state, and declare truncation policy. The recording provider captures the same projection that the ChaosControl bridge may feed to state coverage.

Invariant probes are pure facts with stable IDs, category, condition, reachability, and bounded diagnostic details. Existing Ratcore validators and diagnostics remain authoritative; the bridge reports their outcomes rather than introducing a second validation policy.

**Rationale:** State coverage should guide exploration toward meaningful UI/application states while state hashes remain comparable to existing replay evidence. Raw model serialization is too large, unstable, and potentially sensitive.

### 9. Keep the ChaosControl bridge private and replaceable

**Choice:** A private/opt-in adapter maps provider-neutral facts to public `chaoscontrol-sdk` APIs. Ratcore, reusable `rat-*`, and reusable `met-*` default features do not expose ChaosControl types. The bridge must compile with the reviewed full SDK and with no-op functionality, and the default Rats workspace must build when `../chaoscontrol` is absent.

If the reviewed SDK cannot provide stable catalog registration, deterministic local choices, or another required public seam, Rats records a compatibility blocker or proposes an upstream SDK addition; it does not call hidden internals or weaken the contract.

**Rationale:** The SDK is the intended Rust integration, but a simulation provider is an app/test concern. A strict adapter boundary protects Rats' MIT library surface and allows SDK evolution.

### 10. Prove behavior neutrality with recording and no-op providers

**Choice:** Run identical scripted headless scenarios with no observer, a no-op observer, and a recording observer. Accepted state, effects, diagnostics, invalidation, and canonical state hash must match. Repeating a run with the same logical clock, choices, event order, and effect results must produce byte-identical normalized probe history and state hashes. Negative tests perturb one controlled source and require a classified mismatch.

**Rationale:** Instrumentation that changes behavior or relies on ambient order is not a safe future simulation seam.

### 11. Pilot one headless application/effect path

**Choice:** Use a representative typed application transition—preferably workspace shell or the application-runtime pilot—with normalized input, a timer or logical tick, at least one declarative effect and completion/failure, diagnostics, invariant checks, and state projection. Drive it without terminal, browser, Dioxus, Ratatui buffer, filesystem, process, or network access.

The opt-in ChaosControl local-output run demonstrates SDK lifecycle/assertion/coverage wiring and parses a `LocalDryRunReport`; it is labeled instrumentation dry-run. A VM/initrd campaign and accepted replay verdict require a follow-up change.

**Rationale:** A concrete vertical slice catches missing effect and lifecycle hooks without prematurely instrumenting every widget or claiming a complete simulator.

### 12. Treat probe data as a security and performance boundary

**Choice:** Probe construction is bounded, fallible or safely dropping according to an explicit policy, non-panicking, and reentrancy-safe. Production/no-op mode does not allocate unbounded histories. Metadata uses allowlisted fields and deterministic redaction; raw user text, clipboard, terminal output, environment, credentials, unrestricted paths, and arbitrary error/debug strings are forbidden. Dropped/truncated probes are counted and surfaced in harness evidence.

**Rationale:** Simulation instrumentation runs on adversarial paths and must not become a data-exfiltration channel, denial-of-service path, or hidden source of state mutation.

## Validation strategy

- Capture an inventory of ambient time, random, async scheduling, filesystem, process, environment, browser storage/timers, terminal input, and external command paths with owner and proposed seam.
- Unit-test probe schema validation, registry collisions, deterministic encoding, sequence ordering, metadata limits, redaction, and unknown-version rejection.
- Compare no-hook, no-op-hook, and recording-hook outcomes for accepted, rejected, no-op, timed, effect-success, effect-failure, cancellation, and shutdown transitions.
- Replay identical controlled histories twice and compare normalized probe bytes plus state/effect/diagnostic hashes; change clock, choice, schedule, and effect result independently to verify classified divergence.
- Test the ChaosControl bridge against public APIs at the pinned revision, parse local output, and prove local random fallback and ambient scenario duration are excluded from deterministic claims.
- Search dependency trees/public APIs to prove no SDK or AGPL ChaosControl crate leaks into Ratcore or reusable default features and that default metadata works without the sibling repository.
- Run Ratcore, application-runtime/showcase, affected renderer, formatting, lint, hygiene, and Cairn checks.

## Risks / Trade-offs

- Too many probes create unstable schedules and high overhead. Start with semantic transition/effect/state boundaries and require evidence before adding deep probes.
- Too few effect seams leave important failures invisible. The inventory and negative scripted adapters must expose unsupported paths rather than silently marking them ready.
- Stable IDs add governance cost. A checked registry is cheaper than unusable cross-version assertion and coverage histories.
- A direct SDK bridge may discover public API gaps. Keep the provider-neutral contract and record the gap instead of binding Rats to private SDK implementation details.
- Renderer runtimes cannot be made identical. Compare normalized messages, state, effects, diagnostics, and probe classes—not physical event timing or render-call counts.
