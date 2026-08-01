## Why

Rats already has deterministic pure reducers, renderer-neutral interaction replay, explicit workspace-shell effects, stable diagnostics, and BLAKE3 state evidence. It does not yet expose one reviewed instrumentation and control boundary for deterministic simulation testing. Application shells and reusable crates still contain ambient clocks, timers, filesystem/process calls, browser tasks, and other effect paths that a future simulator cannot consistently observe or replace. Adding simulator-specific calls ad hoc would couple Ratcore to a harness, destabilize probe identity, leak sensitive UI data, and risk changing production behavior when instrumentation is enabled.

The sibling `../chaoscontrol` repository provides the Rust-only `chaoscontrol-sdk` intended for downstream workloads. At reviewed revision `c6d8ec98c222f1a60b86a94f3a734e0d78676ff1`, its public surface includes workload lifecycle events, categorized always/sometimes/reachable assertions, guided random choices, exploration guidance, and code/state coverage hooks, with VM, local-output, and no-op modes. Rats needs provider-neutral semantic probes and controllable input/effect seams that can map to that SDK later without making ChaosControl, a VM transport, or a mutable sibling checkout part of normal Ratcore or renderer builds.

## What Changes

- Inventory every Rats source of time, randomness, scheduling, external I/O, process/filesystem/browser access, effect completion, and renderer-owned state, and classify each as pure input, replaceable port, observable probe, unsupported environment behavior, or irrelevant shell detail.
- Define a versioned, bounded semantic probe vocabulary with stable scenario, transition, effect, choice-point, invariant, diagnostic, and state-projection identities plus deterministic ordering and redaction rules.
- Separate **control hooks** that supply logical time, finite choices, event ordering, and effect outcomes from **observation probes** that report accepted transitions without influencing behavior.
- Add app-shell seams around normalized message delivery, reducer outcomes, logical timer delivery, declarative effect request/start/completion/failure/cancellation, diagnostics, and canonical state checkpoints.
- Define invariant/oracle adapters and bounded state-coverage projections that can map to ChaosControl categorized assertions, lifecycle events, guidance, `random_choice`, and `coverage::record_state` without placing SDK types in Ratcore.
- Add a private, opt-in ChaosControl compatibility bridge or compile harness against an immutable SDK revision, including full/local-output and no-op feature checks, while keeping the mutable `../chaoscontrol` path out of default workspace resolution.
- Prove the contract with a headless deterministic workload over a representative typed application transition/effect flow and paired recording/no-op probes; keep local instrumentation, in-process simulation, and VM replay evidence explicitly distinct.
- Publish a readiness matrix and validation profile so future ChaosControl VM or in-process campaigns can identify remaining unbound nondeterminism instead of inferring readiness from ordinary unit tests.

## Out of Scope

- Claiming deterministic VM replay, snapshot-backed reproduction, FoundationDB/Antithesis parity, fault-injection coverage, or production readiness from this instrumentation work.
- Packaging a Rats initrd, building a kernel, running a ChaosControl campaign, curating accepted replay artifacts, or adding ChaosControl to default CI in this change.
- Moving clocks, RNGs, executors, filesystem/process/browser handles, terminal events, Dioxus signals, or Ratatui state into Ratcore.
- Making ordinary deterministic reducers randomly choose behavior merely to create exploration points.
- Depending on `chaoscontrol-evidence` or other AGPL ChaosControl crates from MIT Rats libraries; its in-process simulator is reference material only.
- Capturing raw text input, clipboard contents, terminal/process output, filesystem paths, environment values, credentials, or arbitrary renderer snapshots as probe metadata.

## Impact

- **Files**: Ratcore/application-runtime probe contracts and normalized state projections; focused Subwayrat and Meteorite shell adapters; an opt-in ChaosControl compatibility harness; deterministic replay/invariant documentation; workspace validation tooling; and a new deterministic-simulation-hooks specification.
- **Dependencies**: no ChaosControl dependency in Ratcore or reusable renderer defaults. Any bridge uses only the Apache-2.0 `chaoscontrol-sdk`, pins an immutable source, and remains private, optional, or outside default workspace resolution until a separate promotion decision.
- **Coordination**: depends on accepted semantic Ratcore identifiers and the typed application-runtime change. Persistence, terminal-session, browser-storage, and renderer changes must expose effect outcomes through the same semantic boundary rather than adding competing simulator APIs.
- **Testing**: probe ordering and no-op equivalence, explicit clock/choice/effect inputs, state hash and redaction stability, assertion/coverage mapping, feature/dependency boundaries, local SDK report parsing, headless repeatability, negative unbound-nondeterminism fixtures, focused package checks, quality checks, and Cairn validation.
- **Source reviewed**: `../chaoscontrol` revision `c6d8ec98c222f1a60b86a94f3a734e0d78676ff1`, especially `crates/chaoscontrol-sdk` (`0.1.0`, Apache-2.0), `docs/rust-workload-harness.md`, and the bounded in-process simulator reference in `chaoscontrol-evidence`.