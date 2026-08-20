# Dioxus Command Model Binding Specification Delta

## Purpose

Defines a renderer-safe Dioxus binding for Rats-owned pure command models and requires the first command-palette pilot to share production reducer behavior with interaction replay.

## ADDED Requirements

### Requirement: Dioxus architecture source adoption record

r[dioxus_command_model.source_adoption] The system MUST record the reviewed `dioxus_tea` revision, package version, Dioxus compatibility, license metadata, tested status, adopted ideas, rejected direct dependency, incompatible model bounds, coroutine behavior, initialization limitations, and attribution obligations before representing the binding as an external architecture adoption.

#### Scenario: Source ideas do not introduce source coupling

r[dioxus_command_model.source_adoption.scenario]
- GIVEN `dioxus_tea` informs the command-model binding design
- WHEN source-adoption evidence is reviewed
- THEN the evidence MUST distinguish independently adapted ideas from copied code, identify notices required for any copied region, and show that the `TeaModel` trait and `dioxus-tea` dependency are absent from Ratcore and Meteorite public dependencies.

### Requirement: Renderer-neutral command model reducer

r[dioxus_command_model.pure_reducer] Authoritative command-model state, typed messages, transition policy, declarative outputs or effects, and deterministic diagnostics MUST be expressible and testable without Dioxus, DOM, Ratatui, terminal, process, filesystem, network, clock, channel, or async-runtime ownership.

#### Scenario: Reducer accepts or preserves state without a renderer

r[dioxus_command_model.pure_reducer.scenario]
- GIVEN explicit initial model data, a candidate catalog, and a typed message
- WHEN the pure reducer handles the message
- THEN it MUST deterministically return an accepted next model or preserve the previous model, expose typed output and diagnostics, and MUST NOT mount a component, mutate a Dioxus signal, execute an effect, or read ambient state.

### Requirement: Read-only Dioxus command-model binding

r[dioxus_command_model.binding] The Meteorite binding MUST accept explicit model initialization, expose reactive read access and typed dispatch without exposing arbitrary model writes, invoke a pure update adapter exactly once per dispatch, and distinguish accepted model commits from preserved-state outcomes without requiring every model to implement `Default`, `Clone`, `PartialEq`, or a Dioxus-owned trait.

#### Scenario: Dispatch commits synchronously and returns output

r[dioxus_command_model.binding.scenario]
- GIVEN a mounted binding with explicit initial state and a typed message whose reducer accepts a transition
- WHEN a Dioxus event handler dispatches the message
- THEN update MUST run once, the accepted model MUST be committed before dispatch returns its typed output, and the binding MUST NOT defer the pure transition through an unbounded coroutine or hidden task.

#### Scenario: Rejected dispatch preserves reactive state

r[dioxus_command_model.binding.rejected]
- GIVEN a mounted binding and a message rejected with deterministic diagnostics
- WHEN dispatch handles the message
- THEN the last accepted model MUST remain authoritative, the binding MUST avoid an unnecessary model commit or invalidation, and the diagnostic output MUST remain available to the caller.

### Requirement: Declarative effect and context boundary

r[dioxus_command_model.boundary] The Dioxus command-model binding MUST return typed outputs to its caller without executing domain effects, MUST keep async work and follow-up dispatch outside an active reducer borrow, and MUST make context provision explicit and optional rather than automatically registering hidden global state.

#### Scenario: Effect output remains application-owned

r[dioxus_command_model.boundary.scenario]
- GIVEN a transition requests selection, close, persistence, timing, or another imperative action
- WHEN dispatch returns the transition output
- THEN the component or application shell MUST execute or route that output after the model transition completes, and Ratcore MUST remain free of Dioxus signals, tasks, contexts, browser handles, and executors.

### Requirement: Shared command-palette production model

r[dioxus_command_model.command_palette] The command palette MUST use a production Ratcore interaction model with stable action identities, shared fuzzy/action projections, explicit initialization and movement policy, enabled and disabled activation behavior, cancellation, empty-result handling, candidate-replacement repair, and deterministic stale or invalid action diagnostics.

#### Scenario: Palette transition remains valid as results change

r[dioxus_command_model.command_palette.scenario]
- GIVEN a palette has an active action and a query or candidate update filters, disables, reorders, or removes that action
- WHEN the shared reducer applies the update and a subsequent movement or activation message
- THEN active selection MUST be repaired according to documented policy or rejected with a stable diagnostic, disabled or stale actions MUST NOT activate, and accepted selection MUST identify the action by stable ID.

#### Scenario: Renderer policy differences are resolved explicitly

r[dioxus_command_model.command_palette.policy]
- GIVEN the existing Dioxus component and replay target differ in filtering, movement, reset, cancellation, or disabled-action behavior
- WHEN the production model is adopted
- THEN each difference MUST receive one shared or explicit configured policy with positive and negative tests, and user-visible or snapshot changes MUST be documented rather than silently selected by the migration.

### Requirement: Production and replay reducer convergence

r[dioxus_command_model.replay_convergence] The Dioxus command-palette adapter and `CommandPaletteReplayTarget` MUST delegate filtering, movement, active-action repair, activation, disabled handling, and cancellation to the same production Ratcore reducer instead of maintaining separate behavioral implementations.

#### Scenario: Replay proves mounted command behavior

r[dioxus_command_model.replay_convergence.scenario]
- GIVEN equivalent initial candidates, policy, and logical messages are supplied through the Dioxus adapter and replay target
- WHEN each adapter completes the sequence
- THEN equivalent authoritative model state, selected or cancelled output, and deterministic diagnostics MUST be observable, while DOM event details, focus mechanics, replay step metadata, and snapshot formatting remain adapter-owned.

### Requirement: Controlled command-palette component compatibility

r[dioxus_command_model.component_boundary] The Meteorite command palette MUST remain mountable through controlled visibility and selection/close callbacks, MUST map DOM events to typed Ratcore messages and reducer outputs back to callbacks, and MUST preserve existing item constructors or provide a documented migration path for any added shared action metadata.

#### Scenario: Consumer does not need writable shared state

r[dioxus_command_model.component_boundary.scenario]
- GIVEN a consumer mounts a command palette with items, `open`, `on_select`, and `on_close`
- WHEN keyboard or pointer interaction changes the internal command model
- THEN the component MUST emit the documented callbacks without requiring the consumer to mutate an inner Dioxus signal, depend on `dioxus-tea`, or provide application-global context.

### Requirement: Command-model promotion boundary

r[dioxus_command_model.promotion] The initial binding adoption MUST remain limited to the command-palette pilot until evidence demonstrates a stable API and a follow-up Cairn explicitly approves broader behavioral-state migration, async runtime ownership, or compatibility commitments.

#### Scenario: Trivial and unrelated state is not migrated automatically

r[dioxus_command_model.promotion.scenario]
- GIVEN tree, table, searchable-select, date-picker, tooltip, popover, and application-shell state use Dioxus facilities
- WHEN the command-palette pilot is accepted
- THEN those components MUST NOT be represented as migrated by implication, and any broader adoption MUST identify a behaviorally valuable reducer seam, consumer, compatibility impact, and focused evidence.

### Requirement: Dioxus command-model verification

r[dioxus_command_model.verification] The pilot MUST publish source-adoption, pure reducer, binding ordering, rejected-state, command-policy, production/replay convergence, component compatibility, dependency-direction, focused package, lint, and Cairn evidence before the binding is accepted or promoted.

#### Scenario: Verification proves boundaries without overclaiming

r[dioxus_command_model.verification.scenario]
- GIVEN the Ratcore model, met-hooks binding, Meteorite adapter, and replay adapter are implemented
- WHEN closeout validation runs
- THEN evidence MUST name tested messages, policy choices, changed fixture hashes or user-visible behavior, dependency checks, unsupported reentrant or async behavior, and remaining promotion blockers, and MUST NOT claim a shared executor or universal application-state framework.
